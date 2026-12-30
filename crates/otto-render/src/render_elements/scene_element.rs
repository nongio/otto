use std::{cell::RefCell, rc::Rc, sync::Arc, time::Instant};

#[cfg(feature = "perf-counters")]
use std::time::Duration;

use layers::{
    drawing::render_node_tree,
    engine::{Engine, NodeRef},
    prelude::Layer,
};

use smithay::{
    backend::renderer::{
        element::{Element, Id, RenderElement},
        utils::{CommitCounter, DamageBag, DamageSet, OpaqueRegions},
        RendererSuper,
    },
    utils::{Buffer, Physical, Point, Rectangle, Scale},
};

use crate::{render_phase_stats::SceneCounts, renderer::FrameSurface};

#[derive(Clone)]
pub struct SceneElement {
    id: Id,
    commit_counter: CommitCounter,
    engine: Arc<Engine>,
    last_update: Instant,
    /// Whether the engine had transactions in flight when the last tick
    /// ended. Decides whether the time since then was an animation running
    /// slowly (count it all) or the loop sitting idle (count a frame of it).
    animating_after_last_tick: bool,
    pub size: (f32, f32),
    damage: Rc<RefCell<DamageBag<i32, Physical>>>,
    /// When set, render from this node instead of the global scene root.
    /// Used to render only a specific output's sub-tree (coordinates are output-local).
    pub output_root: Option<NodeRef>,
    /// When set, `output_root` is a plane subtree (background / windows /
    /// expose / overlay …) rendered in isolation — exactly like the KMS
    /// plane path: ancestor visibility is ignored and the dynamic part of
    /// the root's scene position (workspace scroll) is re-applied, minus
    /// the output's static origin. See `SceneDmabufElement` for the model.
    pub subtree_origin: Option<(f32, f32)>,
    /// See [`SceneElement::hiding_what_is_below`].
    hides_what_is_below: bool,
    /// Asked once per frame whether to cull occluded layers, so a config
    /// reload takes effect on the next frame. The compositor hands in its
    /// `occlusion_culling` setting; the renderer does not read configuration.
    occlusion_culling: fn() -> bool,
    /// The blur inputs of each frosted shape when a pass last covered it
    /// whole. See `draw`: a pass is grown over a shape only when these
    /// changed since. Shared by the per-frame clones so it outlives them,
    /// and keyed by the clone's `output_root` too: a pass of one plane
    /// subtree says nothing about the frost another subtree draws.
    kept_blur_inputs: Rc<RefCell<KeptBlurInputs>>,
    #[cfg(feature = "perf-counters")]
    perf_stats: Rc<RefCell<ScenePerfStats>>,
}

/// Blur inputs by (element root, frosted shape); see
/// `SceneElement::kept_blur_inputs`.
type KeptBlurInputs =
    std::collections::HashMap<(Option<layers::engine::NodeRef>, layers::engine::NodeRef), u64>;

/// Hashes the rectangles that make up a frosted shape's blur inputs; see
/// `SceneElement::kept_blur_inputs`.
fn hash_rects<'a>(rects: impl IntoIterator<Item = &'a layers::skia::Rect>, extra: &[f32]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for r in rects {
        for v in [r.left, r.top, r.right, r.bottom] {
            v.to_bits().hash(&mut h);
        }
    }
    for v in extra {
        v.to_bits().hash(&mut h);
    }
    h.finish()
}

/// Longest step the engine clock advances on the first tick after an idle
/// stretch — two frames at 60 Hz. See `SceneElement::update`.
const MAX_ENGINE_STEP_SECS: f32 = 1.0 / 30.0;

impl SceneElement {
    pub fn with_engine(engine: Arc<Engine>, occlusion_culling: fn() -> bool) -> Self {
        Self {
            id: Id::new(),
            commit_counter: CommitCounter::default(),
            engine,
            last_update: Instant::now(),
            animating_after_last_tick: false,
            size: (0.0, 0.0),
            damage: Rc::new(RefCell::new(DamageBag::new(5))),
            output_root: None,
            subtree_origin: None,
            hides_what_is_below: false,
            occlusion_culling,
            kept_blur_inputs: Rc::new(RefCell::new(KeptBlurInputs::new())),
            #[cfg(feature = "perf-counters")]
            perf_stats: Rc::new(RefCell::new(ScenePerfStats::new())),
        }
    }

    /// Return a clone of this element that renders from the given output layer node.
    pub fn for_output_layer(&self, layer: &Layer) -> Self {
        let mut clone = self.clone();
        clone.output_root = Some(layer.id);
        clone
    }

    /// Return a clone of this element that renders one plane subtree of an
    /// output (background_plane / windows_plane / expose / overlay …) in
    /// isolation, mirroring the KMS plane path: ancestor visibility (e.g. the
    /// hidden `workspaces_layer` while expose is shown) does not apply, and
    /// the dynamic part of the root's scene position (workspace scroll) is
    /// re-applied minus the output's static `origin`. Several of these are
    /// stacked in z-order to composite a full output frame without planes.
    /// Gets a fresh element `Id` so multiple subtrees can coexist in one
    /// `render_output` call.
    pub fn for_plane_subtree(&self, layer: &Layer, origin: (f32, f32)) -> Self {
        let mut clone = self.clone();
        clone.id = Id::new();
        clone.output_root = Some(layer.id);
        clone.subtree_origin = Some(origin);
        clone
    }

    /// Lets this plane subtree tell the damage tracker when an opaque layer in
    /// it fills the output, so the elements below are not drawn at all.
    ///
    /// Opt-in, for a subtree whose blurs only ever show what it painted
    /// itself: one that blurs the elements below still needs them.
    pub fn hiding_what_is_below(mut self) -> Self {
        self.hides_what_is_below = true;
        self
    }

    /// Whether a layer of this plane subtree fills the output with opaque
    /// pixels. The output is the subtree root's own size, at the origin.
    fn fills_output(&self) -> Option<Rectangle<i32, Physical>> {
        let (ox, oy) = self.subtree_origin?;
        let root = self.engine.get_layer(&self.output_root?)?;
        let size = root.render_size();
        if size.x <= 0.0 || size.y <= 0.0 {
            return None;
        }
        let filled = self.engine.scene().with_arena(|arena| {
            let mut pending = vec![root.id.0];
            while let Some(id) = pending.pop() {
                let Some(node) = arena.get(id).filter(|n| !n.is_removed()) else {
                    continue;
                };
                let layer = node.get().render_layer();
                if node.get().hidden() || layer.premultiplied_opacity <= 0.0 {
                    continue;
                }
                let covers = |bounds: &layers::skia::Rect| {
                    bounds.left <= ox
                        && bounds.top <= oy
                        && bounds.right >= ox + size.x
                        && bounds.bottom >= oy + size.y
                };
                if layer.is_fully_opaque() && covers(&layer.global_transformed_bounds) {
                    return true;
                }
                // Nothing inside a clip that leaves part of the output bare
                // can fill it.
                if !layer.clip_children || covers(&layer.global_transformed_bounds) {
                    pending.extend(id.children(arena));
                }
            }
            false
        });
        filled.then(|| Rectangle::from_size((size.x as i32, size.y as i32).into()))
    }
    #[profiling::function]
    pub fn update(&mut self) -> bool {
        // The engine clock is the sum of the `dt`s handed to it, and a
        // transition is scheduled against that clock as of the *last* tick.
        // On udev the loop goes idle when nothing changes, so an animation
        // started from idle (a key press after a quiet hold, a background
        // task) would be timestamped hundreds of milliseconds in the past and
        // the next tick would carry it straight past its end — the switcher
        // snapped instead of fading. Idle time is not animation time: when
        // nothing was in flight at the end of the last tick, the gap since
        // then is idle and only a frame of it is credited to the clock.
        //
        // While something *is* in flight the gap is real animation time and
        // has to be credited in full, however long the frame took — capping
        // it there put a maximize or tile into slow motion whenever the
        // client's repaints held the loop under 30 Hz.
        let elapsed = self.last_update.elapsed().as_secs_f32();
        let dt = if self.animating_after_last_tick {
            elapsed
        } else {
            elapsed.min(MAX_ENGINE_STEP_SECS)
        };
        self.last_update = Instant::now();

        #[cfg(feature = "perf-counters")]
        let mut stats = self.perf_stats.borrow_mut();
        #[cfg(feature = "perf-counters")]
        {
            stats.total_updates += 1;
        }

        let updated = self.engine.update(dt);
        self.animating_after_last_tick = self.engine.pending_transactions_count() > 0;
        if !updated {
            #[cfg(feature = "perf-counters")]
            stats.log_if_due();
            return false;
        }

        // Reset occlusion data for the new frame; each output will
        // recompute its own occlusion set during draw().
        self.engine.clear_occlusion();

        #[cfg(feature = "perf-counters")]
        {
            stats.updates_with_changes += 1;
        }

        self.commit_counter.increment();
        let scene_damage = self.engine.damage();
        let has_damage = !scene_damage.is_empty();

        #[cfg(feature = "perf-counters")]
        {
            if has_damage {
                stats.updates_with_damage += 1;
            }
            stats.log_if_due();
        }

        if has_damage {
            self.commit_counter.increment();
            // The damage as the rectangles it was reported in, in this
            // element's space and inside it. The engine also offers their
            // bounding box, and that used to be all that was handed on — so
            // a window repainting on another workspace (a rectangle off the
            // left of the output) and a caret blinking on this one became a
            // box spanning the screen between them, repainted at the
            // window's frame rate for nothing anyone could see. Kept apart
            // and cut to the output, the off-screen rectangle is simply not
            // there. A rectangle that survives the cut is repainted in its
            // own pass (see `draw`), so their number is capped: past it the
            // box of what is left is cheaper than the passes.
            const MAX_DAMAGE_RECTS: usize = 8;
            let (ox, oy) = self
                .output_root
                .and_then(|oid| self.engine.get_layer(&oid))
                .map(|layer| {
                    let pos = layer.render_position();
                    (pos.x, pos.y)
                })
                .unwrap_or((0.0, 0.0));
            let output = Rectangle::<i32, Physical>::new(
                (0, 0).into(),
                (self.size.0 as i32, self.size.1 as i32).into(),
            );
            let to_local = |r: layers::skia::Rect| -> Option<Rectangle<i32, Physical>> {
                let local = Rectangle::<i32, Physical>::new(
                    ((r.left - ox).floor() as i32, (r.top - oy).floor() as i32).into(),
                    (
                        (r.right - ox).ceil() as i32 - (r.left - ox).floor() as i32,
                        (r.bottom - oy).ceil() as i32 - (r.top - oy).floor() as i32,
                    )
                        .into(),
                );
                local.intersection(output)
            };
            let damage_rects = self.engine.damage_rects();
            crate::render_phase_stats::record_damage_rects(damage_rects.len());
            let mut rects: Vec<Rectangle<i32, Physical>> = damage_rects
                .into_iter()
                .filter(|r| !r.is_empty())
                .filter_map(to_local)
                .collect();
            rects.sort_by_key(|r| (r.loc.x, r.loc.y, r.size.w, r.size.h));
            rects.dedup();
            if rects.len() > MAX_DAMAGE_RECTS {
                let all = rects.iter().skip(1).fold(rects[0], |acc, r| acc.merge(*r));
                rects = vec![all];
            }
            // Everything that changed may lie off this output; the frame
            // then has nothing to repaint here, and `draw` still runs to
            // consume the engine's damage for every output that shares it.
            if !rects.is_empty() {
                self.damage.borrow_mut().add(rects);
            }
        }

        has_damage
    }
    pub fn root_layer(&self) -> Option<Layer> {
        self.engine
            .scene_root()
            .and_then(|id| self.engine.get_layer(&id))
    }
    /// Counts the scene's layers for the `perf-counters` log. Walks every
    /// layer, so it is for a sample now and then, not for every frame.
    pub fn scene_counts(&self) -> SceneCounts {
        self.engine.scene().with_arena(|arena| {
            let mut counts = SceneCounts {
                layers: arena
                    .iter_node_ids()
                    .filter(|id| arena.get(*id).is_some_and(|n| !n.is_removed()))
                    .count(),
                ..SceneCounts::default()
            };
            // The nodes the engine's occlusion walk visits: hidden and fully
            // transparent subtrees are left out whole.
            let mut pending: Vec<_> = self.engine.scene_root().map(|r| r.0).into_iter().collect();
            while let Some(id) = pending.pop() {
                let Some(node) = arena.get(id).filter(|n| !n.is_removed()) else {
                    continue;
                };
                let layer = node.get().render_layer();
                if node.get().hidden() || layer.premultiplied_opacity <= 0.0 {
                    continue;
                }
                counts.shown += 1;
                if layer.is_fully_opaque() && !layer.global_transformed_bounds.is_empty() {
                    counts.occluders += 1;
                }
                pending.extend(id.children(arena));
            }
            counts
        })
    }
    pub fn set_size(&mut self, width: f32, height: f32) {
        self.engine.scene_set_size(width, height);
        self.size = (width, height);
    }
    /// Returns true if the scene graph has pending animations/transactions.
    pub fn has_pending_animations(&self) -> bool {
        self.engine.pending_transactions_count() > 0
    }
}

#[cfg(feature = "perf-counters")]
#[derive(Debug)]
struct ScenePerfStats {
    total_updates: u64,
    updates_with_changes: u64,
    updates_with_damage: u64,
    last_log: Instant,
    prev_logged_updates: u64,
    prev_logged_changes: u64,
    prev_logged_damage: u64,
}

#[cfg(feature = "perf-counters")]
impl ScenePerfStats {
    fn new() -> Self {
        Self {
            total_updates: 0,
            updates_with_changes: 0,
            updates_with_damage: 0,
            last_log: Instant::now(),
            prev_logged_updates: 0,
            prev_logged_changes: 0,
            prev_logged_damage: 0,
        }
    }

    fn log_if_due(&mut self) {
        if self.last_log.elapsed() < Duration::from_secs(1) {
            return;
        }

        let delta_updates = self.total_updates - self.prev_logged_updates;
        let delta_changes = self.updates_with_changes - self.prev_logged_changes;
        let delta_damage = self.updates_with_damage - self.prev_logged_damage;
        let delta_no_change = delta_updates.saturating_sub(delta_changes);

        tracing::debug!(
            total_updates = self.total_updates,
            updates_per_sec = delta_updates,
            updates_with_scene_changes = delta_changes,
            updates_with_damage = delta_damage,
            updates_without_changes = delta_no_change,
            "scene perf counters",
        );

        self.prev_logged_updates = self.total_updates;
        self.prev_logged_changes = self.updates_with_changes;
        self.prev_logged_damage = self.updates_with_damage;
        self.last_log = Instant::now();
    }
}

impl Element for SceneElement {
    fn id(&self) -> &Id {
        &self.id
    }

    fn location(&self, _scale: Scale<f64>) -> Point<i32, Physical> {
        if self.output_root.is_some() {
            // Per-output element: always at (0,0) in the output framebuffer.
            // Canvas translation in draw() maps scene coords to output-local coords.
            return (0, 0).into();
        }
        if let Some(root) = self.root_layer() {
            let bounds = root.render_bounds_transformed();
            (bounds.x() as i32, bounds.y() as i32).into()
        } else {
            (0, 0).into()
        }
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        Rectangle::new((0, 0).into(), (100, 100).into()).to_f64()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        if let Some(oid) = self.output_root {
            // Per-output element: geometry fills the output framebuffer from (0,0).
            let size = self
                .engine
                .get_layer(&oid)
                .map(|l| {
                    // Plane subtrees (windows_plane, background_plane) have
                    // auto size — their extent is defined by their children.
                    let b = if self.subtree_origin.is_some() {
                        l.render_bounds_with_children_transformed()
                    } else {
                        l.render_bounds_transformed()
                    };
                    (b.width() as i32, b.height() as i32).into()
                })
                .unwrap_or_default();
            return Rectangle::new((0, 0).into(), size);
        }
        if let Some(root) = self.root_layer() {
            let bounds = root.render_bounds_transformed();
            Rectangle::new(
                self.location(scale),
                (bounds.width() as i32, bounds.height() as i32).into(),
            )
        } else {
            Rectangle::new(self.location(scale), (0, 0).into())
        }
    }

    fn current_commit(&self) -> CommitCounter {
        self.damage.borrow().current_commit()
    }
    /// Get the damage since the provided commit relative to the element
    fn damage_since(
        &self,
        scale: Scale<f64>,
        commit: Option<CommitCounter>,
    ) -> smithay::backend::renderer::utils::DamageSet<i32, Physical> {
        let geometry_size = self.geometry(scale).size;
        if geometry_size.w <= 0 || geometry_size.h <= 0 {
            return DamageSet::default();
        }

        let full_damage = Rectangle::new((0, 0).into(), geometry_size);
        let damage = self.damage.borrow().damage_since(commit);

        match damage {
            // Known damage rects — return them as partial damage.
            // The canvas will be clipped to these rects so only the
            // changed region is cleared and redrawn.
            Some(rects) if !rects.is_empty() => DamageSet::from_slice(&rects),
            // Commit too old or unknown (new buffer) — must repaint everything.
            None => DamageSet::from_slice(&[full_damage]),
            // Nothing changed — Smithay can safely skip this element.
            _ => DamageSet::default(),
        }
    }
    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        if !self.hides_what_is_below {
            return OpaqueRegions::default();
        }
        self.fills_output()
            .map(|output| OpaqueRegions::from_slice(&[output]))
            .unwrap_or_default()
    }
    fn alpha(&self) -> f32 {
        1.0
    }
}

impl<R: FrameSurface> RenderElement<R> for SceneElement {
    fn draw(
        &self,
        frame: &mut <R as RendererSuper>::Frame<'_, '_>,
        _src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        _opaque_regions: &[Rectangle<i32, Physical>],
        _cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), <R as RendererSuper>::Error> {
        self.draw_scene(R::frame_surface(frame).canvas(), dst, damage);
        Ok(())
    }
}

impl SceneElement {
    /// Draws the damaged part of the scene into `canvas` at `dst`.
    ///
    /// Damage is relative to `dst`. Returns the rects it repainted, in
    /// canvas coordinates: the damage, clipped to `dst`, and grown over the
    /// frosted shapes that had to be blurred whole.
    pub fn draw_scene(
        &self,
        canvas: &layers::skia::Canvas,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
    ) -> Vec<layers::skia::IRect> {
        #[cfg(feature = "profile-with-puffin")]
        profiling::puffin::profile_scope!("render_scene");
        tracing::debug!(target: "otto::planes", "scene draw {damage:?}");

        let scene = self.engine.scene();
        // Use per-output root if set, otherwise fall back to global scene root.
        let root_id = self.output_root.or_else(|| self.engine.scene_root());

        // The damage rects in canvas coordinates: each is offset by the
        // destination position so it aligns with scene space, and kept
        // inside the output.
        let output_clip =
            layers::skia::IRect::from_xywh(dst.loc.x, dst.loc.y, dst.size.w, dst.size.h);
        let rects: Vec<layers::skia::IRect> = damage
            .iter()
            .filter_map(|r| {
                let r = layers::skia::IRect::from_xywh(
                    r.loc.x + dst.loc.x,
                    r.loc.y + dst.loc.y,
                    r.size.w,
                    r.size.h,
                );
                layers::skia::IRect::intersect(&r, &output_clip)
            })
            .filter(|r| !r.is_empty())
            .collect();

        // Compute occlusion for this output's root and retrieve the occluded set.
        // Skipped for plane subtrees — they mirror the KMS plane path, which
        // renders without occlusion culling (`SceneDmabufElement` passes None).
        let occluded_set = if self.subtree_origin.is_none() && (self.occlusion_culling)() {
            if let Some(root_id) = root_id {
                self.engine.compute_occlusion(root_id);
                scene.occlusion_map().and_then(|m| m.get(&root_id).cloned())
            } else {
                None
            }
        } else {
            None
        };
        let occluded_ref = occluded_set.as_ref();

        // Where the scene's own position has to be re-based for this element.
        let translate = self.output_root.and_then(|oid| {
            let layer = self.engine.get_layer(&oid)?;
            let pos = layer.render_position();
            let (dx, dy) = match self.subtree_origin {
                // Plane subtree: the tree renders root-local, which loses
                // the ancestor scroll offset — re-apply the dynamic part
                // of the root's global position, minus the output's
                // static origin (same correction as SceneDmabufElement).
                Some((ox, oy)) => (pos.x - ox, pos.y - oy),
                None => (-pos.x, -pos.y),
            };
            (dx != 0.0 || dy != 0.0).then_some((dx, dy))
        });

        // A frosted shape has to be blurred whole: its blur reads the pixels
        // beneath it, and past the edge of a pass those pixels are last
        // frame's — the shape's own frost among them — so a pass that covers
        // part of the shape blurs frost into frost and leaves a seam where it
        // stopped, and lay-rs keeps a seam-free blurred backdrop only from a
        // pass that covered the whole shape. Once it has kept one, a partial
        // pass replays it without a seam, and lay-rs itself lists the whole
        // shape among the damage when what lies beneath changes. So a pass
        // that touches a `BackgroundBlur` shape is grown to cover it only
        // when its kept blur is stale: the shape is new, moved, resized, its
        // opaque region changed, or damage landed beneath it (lay-rs bumps its
        // backdrop generation) since a pass last covered it whole — or when
        // lay-rs cannot keep its blur at all. Passes that then overlap are
        // merged, so the frost is blurred once, in one piece. Growing it on
        // every frame repainted a whole frosted window under any small
        // animation above it: a 900×995 bench window under a moving test
        // window cost 1.6 ms of GPU per frame.
        let (dx, dy) = translate.unwrap_or((0.0, 0.0));
        let shapes_with_inputs: Vec<(layers::engine::NodeRef, layers::skia::IRect, u64, bool)> =
            scene.with_arena(|arena| {
                arena
                    .iter_node_ids()
                    .filter_map(|id| {
                        let node = arena.get(id)?;
                        if node.is_removed() {
                            return None;
                        }
                        // Only a shape these passes paint: lay-rs keeps a
                        // blur only for a shape it drew, so one it never
                        // draws here — outside this element's tree, under a
                        // hidden layer, or occluded — would never be kept,
                        // and every pass touching it would be grown over
                        // it for nothing.
                        let root = root_id?;
                        if occluded_ref.is_some_and(|set| set.contains(&NodeRef(id))) {
                            return None;
                        }
                        let mut reaches_root = false;
                        for ancestor in id.ancestors(arena) {
                            let n = arena.get(ancestor)?;
                            if n.is_removed() || n.get().hidden() {
                                return None;
                            }
                            if ancestor == root.0 {
                                reaches_root = true;
                                break;
                            }
                        }
                        if !reaches_root {
                            return None;
                        }
                        let layer = node.get().render_layer();
                        if layer.blend_mode != layers::prelude::BlendMode::BackgroundBlur
                            || layer.premultiplied_opacity <= 0.0
                        {
                            return None;
                        }
                        let b = layer.global_transformed_bounds.with_offset((dx, dy));
                        let ir: layers::skia::IRect = layers::skia::RoundOut::round_out(&b);
                        // What a kept blur of this shape was produced from,
                        // short of what lies beneath it: its place on the
                        // output, its shape and what of it the content
                        // leaves to the frost. lay-rs keys its kept blur on
                        // the same, and asks for a whole repaint itself when
                        // the backdrop beneath changes.
                        let mut rects = vec![b, *layer.rbounds.rect()];
                        rects.extend(layer.blur_bounds.map(|r| *r.rect()));
                        rects.extend(layer.opaque_region.iter().copied());
                        // The backdrop generation is what lay-rs bumps when
                        // damage lands beneath the shape: the kept blur is
                        // stale then, and a partial pass would blur part of
                        // the shape afresh and leave a seam.
                        let mut extra = vec![
                            layer.size.width,
                            layer.size.height,
                            f32::from_bits(layer.backdrop_generation as u32),
                            f32::from_bits((layer.backdrop_generation >> 32) as u32),
                        ];
                        for corner in [
                            layers::skia::rrect::Corner::UpperLeft,
                            layers::skia::rrect::Corner::UpperRight,
                            layers::skia::rrect::Corner::LowerRight,
                            layers::skia::rrect::Corner::LowerLeft,
                        ] {
                            let radius = layer.rbounds.radii(corner);
                            extra.push(radius.x);
                            extra.push(radius.y);
                        }
                        let inputs = hash_rects(rects.iter(), &extra);
                        // A blur lay-rs cannot keep — a fading layer, drawn
                        // in a group, or one under an image-cached ancestor,
                        // drawn offscreen — is blurred afresh by every pass
                        // and so always needs the whole shape. Nor can a
                        // partial pass replay a blur lay-rs did not in fact
                        // keep: it stores one only under conditions of its
                        // own (the pass's damage region has to contain the
                        // shape's whole bounds), and a shape recorded as kept
                        // here that it never stored is blurred in part by the
                        // next partial pass — a box with hard edges inside
                        // the frost.
                        let keepable = layer.premultiplied_opacity >= 1.0
                            && !id.ancestors(arena).skip(1).any(|ancestor| {
                                arena
                                    .get(ancestor)
                                    .is_some_and(|n| !n.is_removed() && n.get().is_image_cached())
                            })
                            && layers::drawing::kept_blur_rect(
                                NodeRef(id),
                                layer.backdrop_generation,
                            )
                            .is_some();
                        (!ir.is_empty()).then_some((NodeRef(id), ir, inputs, keepable))
                    })
                    .collect()
            });
        let blur_shapes: Vec<layers::skia::IRect> = {
            let mut kept = self.kept_blur_inputs.borrow_mut();
            kept.retain(|(root, node), _| {
                *root != self.output_root || shapes_with_inputs.iter().any(|(n, _, _, _)| n == node)
            });
            shapes_with_inputs
                .iter()
                .filter(|(node, _, inputs, keepable)| {
                    !keepable || kept.get(&(self.output_root, *node)) != Some(inputs)
                })
                .map(|(_, shape, _, _)| *shape)
                .collect()
        };
        let hits = |a: &layers::skia::IRect, b: &layers::skia::IRect| {
            a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
        };
        let covers = |a: &layers::skia::IRect, b: &layers::skia::IRect| {
            a.left <= b.left && a.top <= b.top && a.right >= b.right && a.bottom >= b.bottom
        };
        let union = |a: &layers::skia::IRect, b: &layers::skia::IRect| {
            layers::skia::IRect::from_ltrb(
                a.left.min(b.left),
                a.top.min(b.top),
                a.right.max(b.right),
                a.bottom.max(b.bottom),
            )
        };
        let mut rects = rects;
        let mut regions = rects.clone();
        if !blur_shapes.is_empty() {
            let mut grown = true;
            while grown {
                grown = false;
                for rect in rects.iter_mut() {
                    for shape in &blur_shapes {
                        if hits(rect, shape) && !covers(rect, shape) {
                            *rect = union(rect, shape);
                            grown = true;
                        }
                    }
                }
                // Merge passes that overlap, so no shape is blurred twice and
                // no pixel is painted twice.
                let mut merged: Vec<layers::skia::IRect> = Vec::with_capacity(rects.len());
                for rect in rects.drain(..) {
                    let mut rect = rect;
                    let mut i = 0;
                    while i < merged.len() {
                        if hits(&merged[i], &rect) {
                            rect = union(&rect, &merged.swap_remove(i));
                            grown = true;
                        } else {
                            i += 1;
                        }
                    }
                    merged.push(rect);
                }
                rects = merged;
            }
            // A pass grown over a shape that runs off the output is clipped
            // back to the output, but the damage region lay-rs gets keeps the
            // grown rect: lay-rs keeps a blur only from a pass whose region
            // contains the shape's whole bounds, off-output part included, so
            // a clipped region would never let it keep the blur of a window
            // hanging off an edge, and every pass touching it would blur it
            // afresh.
            regions = rects.clone();
            for rect in rects.iter_mut() {
                if let Some(clipped) = layers::skia::IRect::intersect(rect, &output_clip) {
                    *rect = clipped;
                }
            }
            let mut kept = self.kept_blur_inputs.borrow_mut();
            for (node, shape, inputs, _) in &shapes_with_inputs {
                let clipped = layers::skia::IRect::intersect(shape, &output_clip).unwrap_or(*shape);
                if rects.iter().any(|rect| covers(rect, &clipped)) {
                    kept.insert((self.output_root, *node), *inputs);
                }
            }
        }

        let scene_draw_t = std::time::Instant::now();
        scene.with_arena(|arena| {
            scene.with_renderable_arena(|renderable_arena| {
                let Some(root_id) = root_id else {
                    self.engine.clear_damage();
                    return;
                };
                // One pass per damage rect, each under a plain rectangular
                // clip. The rects used to be joined into one Skia region and
                // clipped in a single pass, but a region of more than one
                // rectangle is a path clip on this render target, and what
                // Skia painted under it was the region's bounding box for
                // some draws and the exact rects for others: with a window
                // repainting on another workspace and a card open above the
                // chrome, the bar and the dock shadow came out wiped in the
                // box's corners, cut along the card's edges. A rectangle
                // clips the same way for every draw. Damage arrives from the
                // tracker already merged, so the passes are few, and each
                // one culls what lies outside its own rect.
                for (rect, region_rect) in rects.iter().zip(&regions) {
                    let save_point = canvas.save();
                    canvas.clip_irect(*rect, Some(layers::skia::ClipOp::Intersect));
                    if let Some((dx, dy)) = translate {
                        canvas.translate((dx, dy));
                    }
                    // The rect is forwarded as the damage region so
                    // render_node_tree can cull whole untouched subtrees
                    // instead of re-walking them per frame.
                    let mut region = layers::skia::Region::new();
                    region.set_rect(*region_rect);
                    render_node_tree(
                        root_id,
                        arena,
                        renderable_arena,
                        canvas,
                        1.0,
                        occluded_ref,
                        Some(&region),
                        None,
                    );
                    canvas.restore_to_count(save_point);
                }
                self.engine.clear_damage();
            });
        });
        crate::render_phase_stats::record_scene_draw(scene_draw_t.elapsed());
        rects
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use layers::{
        taffy,
        types::{Color, Size},
    };

    /// A subtree hides what is below it only while an opaque layer in it fills
    /// the whole output, and only when asked to.
    #[test]
    fn an_opaque_floor_hides_what_is_below() {
        let engine = Engine::create(100.0, 100.0);
        let layer = |size: f32| {
            let layer = engine.new_layer();
            layer.set_layout_style(taffy::Style {
                position: taffy::Position::Absolute,
                ..Default::default()
            });
            layer.set_size(Size::points(size, size), None);
            layer
        };
        let scene_root = layer(100.0);
        engine.scene_set_root(scene_root.clone());
        let subtree = layer(100.0);
        scene_root.add_sublayer(&subtree).unwrap();
        let floor = layer(300.0);
        floor.set_position((-100.0, -100.0), None);
        floor.set_background_color(Color::new_rgba(0.0, 0.0, 0.0, 1.0), None);
        subtree.add_sublayer(&floor).unwrap();

        let mut scene = SceneElement::with_engine(engine.clone(), || true);
        scene.update();
        let plain = scene.for_plane_subtree(&subtree, (0.0, 0.0));
        let element = plain.clone().hiding_what_is_below();
        let regions = |e: &SceneElement| e.opaque_regions(Scale::from(1.0)).to_vec();
        let output = Rectangle::from_size((100, 100).into());
        assert_eq!(regions(&element), vec![output]);
        assert!(regions(&plain).is_empty());

        floor.set_position((10.0, -100.0), None);
        scene.update();
        assert!(regions(&element).is_empty(), "a strip is bare");

        floor.set_position((-100.0, -100.0), None);
        floor.set_opacity(0.5_f32, None);
        scene.update();
        assert!(regions(&element).is_empty(), "the floor is see-through");

        floor.set_opacity(1.0_f32, None);
        subtree.set_hidden(true);
        scene.update();
        assert!(regions(&element).is_empty(), "the subtree is hidden");
    }

    #[test]
    fn scene_counts_tell_shown_and_opaque_layers_apart() {
        let engine = Engine::create(100.0, 100.0);
        let layer = |alpha: f32| {
            let layer = engine.new_layer();
            layer.set_layout_style(taffy::Style {
                position: taffy::Position::Absolute,
                ..Default::default()
            });
            layer.set_size(Size::points(10.0, 10.0), None);
            layer.set_background_color(Color::new_rgba(1.0, 0.0, 0.0, alpha), None);
            layer
        };
        let root = layer(0.0);
        engine.scene_set_root(root.clone());
        let hidden = layer(1.0);
        for child in [&layer(1.0), &layer(0.5), &hidden] {
            root.add_sublayer(child).unwrap();
        }
        hidden.add_sublayer(&layer(1.0)).unwrap();
        hidden.set_hidden(true);

        let mut element = SceneElement::with_engine(engine, || true);
        element.update();
        assert_eq!(
            element.scene_counts(),
            SceneCounts {
                layers: 5,
                shown: 3,
                occluders: 1,
            }
        );
    }
}
