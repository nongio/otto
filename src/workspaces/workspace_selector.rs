use std::{
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, RwLock,
    },
    time::{Duration, Instant},
};

use layers::prelude::*;
use otto_kit::components::{
    label::TextAlign as KitTextAlign,
    text_input::{
        self, KeyMods, TextInput, TextInputRenderer, TextInputResponse, TextInputState,
        TextInputStyle,
    },
};
use smithay::{
    backend::input::{ButtonState, KeyState},
    input::{
        keyboard::ModifiersState,
        pointer::{CursorIcon, CursorImageStatus},
    },
    reexports::calloop::channel::Sender as CalloopSender,
    utils::Logical,
};

use crate::{
    interactive_view::ViewInteractions,
    theme::{self, theme_colors},
    utils::{
        button_press_scale, button_release_scale, draw_named_icon_any, draw_text_content,
        geometry::{self, PhysicalPoint, PhysicalSize},
    },
};

use super::workspace::WorkspaceView;

pub const WORKSPACE_SELECTOR_PREVIEW_WIDTH: f32 = 300.0;
const WORKSPACE_SELECTOR_GAP: f32 = 50.0;
/// Room above (30) and below (20) the previews inside the strip.
const STRIP_VERTICAL_PADDING: f32 = 50.0;
/// Two clicks closer together than this on the same label open the rename
/// editor.
const DOUBLE_CLICK_INTERVAL: Duration = Duration::from_millis(400);
/// Fraction of the preview width the rename field spans.
const RENAME_FIELD_WIDTH_RATIO: f32 = 0.8;
/// Longest workspace name the field accepts.
const WORKSPACE_NAME_MAX_CHARS: usize = 32;
/// How long a newly added workspace takes to expand into the strip.
const WORKSPACE_ENTER_SECS: f32 = 0.5;
/// Grace period after a workspace appears during which the post-render hook
/// leaves its width alone, so re-renders can't cut the enter animation short.
const WORKSPACE_ENTER_SETTLE: Duration = Duration::from_millis(700);
/// The distance from one workspace slot to the next along the strip, in scene
/// (physical) pixels — every item occupies exactly one of these, which is what
/// lets a reorder drag be a matter of counting slots.
const WORKSPACE_SLOT_PITCH: f32 = WORKSPACE_SELECTOR_PREVIEW_WIDTH + WORKSPACE_SELECTOR_GAP;
/// Scene (physical) pixels the pointer has to travel along the strip before a
/// press on a workspace becomes a reorder drag rather than a click.
const WORKSPACE_DRAG_THRESHOLD_PX: f32 = 10.0;
/// Key of the lifted copy of the workspace being dragged.
const WORKSPACE_DRAG_GHOST_KEY: &str = "workspace_selector_drag_ghost";
/// Key of the lifted copy's preview box — the part that must actually show the
/// workspace, and so the thing a test can measure.
const WORKSPACE_DRAG_GHOST_CONTENT_KEY: &str = "workspace_selector_drag_ghost_content";
/// How much bigger the dragged workspace is than the ones it is passing, so it
/// reads as lifted off the strip rather than sliding along it.
const WORKSPACE_DRAG_GHOST_SCALE: f32 = 1.025;

/// A workspace displaced by the drag sliding into the place the drag freed.
fn workspace_shift_transition() -> Transition {
    Transition::ease_out_quad(0.16)
}

/// The width every workspace item occupies in the strip once settled.
fn workspace_item_size() -> layers::types::Size {
    layers::types::Size {
        width: layers::taffy::style::Dimension::Length(
            WORKSPACE_SELECTOR_PREVIEW_WIDTH + WORKSPACE_SELECTOR_GAP,
        ),
        height: layers::taffy::style::Dimension::Percent(1.0),
    }
}

/// Collapsed width of a workspace item on its way out. Only the width changes —
/// the height stays a percentage so a scale or fullscreen change mid-animation
/// can't leave the departing item the wrong size.
fn workspace_item_collapsed_size() -> layers::types::Size {
    layers::types::Size {
        width: layers::taffy::style::Dimension::Length(0.0),
        height: layers::taffy::style::Dimension::Percent(1.0),
    }
}

/// The gap closing as a workspace leaves. The siblings slide because taffy
/// re-lays the row out against this width every frame.
fn workspace_collapse_transition() -> Transition {
    Transition::spring(0.5, 0.1)
}

/// Hash a physical size by its bit pattern (`f32` is not `Hash`).
fn hash_size<H: Hasher>(size: &PhysicalSize, state: &mut H) {
    size.w.to_bits().hash(state);
    size.h.to_bits().hash(state);
}

/// The geometry of one workspace preview, all in the physical scene space the
/// strip is laid out in. Shared by the strip and the lifted drag copy, which
/// must come out the same size.
#[derive(Clone, Copy, Debug)]
struct PreviewGeometry {
    /// The workspace at full size, never smaller than a pixel on either axis.
    workspace: PhysicalSize,
    /// The preview box the workspace is squeezed into.
    preview: PhysicalSize,
    /// A ratio, not a length: how far down the full-size workspace is squeezed
    /// to fit the preview box.
    ratio: f32,
    /// Height of the name label under the preview.
    label_height: f32,
}

impl PreviewGeometry {
    /// The preview of a workspace `workspace_size` big, on an output at
    /// `ui_scale` (its fractional scale, which sizes the label).
    fn new(workspace_size: PhysicalSize, ui_scale: f32) -> Self {
        let workspace = PhysicalSize::new(workspace_size.w.max(1.0), workspace_size.h.max(1.0));
        let preview_width = WORKSPACE_SELECTOR_PREVIEW_WIDTH;
        let ratio = preview_width / workspace.w;
        Self {
            workspace,
            preview: PhysicalSize::new(preview_width, workspace.h * ratio),
            ratio,
            label_height: 30.0 * ui_scale,
        }
    }

    /// Preview plus label: the height of a whole item.
    fn item_height(&self) -> f32 {
        self.preview.h + self.label_height
    }

    /// The label box under the preview.
    fn label(&self) -> PhysicalSize {
        PhysicalSize::new(self.preview.w, self.label_height)
    }
}

/// The strip's height, labels included, on an output whose workspaces are
/// `workspace_size` big at `ui_scale`.
pub(crate) fn strip_height_px(workspace_size: PhysicalSize, ui_scale: f32) -> f32 {
    PreviewGeometry::new(workspace_size, ui_scale).item_height() + STRIP_VERTICAL_PADDING
}

/// A press on a workspace preview that may become a reorder drag.
///
/// Modelled on the dock's icon drag ([`crate::workspaces::dock`]): a press is
/// only a drag once the pointer has travelled, the strip is measured in whole
/// slots, and the order is committed to the compositor on drop.
#[derive(Clone, Debug)]
struct WorkspaceDrag {
    /// Stable id of the workspace under the press — what the item layers are
    /// keyed by, and what survives the strip being permuted underneath it.
    index: usize,
    /// Where the press landed, in this output's physical scene space. Only
    /// its x matters to the drag, which runs along the strip.
    grab: PhysicalPoint,
    /// The line of the row the lifted copy rides along, in physical scene
    /// space. The pointer only carries it sideways: a drag towards the desktop
    /// must not pull the preview out of the strip.
    ghost_y: f32,
    /// Whether the pointer has travelled far enough for this to be a drag.
    active: bool,
    /// Position in the strip the drag started from.
    start_pos: usize,
    /// Position it currently occupies.
    pos: usize,
    /// Stable ids in the order the strip currently shows them.
    order: Vec<usize>,
}

/// How a press on a workspace ended.
pub(crate) enum WorkspaceDragEnd {
    /// The press never travelled far enough — it is a click.
    NotADrag,
    /// A real drag was dropped, moving the workspace from one position to
    /// another. `from == to` when it was put back where it started; the click
    /// is swallowed either way.
    Dropped { from: usize, to: usize },
}

/// The lifted copy of the workspace being dragged. Rendered as the last child
/// of the strip, so it paints over the workspaces it passes.
///
/// It mirrors the *workspace's own* scene nodes — the very nodes the preview
/// in the strip mirrors — and not the preview itself. Mirroring the preview
/// would be a mirror of a mirror, which lay-rs does not follow: the copy comes
/// out empty, and since the slot it was lifted out of is blanked at the same
/// time, the workspace simply vanishes for the length of the drag.
#[derive(Clone, Debug)]
struct WorkspaceGhostState {
    /// Stable id of the workspace it stands in for.
    index: usize,
    /// The workspace's windows subtree, mirrored live.
    workspace_node: Option<NodeRef>,
    /// Its wallpaper, which lives in a different plane and so is a second
    /// mirror — exactly as in the preview.
    background_node: Option<NodeRef>,
    /// The workspace at full size, which is what the mirrors are scaled down
    /// from.
    workspace_size: PhysicalSize,
    /// The label under the preview, so the lifted copy is legible as the
    /// workspace it is rather than an anonymous rectangle.
    name: String,
    /// Whether the workspace being carried is the one the user is on, which
    /// keeps its accent border while it travels.
    current: bool,
}

impl Hash for WorkspaceGhostState {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.hash(state);
        self.workspace_node.hash(state);
        self.background_node.hash(state);
        hash_size(&self.workspace_size, state);
        self.name.hash(state);
        self.current.hash(state);
    }
}

#[derive(Clone, Debug)]
pub struct WorkspaceDropTarget {
    pub workspace_index: usize,
    pub drop_layer: layers::prelude::Layer,
}

#[derive(Clone, Debug)]
pub struct WorkspaceViewState {
    name: String,
    index: usize,
    workspace_node: Option<NodeRef>,
    background_node: Option<NodeRef>,
    /// The workspace at full size: the output's mode, in physical pixels.
    workspace_size: PhysicalSize,
    fullscreen: bool,
    window_count: usize,
}

impl Hash for WorkspaceViewState {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        self.index.hash(state);
        self.workspace_node.hash(state);
        self.background_node.hash(state);
        hash_size(&self.workspace_size, state);
        self.fullscreen.hash(state);
        self.window_count.hash(state);
    }
}

/// Snapshot of an in-progress in-place rename, carried in the view state so
/// the label re-renders on every keystroke, caret move and blink.
#[derive(Clone, Debug)]
struct LabelEditState {
    /// Global index of the workspace being renamed.
    index: usize,
    input: TextInputState,
    style: TextInputStyle,
    caret_visible: bool,
}

impl Hash for LabelEditState {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.hash(state);
        self.input.hash(state);
        self.style.hash(state);
        self.caret_visible.hash(state);
    }
}

#[derive(Clone, Debug)]
pub struct WorkspaceSelectorViewState {
    workspaces: Vec<WorkspaceViewState>,
    current: usize,
    drop_hover_index: Option<usize>,
    /// Fractional scale of the output this selector renders on. Drives label
    /// sizing and pointer hit-test coordinate conversion (per-output).
    scale: f32,
    /// `Some` while a workspace label is being renamed on this output.
    editing: Option<LabelEditState>,
    /// Workspaces (by global index) collapsing out of the strip. They stay in
    /// the tree until the compositor drops them, so the row can animate.
    removing: Vec<usize>,
    /// The lifted copy of the workspace being dragged, if one is in flight.
    drag_ghost: Option<WorkspaceGhostState>,
    /// Whether an expose window is riding the pointer across this strip. The
    /// previews are drop targets then, not things being pointed at: no close
    /// button may appear and the drop-target darkening must not be cleared.
    window_drag: bool,
    /// Whether the desktop thumbnails follow their workspaces. Only while
    /// the strip is shown: a thumbnail is a mirror, and a mirror re-records
    /// the whole workspace (every window, titlebar blur included) on each
    /// commit of any window in it, seen or not.
    mirrors_live: bool,
}

impl Hash for WorkspaceSelectorViewState {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.workspaces.hash(state);
        self.current.hash(state);
        self.drop_hover_index.hash(state);
        self.scale.to_bits().hash(state);
        self.editing.hash(state);
        self.removing.hash(state);
        self.drag_ghost.hash(state);
        self.window_drag.hash(state);
        self.mirrors_live.hash(state);
    }
}

/// A live rename session: the widget plus which workspace it belongs to.
struct LabelEdit {
    index: usize,
    input: TextInput,
    /// Left edge of the field, in physical scene pixels. Pointer x is
    /// translated by it before reaching the widget.
    field_origin_x: f32,
    caret_visible: bool,
}

#[derive(Clone)]
pub struct WorkspaceSelectorView {
    pub layer: layers::prelude::Layer,
    pub view: layers::prelude::View<WorkspaceSelectorViewState>,
    /// Last pointer position over the strip, in this output's physical scene
    /// space.
    pub cursor_location: Arc<RwLock<PhysicalPoint>>,
    pub drop_targets: Arc<RwLock<Vec<WorkspaceDropTarget>>>,
    pub drop_hover_index: Arc<RwLock<Option<usize>>>,
    /// When each workspace first appeared in this selector, so the enter
    /// animation is left alone while it runs.
    known_indices: Arc<RwLock<HashMap<usize, Instant>>>,
    /// Workspaces the user asked to remove, collapsing out of the strip.
    removing: Arc<RwLock<HashSet<usize>>>,
    pressed_action: Arc<RwLock<Option<String>>>,
    /// Global logical origin of the output this selector lives on. Pointer
    /// events arrive in global logical space; subtracting this yields
    /// output-local coordinates for hit-testing (all output subtrees render
    /// at scene origin).
    output_origin: Arc<RwLock<smithay::utils::Point<f64, Logical>>>,
    /// Name of the output this selector belongs to. Add/remove act on this
    /// output only, so each display manages its own independent workspaces.
    output_name: Arc<RwLock<String>>,
    /// The rename session, if a label is being edited on this output.
    editing: Arc<RwLock<Option<LabelEdit>>>,
    /// Mirrors `editing.is_some()` for the keyboard path, which must not take
    /// the lock (and must see it from `Workspaces`, not from a selector).
    editing_flag: Arc<AtomicBool>,
    /// Last press: layer key, when, and how many clicks in a row — drives
    /// double-click-to-rename and word/all selection inside the field.
    last_click: Arc<RwLock<Option<(String, Instant, u32)>>>,
    /// Modifier state from the last key event, for shift-extended selection.
    modifiers: Arc<RwLock<ModifiersState>>,
    /// Carries `(output_name, workspace_index, name)` for a rename that ends
    /// without a `&mut Otto` at hand — losing keyboard focus mid-edit.
    rename_sender: CalloopSender<(String, usize, String)>,
    /// The press or reorder drag currently in flight on a workspace preview.
    drag: Arc<RwLock<Option<WorkspaceDrag>>>,
}

/// # WorkspaceSelectorView Layer Structure
///
/// ```diagram
/// WorkspaceSelectorView
/// ├── layer (view(render_workspace_selector_view))
/// │   ├── workspace_selector_view_content
/// │   │   └── workspace_selector_desktop_{x}
/// │   │       └── workspace_selector_desktop_content_{x}
/// │   │           ├── workspace_desktop_content_preview_{x}
/// │   │           └── workspace_selector_desktop_remove_{x}
/// │   └── workspace_selector_add
/// ```
///
/// - `layer`: The root layer for the window selector view.
///
///
impl WorkspaceSelectorView {
    pub fn new(
        _layers_engine: Arc<Engine>,
        layer: Layer,
        // Carries `(Some(output_name), workspace_position)` — removal is scoped
        // to the output this selector belongs to (workspaces are independent
        // per output). The `Option` lets the fullscreen-close path share the
        // channel with `None` for a lockstep removal.
        remove_sender: CalloopSender<(Option<String>, usize)>,
        editing_flag: Arc<AtomicBool>,
        rename_sender: CalloopSender<(String, usize, String)>,
    ) -> Self {
        let state = WorkspaceSelectorViewState {
            workspaces: Vec::new(),
            current: 0,
            drop_hover_index: None,
            scale: 1.0,
            editing: None,
            removing: Vec::new(),
            drag_ghost: None,
            window_drag: false,
            mirrors_live: false,
        };
        let view = View::new(
            "workspace_selector_view",
            state,
            render_workspace_selector_view,
        );
        layer.set_pointer_events(false);
        layer.set_position((0.0, -400.0), None);
        layer.set_opacity(1.0_f32, None);
        // Hidden until exposé slides it in: parked off-screen it would still
        // be a visible parent, and its desktop thumbnails would mirror every
        // workspace on every window commit (see `expose_show_all_apply`).
        layer.set_hidden(true);
        view.set_layer(layer.clone());

        let drop_targets = Arc::new(RwLock::new(Vec::new()));
        let drop_hover_index = Arc::new(RwLock::new(None));
        let pressed_action = Arc::new(RwLock::new(None));
        let removing: Arc<RwLock<HashSet<usize>>> = Arc::new(RwLock::new(HashSet::new()));
        let output_name = Arc::new(RwLock::new(String::new()));

        // Setup post-render hook to update drop targets and animate new workspaces
        let drop_targets_clone = drop_targets.clone();
        let known_indices: Arc<RwLock<HashMap<usize, Instant>>> =
            Arc::new(RwLock::new(HashMap::new()));
        let known_indices_for_hook = known_indices.clone();
        // Indices whose collapse animation has already been started, so a
        // re-render can't restart it (which would drop the completion callback
        // that actually removes the workspace).
        let collapsing: Arc<RwLock<HashSet<usize>>> = Arc::new(RwLock::new(HashSet::new()));
        let output_name_for_hook: Arc<RwLock<String>> = output_name.clone();
        let remove_sender_for_hook = remove_sender.clone();

        view.add_post_render_hook(move |state, view, _layer| {
            let targets: Vec<WorkspaceDropTarget> = state
                .workspaces
                .iter()
                .filter(|w| !state.removing.contains(&w.index))
                .filter_map(|w| {
                    let key = format!("workspace_selector_desktop_content_{}", w.index);
                    view.layer_by_key(&key).map(|layer| WorkspaceDropTarget {
                        workspace_index: w.index,
                        drop_layer: layer.clone(),
                    })
                })
                .collect();
            *drop_targets_clone.write().unwrap() = targets;

            // A close button sits over its own preview, in the strip's plane.
            // A frosted layer in a plane otherwise blurs only the planes below
            // it (the desktop behind the strip), and over the thumbnail it
            // reads as a flat translucent disc. The builder has no setter.
            for w in state.workspaces.iter() {
                let key = format!("workspace_selector_desktop_remove_{}", w.index);
                if let Some(button) = view.layer_by_key(&key) {
                    button.set_blur_include_content(true);
                }
            }

            // This hook is the single owner of every item's width: the render
            // function never declares it, so a re-render can't cut an enter or
            // leave animation short, and an item that never gets removed can't
            // be left collapsed to nothing.
            let mut known = known_indices_for_hook.write().unwrap();
            let mut collapsing = collapsing.write().unwrap();
            for w in state.workspaces.iter() {
                let is_new = !known.contains_key(&w.index);
                let appeared_at = *known.entry(w.index).or_insert_with(Instant::now);
                let entering = appeared_at.elapsed() < WORKSPACE_ENTER_SETTLE;
                let leaving = state.removing.contains(&w.index);
                let workspace_width = w.workspace_size.w.max(1.0);

                let key = format!("workspace_selector_desktop_{}", w.index);
                let wrap_key = format!("workspace_selector_desktop_wrap_{}", w.index);
                // Arm the collapse exactly once per workspace.
                let start_leaving = leaving && collapsing.insert(w.index);

                if let Some(layer) = view.layer_by_key(&key) {
                    if start_leaving {
                        let index = w.index;
                        let sender = remove_sender_for_hook.clone();
                        let output = output_name_for_hook.read().unwrap().clone();
                        let view_ref = view.clone();
                        layer
                            .set_size(
                                workspace_item_collapsed_size(),
                                workspace_collapse_transition(),
                            )
                            .then(move |_layer: &Layer, _| {
                                // The channel carries a POSITION, so resolve it
                                // now rather than at click time — an add or
                                // remove elsewhere may have shifted it while
                                // this item was collapsing.
                                let pos = view_ref
                                    .get_state()
                                    .workspaces
                                    .iter()
                                    .position(|w| w.index == index);
                                if let Some(pos) = pos {
                                    let _ = sender.send((Some(output.clone()), pos));
                                }
                            });
                    } else if is_new {
                        layer.set_size(layers::types::Size::points(0.0, 0.0), None);
                        layer.set_size(
                            workspace_item_size(),
                            Transition::ease_out(WORKSPACE_ENTER_SECS),
                        );
                    } else if !leaving && !entering {
                        layer.set_size(workspace_item_size(), None);
                    }
                }

                if let Some(wrap) = view.layer_by_key(&wrap_key) {
                    if start_leaving {
                        // Crop the preview against the shrinking wrap instead of
                        // scaling or fading it. Clipping is armed only for the
                        // collapse: at rest the remove button and its shadow
                        // overhang the wrap and must not be cut off.
                        wrap.set_clip_children(true, None);
                        // That overhang is why the button goes now rather than
                        // fading with the pointer — it would be clipped in half
                        // on the first frame of the collapse.
                        if let Some(button) = view
                            .layer_by_key(&format!("workspace_selector_desktop_remove_{}", w.index))
                        {
                            button.set_opacity(0.0_f32, None);
                        }
                    } else if is_new {
                        wrap.set_clip_children(false, None);
                        let offset_x = workspace_width / 2.0;
                        wrap.set_position(Point::new(offset_x, 0.0), None);
                        wrap.set_position(Point::new(0.0, 0.0), Transition::spring(1.2, 0.1));
                    } else if !leaving {
                        wrap.set_clip_children(false, None);
                        wrap.set_position(Point::new(0.0, 0.0), None);
                        wrap.set_opacity(1.0_f32, None);
                    }
                }
            }
            // Forget removed indices so re-added workspaces animate again
            known.retain(|idx, _| state.workspaces.iter().any(|w| w.index == *idx));
            collapsing.retain(|idx| state.removing.contains(idx));
        });

        Self {
            // engine: layers_engine,
            layer,
            view,
            cursor_location: Arc::new(RwLock::new(PhysicalPoint::default())),
            drop_targets,
            drop_hover_index,
            known_indices,
            removing,
            pressed_action,
            output_origin: Arc::new(RwLock::new(smithay::utils::Point::default())),
            output_name,
            editing: Arc::new(RwLock::new(None)),
            editing_flag,
            last_click: Arc::new(RwLock::new(None)),
            modifiers: Arc::new(RwLock::new(ModifiersState::default())),
            rename_sender,
            drag: Arc::new(RwLock::new(None)),
        }
    }

    /// Populate this selector from a single output's workspace set. Each
    /// output drives its own selector so previews reflect that output's
    /// content at that output's physical resolution: `workspace_size` is the
    /// output's mode and `scale` its own fractional scale.
    /// Show or hide the strip, and with it the thumbnails' link to their
    /// workspaces.
    ///
    /// Parked off-screen the strip still counts as shown, and hidden it is
    /// still a mirror: lay-rs marks a follower for repaint whenever its
    /// leader changes, wherever the follower sits. So hiding also detaches
    /// each thumbnail from the workspace it mirrors, and showing rebuilds
    /// the thumbnails, which attaches and records them afresh.
    pub fn set_visible(&self, visible: bool) {
        self.layer.set_hidden(!visible);
        let mut state = self.view.get_state();
        if state.mirrors_live == visible {
            return;
        }
        state.mirrors_live = visible;
        if !visible {
            let engine = &self.layer.engine;
            for w in &state.workspaces {
                let links = [
                    (
                        format!("workspace_selector_desktop_bg_mirror_{}", w.index),
                        w.background_node,
                    ),
                    (
                        format!("workspace_selector_desktop_content_mirror_{}", w.index),
                        w.workspace_node,
                    ),
                ];
                for (key, leader) in links {
                    let thumbnail = self.view.layer_by_key(&key);
                    let leader = leader.and_then(|node| engine.get_layer(&node));
                    if let (Some(thumbnail), Some(leader)) = (thumbnail, leader) {
                        leader.remove_follower_node(thumbnail.id());
                    }
                }
            }
        }
        self.view.update_state(&state);
    }

    pub fn set_workspaces(
        &self,
        workspaces: &[Arc<WorkspaceView>],
        current: usize,
        workspace_size: PhysicalSize,
        scale: f32,
    ) {
        let mut state = self.view.get_state();
        {
            let mut known = self.known_indices.write().unwrap();
            state.workspaces = workspaces
                .iter()
                .map(|w| WorkspaceViewState {
                    name: w.display_name(),
                    index: w.index,
                    workspace_node: Some(w.windows_layer.id()),
                    background_node: Some(w.wallpaper_group.id()),
                    workspace_size,
                    fullscreen: w.get_fullscreen_mode(),
                    window_count: w.windows_list.read().unwrap().len(),
                })
                .collect();
            known.retain(|idx, _| state.workspaces.iter().any(|w| w.index == *idx));
        }
        {
            // A workspace the compositor has dropped is no longer "removing";
            // one it refused to drop (last workspace, fullscreen with windows)
            // stays in the set until the collapse finishes, and the hook then
            // restores its width.
            let mut removing = self.removing.write().unwrap();
            removing.retain(|idx| state.workspaces.iter().any(|w| w.index == *idx));
            state.removing = {
                let mut list: Vec<usize> = removing.iter().copied().collect();
                list.sort_unstable();
                list
            };
        }
        state.current = current;
        state.scale = scale;
        // A reorder in flight owns the order of the strip: the compositor is
        // still holding the old one and would otherwise snap the workspaces
        // back under the drag every time anything else refreshes the selector.
        self.apply_drag_order(&mut state);
        self.view.update_state(&state);
    }

    /// Re-sort `state` into the order the drag has the strip in, if one is in
    /// flight.
    fn apply_drag_order(&self, state: &mut WorkspaceSelectorViewState) {
        let Some(order) = self
            .drag
            .read()
            .unwrap()
            .as_ref()
            .filter(|drag| drag.active)
            .map(|drag| drag.order.clone())
        else {
            return;
        };
        sort_state_to(state, &order);
    }

    /// Start collapsing `index` out of the strip. The compositor-side removal
    /// is sent when the collapse finishes (see the post-render hook), so the
    /// row can close the gap before the item leaves the tree.
    fn begin_remove(&self, index: usize) {
        {
            let mut removing = self.removing.write().unwrap();
            if !removing.insert(index) {
                return;
            }
        }
        let mut state = self.view.get_state();
        if !state.removing.contains(&index) {
            state.removing.push(index);
            state.removing.sort_unstable();
        }
        self.view.update_state(&state);
    }

    /// Is this workspace on its way out of the strip?
    fn is_removing(&self, index: usize) -> bool {
        self.removing.read().unwrap().contains(&index)
    }

    /// `(workspace index, window count)` for every preview, in the order they
    /// are laid out. What the previews are currently drawn from — stale here
    /// means a preview showing a window that has since moved or closed.
    pub fn preview_window_counts(&self) -> Vec<(usize, usize)> {
        self.view
            .get_state()
            .workspaces
            .iter()
            .map(|w| (w.index, w.window_count))
            .collect()
    }

    /// Set the global logical origin of the output hosting this selector, so
    /// pointer events (delivered in global logical space) can be converted to
    /// output-local coordinates for hit-testing.
    pub fn set_output_origin(&self, origin: smithay::utils::Point<f64, Logical>) {
        *self.output_origin.write().unwrap() = origin;
    }

    /// Set the name of the output this selector belongs to. Add/remove use it
    /// to scope the operation to this output.
    pub fn set_output_name(&self, name: &str) {
        let mut n = self.output_name.write().unwrap();
        if *n != name {
            *n = name.to_owned();
        }
    }

    /// Get current drop targets (updated after each render)
    pub fn get_drop_targets(&self) -> Vec<WorkspaceDropTarget> {
        self.drop_targets.read().unwrap().clone()
    }

    /// Set which workspace is being hovered during drag (for visual feedback)
    pub fn set_drop_hover(&self, workspace_index: Option<usize>) {
        *self.drop_hover_index.write().unwrap() = workspace_index;

        // Update view state to trigger re-render with new hover indication
        let mut state = self.view.get_state().clone();
        state.drop_hover_index = workspace_index;
        self.view.update_state(&state);
    }

    /// Mark whether an expose window drag is in flight over this strip. While
    /// it is, the previews stop reacting to the pointer as hover: the pointer
    /// is carrying a window, and the only feedback is the drop-target darkening
    /// driven by [`Self::set_drop_hover`].
    pub fn set_window_drag(&self, dragging: bool) {
        let mut state = self.view.get_state();
        if state.window_drag == dragging {
            return;
        }
        state.window_drag = dragging;
        self.view.update_state(&state);
    }

    /// Get the currently hovered workspace index
    pub fn get_drop_hover(&self) -> Option<usize> {
        *self.drop_hover_index.read().unwrap()
    }

    /// Is a label being renamed on this output?
    pub fn is_editing(&self) -> bool {
        self.editing.read().unwrap().is_some()
    }

    /// The workspace whose label is being renamed, if any.
    pub fn editing_index(&self) -> Option<usize> {
        self.editing.read().unwrap().as_ref().map(|e| e.index)
    }

    /// The name typed so far in the rename editor, if one is open.
    pub fn editing_value(&self) -> Option<String> {
        self.editing
            .read()
            .unwrap()
            .as_ref()
            .map(|e| e.input.value().to_string())
    }

    /// Open the in-place editor on `index`, pre-filled with its current name
    /// and fully selected — typing replaces the name, as everywhere else.
    fn start_editing(&self, index: usize, name: String) {
        let state = self.view.get_state();
        let key = format!("workspace_selector_desktop_label_{index}");
        let Some(label) = self.view.layer_by_key(&key) else {
            return;
        };
        let bounds = label.render_bounds_transformed();
        let field_width = rename_field_width(bounds.width());

        let mut input = TextInput::editing(name, rename_field_style(state.scale));
        input.state.max_chars = Some(WORKSPACE_NAME_MAX_CHARS);
        input.set_size(field_width, bounds.height());

        *self.editing.write().unwrap() = Some(LabelEdit {
            index,
            input,
            field_origin_x: bounds.x() + (bounds.width() - field_width) / 2.0,
            caret_visible: true,
        });
        self.editing_flag.store(true, Ordering::Relaxed);
        self.sync_edit_state();
    }

    /// Push the live widget's state into the view so the label redraws.
    fn sync_edit_state(&self) {
        let snapshot = self
            .editing
            .read()
            .unwrap()
            .as_ref()
            .map(|edit| LabelEditState {
                index: edit.index,
                input: edit.input.state.clone(),
                style: edit.input.style.clone(),
                caret_visible: edit.caret_visible,
            });
        let mut state = self.view.get_state();
        state.editing = snapshot;
        self.view.update_state(&state);
    }

    /// End the session and return `(workspace index, typed name)` — the caller
    /// decides whether to keep the name (commit) or drop it (cancel).
    fn end_editing(&self) -> Option<(usize, String)> {
        let edit = self.editing.write().unwrap().take()?;
        self.editing_flag.store(false, Ordering::Relaxed);
        self.sync_edit_state();
        Some((edit.index, edit.input.value().to_string()))
    }

    /// Toggle the caret for the blink timer. Returns false once the session is
    /// over, so the timer can drop itself.
    pub fn blink_caret(&self) -> bool {
        {
            let mut editing = self.editing.write().unwrap();
            let Some(edit) = editing.as_mut() else {
                return false;
            };
            edit.caret_visible = !edit.caret_visible;
        }
        self.sync_edit_state();
        true
    }

    /// Feed a pointer press at scene-space `x` into the field, counting clicks
    /// for word (2) and all (3) selection.
    fn field_pointer_down(&self, x: f32, click_count: u32, shift: bool) {
        {
            let mut editing = self.editing.write().unwrap();
            let Some(edit) = editing.as_mut() else {
                return;
            };
            let local_x = x - edit.field_origin_x;
            edit.input.on_pointer_down(local_x, click_count, shift);
            edit.caret_visible = true;
        }
        self.sync_edit_state();
    }

    /// Extend the selection while the button is held.
    fn field_pointer_drag(&self, x: f32) {
        {
            let mut editing = self.editing.write().unwrap();
            let Some(edit) = editing.as_mut() else {
                return;
            };
            let local_x = x - edit.field_origin_x;
            edit.input.on_pointer_drag(local_x);
        }
        self.sync_edit_state();
    }

    fn field_pointer_up(&self) {
        if let Some(edit) = self.editing.write().unwrap().as_mut() {
            edit.input.on_pointer_up();
        }
    }

    // ── Reorder drag ────────────────────────────────────────────────────
    //
    // Dragging a workspace along the strip changes its place in it. The shape
    // is the dock's icon reorder: a press is only a drag once the pointer has
    // travelled, the workspace it passes shift out of its way as it goes so
    // the drop target is visible before the button comes up, and the order is
    // written back to the compositor on drop.

    /// Is a workspace being dragged along this strip right now?
    #[cfg(test)]
    fn is_dragging(&self) -> bool {
        self.drag
            .read()
            .unwrap()
            .as_ref()
            .is_some_and(|drag| drag.active)
    }

    /// Record a press on the workspace `index`. Nothing happens yet: the press
    /// only becomes a drag once the pointer has moved
    /// [`WORKSPACE_DRAG_THRESHOLD_PX`] along the strip, so a plain click still
    /// switches workspace (and a double click still renames).
    fn begin_drag(&self, index: usize, grab: PhysicalPoint) {
        if self.is_removing(index) {
            return;
        }
        *self.drag.write().unwrap() = Some(WorkspaceDrag {
            index,
            grab,
            ghost_y: 0.0,
            active: false,
            start_pos: 0,
            pos: 0,
            order: Vec::new(),
        });
    }

    /// Drop a press that never became a drag.
    fn cancel_drag(&self) {
        *self.drag.write().unwrap() = None;
    }

    /// Advance an in-flight drag. Returns whether the drag has taken over the
    /// pointer, in which case the caller must not treat the motion as hovering.
    fn drag_update(&self, location: PhysicalPoint) -> bool {
        let Some(mut drag) = self.drag.read().unwrap().clone() else {
            return false;
        };
        let x = location.x;
        if !drag.active {
            if (x - drag.grab.x).abs() < WORKSPACE_DRAG_THRESHOLD_PX {
                return false;
            }
            if !self.activate_drag(&mut drag) {
                // Nothing draggable under the press after all — forget it, so
                // the release still counts as a click.
                *self.drag.write().unwrap() = None;
                return false;
            }
        }

        // Clamp to the strip: a workspace cannot be pushed off either end.
        let last = drag.order.len().saturating_sub(1);
        let min = -(drag.start_pos as f32) * WORKSPACE_SLOT_PITCH;
        let max = last.saturating_sub(drag.start_pos) as f32 * WORKSPACE_SLOT_PITCH;
        let travel = (x - drag.grab.x).clamp(min, max);
        self.place_ghost(PhysicalPoint::new(drag.grab.x + travel, drag.ghost_y));

        // Round to the nearest slot, so the workspace changes places once it
        // has covered half of one.
        let target = (drag.start_pos as f32 + travel / WORKSPACE_SLOT_PITCH).round() as isize;
        let target = target.clamp(0, last as isize) as usize;
        if target != drag.pos {
            self.move_dragged_workspace(&mut drag, target);
        }

        *self.drag.write().unwrap() = Some(drag);
        true
    }

    /// Turn a press that has moved far enough into a real drag: lift the
    /// workspace out of the strip into a copy that paints over its neighbours,
    /// and leave its slot standing empty.
    ///
    /// Returns `false` when there is nothing to lift (the workspace went away
    /// under the press), leaving the strip untouched.
    fn activate_drag(&self, drag: &mut WorkspaceDrag) -> bool {
        let state = self.view.get_state();
        let order: Vec<usize> = state.workspaces.iter().map(|w| w.index).collect();
        let Some(pos) = order.iter().position(|index| *index == drag.index) else {
            return false;
        };
        let wrap_key = format!("workspace_selector_desktop_wrap_{}", drag.index);
        let Some(wrap) = self.view.layer_by_key(&wrap_key) else {
            return false;
        };
        let bounds = wrap.render_bounds_transformed();
        if bounds.width() <= 0.0 || bounds.height() <= 0.0 {
            return false;
        }

        drag.active = true;
        drag.start_pos = pos;
        drag.pos = pos;
        drag.order = order;
        drag.ghost_y = geometry::layer_center(&wrap).y;

        // The slot keeps its place in the strip — it is the gap the workspace
        // leaves behind — but shows nothing while the lifted copy has it.
        if let Some(item) = self
            .view
            .layer_by_key(&format!("workspace_selector_desktop_{}", drag.index))
        {
            item.set_opacity(0.0_f32, None);
        }
        // The pointer stops hovering the moment the drag takes it over, so a
        // button revealed before the lift would otherwise stay frozen on. Every
        // preview's, not just the dragged one's: the button showing when the
        // drag starts belongs to whichever workspace the pointer was over.
        for index in &drag.order {
            if let Some(button) = self
                .view
                .layer_by_key(&format!("workspace_selector_desktop_remove_{index}"))
            {
                button.set_opacity(0.0_f32, None);
                button.set_scale(Point::new(0.8, 0.8), None);
            }
        }

        let mut state = self.view.get_state();
        let Some(w) = state
            .workspaces
            .iter()
            .find(|w| w.index == drag.index)
            .cloned()
        else {
            return false;
        };
        state.drag_ghost = Some(WorkspaceGhostState {
            index: drag.index,
            workspace_node: w.workspace_node,
            background_node: w.background_node,
            workspace_size: w.workspace_size,
            name: w.name.clone(),
            current: pos == state.current,
        });
        self.view.update_state(&state);

        // The copy takes the pointer with it from the first frame, and grows
        // into the lift rather than appearing already raised.
        self.place_ghost(PhysicalPoint::new(drag.grab.x, drag.ghost_y));
        if let Some(ghost) = self.view.layer_by_key(WORKSPACE_DRAG_GHOST_KEY) {
            ghost.set_scale(Point::new(1.0, 1.0), None);
            ghost.set_scale(
                Point::new(WORKSPACE_DRAG_GHOST_SCALE, WORKSPACE_DRAG_GHOST_SCALE),
                Some(Transition::ease_out_quad(0.15)),
            );
        }
        true
    }

    /// Centre the lifted copy on `centre`, in this output's physical scene
    /// space. The ghost is an absolutely-positioned child of the strip anchored
    /// at its own centre, so its offset is simply the distance from the strip's
    /// origin — read live, since the strip slides in and out with expose.
    fn place_ghost(&self, centre: PhysicalPoint) {
        let Some(ghost) = self.view.layer_by_key(WORKSPACE_DRAG_GHOST_KEY) else {
            return;
        };
        let offset = centre - geometry::layer_origin(&self.layer);
        ghost.set_position(geometry::layer_point(offset), None);
    }

    /// Move the dragged workspace to `new_pos` in the strip and slide every
    /// workspace it displaced one slot the other way.
    fn move_dragged_workspace(&self, drag: &mut WorkspaceDrag, new_pos: usize) {
        let old_pos = drag.pos;
        if new_pos == old_pos || old_pos >= drag.order.len() || new_pos >= drag.order.len() {
            return;
        }
        let displaced: Vec<usize> = if new_pos > old_pos {
            drag.order[old_pos + 1..=new_pos].to_vec()
        } else {
            drag.order[new_pos..old_pos].to_vec()
        };
        let index = drag.order.remove(old_pos);
        drag.order.insert(new_pos, index);
        drag.pos = new_pos;

        let mut state = self.view.get_state();
        // Sorted against the drag's own order, not the one recorded on `self`:
        // the caller is holding the updated drag and has not written it back yet.
        sort_state_to(&mut state, &drag.order);
        self.view.update_state(&state);

        // The displaced workspaces have just been re-laid-out one slot along.
        // Put them back where they were and let them slide into the new place,
        // or the reorder reads as a jump and the drop target is never visible.
        let shift = if new_pos > old_pos {
            WORKSPACE_SLOT_PITCH
        } else {
            -WORKSPACE_SLOT_PITCH
        };
        for index in displaced {
            if let Some(item) = self
                .view
                .layer_by_key(&format!("workspace_selector_desktop_{index}"))
            {
                item.set_position(Point::new(shift, 0.0), None);
                item.set_position(Point::new(0.0, 0.0), Some(workspace_shift_transition()));
            }
        }
    }

    /// Finish whatever the press turned into: a real drag drops the workspace
    /// into the slot it landed on and reports the move for the compositor to
    /// commit, anything else is a click.
    pub(crate) fn end_drag(&self) -> WorkspaceDragEnd {
        let Some(drag) = self.drag.write().unwrap().take() else {
            return WorkspaceDragEnd::NotADrag;
        };
        if !drag.active {
            return WorkspaceDragEnd::NotADrag;
        }

        // The strip has been flat and still for the length of the drag, so the
        // slot the workspace landed in can simply be measured.
        let target = self
            .view
            .layer_by_key(&format!("workspace_selector_desktop_wrap_{}", drag.index))
            .map(|wrap| geometry::layer_center(&wrap));

        let selector = self.clone();
        let index = drag.index;
        let land = move || {
            if let Some(item) = selector
                .view
                .layer_by_key(&format!("workspace_selector_desktop_{index}"))
            {
                item.set_opacity(1.0_f32, None);
            }
            let mut state = selector.view.get_state();
            if state
                .drag_ghost
                .as_ref()
                .is_some_and(|ghost| ghost.index == index)
            {
                state.drag_ghost = None;
                selector.view.update_state(&state);
            }
        };

        match (self.view.layer_by_key(WORKSPACE_DRAG_GHOST_KEY), target) {
            (Some(ghost), Some(centre)) => {
                let offset = centre - geometry::layer_origin(&self.layer);
                ghost.set_scale(Point::new(1.0, 1.0), Some(Transition::ease_out_quad(0.18)));
                ghost
                    .set_position(
                        geometry::layer_point(offset),
                        Some(Transition::ease_out_quad(0.18)),
                    )
                    .on_finish(move |_: &Layer, _| land(), true);
            }
            _ => land(),
        }

        WorkspaceDragEnd::Dropped {
            from: drag.start_pos,
            to: drag.pos,
        }
    }

    /// Count this press as part of a click run on `key`.
    fn register_click(&self, key: &str) -> u32 {
        let mut last = self.last_click.write().unwrap();
        let count = match last.as_ref() {
            Some((last_key, at, count))
                if last_key == key && at.elapsed() < DOUBLE_CLICK_INTERVAL =>
            {
                count + 1
            }
            _ => 1,
        };
        *last = Some((key.to_string(), Instant::now(), count));
        count
    }
}

/// Width of the rename field inside a label layer `label_width` wide.
fn rename_field_width(label_width: f32) -> f32 {
    label_width * RENAME_FIELD_WIDTH_RATIO
}

/// The rename field's style for an output at `scale`, matching the label it
/// replaces (same family and size, centered).
fn rename_field_style(scale: f32) -> TextInputStyle {
    TextInputStyle::with_theme(crate::theme::kit_theme())
        .with_scale(scale)
        .with_align(KitTextAlign::Center)
        .with_text_style(otto_kit::typography::styles::TITLE_2)
}

/// Draw the rename field centered in the label layer it replaces.
fn draw_rename_field(edit: LabelEditState) -> Option<ContentDrawFunction> {
    let draw = move |canvas: &layers::skia::Canvas, w: f32, h: f32| -> layers::skia::Rect {
        let field_width = rename_field_width(w);
        canvas.save();
        canvas.translate(((w - field_width) / 2.0, 0.0));
        TextInputRenderer::render(
            canvas,
            &edit.input,
            &edit.style,
            field_width,
            h,
            edit.caret_visible,
        );
        canvas.restore();
        layers::skia::Rect::from_xywh(0.0, 0.0, w, h)
    };
    Some(draw.into())
}

/// Re-sort the strip into `order` (stable workspace ids). `current` is a
/// position, so it has to be re-resolved through the workspace it was pointing
/// at, or the selected border stays behind on whatever slid into that slot.
fn sort_state_to(state: &mut WorkspaceSelectorViewState, order: &[usize]) {
    let current_index = state.workspaces.get(state.current).map(|w| w.index);
    state.workspaces.sort_by_key(|w| {
        order
            .iter()
            .position(|index| *index == w.index)
            .unwrap_or(usize::MAX)
    });
    if let Some(index) = current_index {
        if let Some(pos) = state.workspaces.iter().position(|w| w.index == index) {
            state.current = pos;
        }
    }
}

/// The workspace a hovered layer key belongs to, for the keys a reorder drag
/// may start from. The remove button and the add button are not among them:
/// pressing those is never the start of a drag.
fn workspace_index_of_key(key: &str) -> Option<usize> {
    key.strip_prefix("workspace_selector_desktop_label_")
        .or_else(|| key.strip_prefix("workspace_selector_desktop_"))
        .and_then(|index| index.parse::<usize>().ok())
}

/// How dark a workspace preview gets while it is pressed or is the drop
/// target of a dragged window: the opacity of the black over it.
const PREVIEW_DIM_ALPHA: f32 = 0.6;

/// Key of the layer that darkens a workspace preview.
fn preview_dim_key(workspace_index: usize) -> String {
    format!("workspace_selector_desktop_dim_{}", workspace_index)
}

/// Darken a workspace preview, or lift the darkening.
///
/// A layer over the thumbnail rather than a colour filter on its mirrors: a
/// lay-rs colour filter only applies to an image-cached layer, and the
/// thumbnail's cache sits on the wrapper above the mirrors (and is off for
/// the workspace on screen).
fn set_preview_dimmed(
    view: &View<WorkspaceSelectorViewState>,
    workspace_index: usize,
    dimmed: bool,
) {
    if let Some(dim) = view.layer_by_key(preview_dim_key(workspace_index).as_str()) {
        let opacity = if dimmed { 1.0_f32 } else { 0.0 };
        dim.set_opacity(opacity, Transition::ease_out_quad(0.15));
    }
}

fn render_workspace_selector_view(
    state: &WorkspaceSelectorViewState,
    view: &View<WorkspaceSelectorViewState>,
) -> LayerTree {
    let workspaces = state.workspaces.clone();
    let mirrors_live = state.mirrors_live;

    // The tallest item, in physical pixels: the strip is sized to it.
    let max_item_height = workspaces.iter().fold(0.0_f32, |max_h, w| {
        max_h.max(PreviewGeometry::new(w.workspace_size, state.scale).item_height())
    });
    let workspaces_tree = workspaces
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let workspace_index = w.index;
            let current = i == state.current;
            // The hover carries the workspace *view* index (that is what the
            // drop targets are keyed by). Comparing it to the position only
            // held while the two ran one apart — adding and removing
            // workspaces breaks that, and the wrong item lit up.
            let is_drop_hover = state.drop_hover_index == Some(workspace_index) && !current;

            let mut border_width = 0.0;
            let border_color = crate::theme::accent_color();

            if current {
                border_width = 8.0;
            }
            let geom = PreviewGeometry::new(w.workspace_size, state.scale);

            LayerTreeBuilder::with_key(format!(
                "workspace_selector_desktop_{}",
                workspace_index.clone()
            ))
            .layout_style(taffy::Style {
                position: taffy::Position::Relative,
                display: taffy::Display::Flex,
                flex_direction: taffy::FlexDirection::Column,
                align_items: Some(taffy::AlignItems::Center),
                justify_content: Some(taffy::AlignContent::Center),
                ..Default::default()
            })
            .children(vec![LayerTreeBuilder::with_key(format!(
                "workspace_selector_desktop_wrap_{}",
                workspace_index.clone()
            ))
            .layout_style(taffy::Style {
                position: taffy::Position::Absolute,
                display: taffy::Display::Flex,
                flex_direction: taffy::FlexDirection::Column,
                // Centred, so the collapse crops the preview evenly from both
                // sides instead of eating it from the right.
                align_items: Some(taffy::AlignItems::Center),
                justify_content: Some(taffy::AlignContent::Center),
                // Half a gap of inset on each side, with an auto width, so the
                // wrap is always the item's width minus one gap. During the
                // collapse that keeps a full gap on both sides of the cropped
                // preview instead of letting the neighbour crowd in — taffy
                // clamps the width at zero once the item is narrower than a gap.
                inset: taffy::Rect {
                    left: taffy::LengthPercentageAuto::Length(WORKSPACE_SELECTOR_GAP / 2.0),
                    right: taffy::LengthPercentageAuto::Length(WORKSPACE_SELECTOR_GAP / 2.0),
                    top: taffy::LengthPercentageAuto::Auto,
                    bottom: taffy::LengthPercentageAuto::Auto,
                },
                ..Default::default()
            })
            .size((
                layers::types::Size {
                    width: layers::taffy::style::Dimension::Auto,
                    height: layers::taffy::style::Dimension::Length(geom.item_height()),
                },
                None,
            ))
            .children(vec![
                LayerTreeBuilder::with_key(format!(
                    "workspace_selector_desktop_content_{}",
                    workspace_index.clone()
                ))
                .layout_style(taffy::Style {
                    ..Default::default()
                })
                .position(Point::new(0.0, 0.0))
                .size((geometry::layer_size(geom.preview), None))
                .on_pointer_move({
                    let view_ref = view.clone();
                    move |_layer: &Layer, _x, _y| {
                        // A drag sweeps the pointer across every preview it
                        // passes, and the release leaves it parked on one.
                        // None of that is hovering — the pointer is carrying a
                        // workspace, or an expose window, not pointing at one —
                        // so no close button may appear for as long as either
                        // is riding the cursor.
                        let state = view_ref.get_state();
                        if state.drag_ghost.is_some() || state.window_drag {
                            return;
                        }
                        let key = format!("workspace_selector_desktop_remove_{}", workspace_index);
                        if let Some(remove_button) = view_ref.layer_by_key(key.as_str()) {
                            remove_button.set_opacity(1.0_f32, Transition::spring(0.3, 0.1));
                            remove_button
                                .set_scale(Point::new(1.0, 1.0), Transition::spring(0.3, 0.1));
                        }
                    }
                })
                .on_pointer_out({
                    let view_ref = view.clone();
                    move |layer: &Layer, x, y| {
                        // Nothing was revealed while a window was being
                        // dragged across, so there is nothing to hide either.
                        if view_ref.get_state().window_drag {
                            return;
                        }
                        let key = format!("workspace_selector_desktop_remove_{}", workspace_index);
                        let Some(remove_button) = view_ref.layer_by_key(key.as_str()) else {
                            return;
                        };
                        // Reaching for the button crosses out of the preview, so the
                        // engine emits Out here (after the Move that revealed it) and
                        // the button would vanish under the cursor. Keep it shown while
                        // the pointer is still over the preview or over the button.
                        // lay-rs hands the pointer over in the scene's
                        // physical pixels.
                        let pointer = PhysicalPoint::new(x, y);
                        if geometry::layer_contains(layer, pointer)
                            || geometry::layer_contains(&remove_button, pointer)
                        {
                            return;
                        }
                        remove_button.set_opacity(0.0_f32, Transition::spring(0.3, 0.1));
                        remove_button.set_scale(Point::new(0.8, 0.8), Transition::spring(0.3, 0.1));
                    }
                })
                .children::<LayerTree>({
                    let children: Vec<Option<LayerTree>> = vec![
                        // The two mirrors below are laid out at the workspace's full
                        // size and scaled down, and an image cache is as large as the
                        // layer it belongs to — on the mirrors themselves it kept two
                        // full-screen surfaces per workspace (some 44 MiB on a
                        // 2880×1920 output) to show a thumbnail. This wrapper is the
                        // thumbnail's own size, so the cache is too.
                        //
                        // Cached for the current workspace too, or every frame of
                        // the exposé animation drew all its windows a second time,
                        // for pictures that had not changed. A commit still
                        // repaints the cache, which costs what drawing straight in
                        // did, at the thumbnail's size.
                        Some(
                            LayerTreeBuilder::with_key(format!(
                                "workspace_selector_desktop_mirrors_{}",
                                w.index
                            ))
                            .layout_style(taffy::Style {
                                position: taffy::Position::Absolute,
                                ..Default::default()
                            })
                            .position(Point::new(0.0, 0.0))
                            .size((geometry::layer_size(geom.preview), None))
                            .image_cache(true)
                            .children::<LayerTree>(vec![
                                // The wallpaper lives in the shared background_plane (own KMS
                                // plane), outside the windows subtree mirrored below — mirror
                                // it separately so the preview shows the full desktop.
                                Some(
                                    LayerTreeBuilder::with_key(format!(
                                        "workspace_selector_desktop_bg_mirror_{}",
                                        workspace_index.clone()
                                    ))
                                    .layout_style(taffy::Style {
                                        position: taffy::Position::Absolute,
                                        ..Default::default()
                                    })
                                    .size((geometry::layer_size(geom.workspace), None))
                                    .scale(Point::new(geom.ratio, geom.ratio))
                                    .replicate_node(w.background_node.filter(|_| mirrors_live))
                                    .picture_cached(true)
                                    .border_corner_radius(BorderRadius::new_single(
                                        otto_kit::corners::radius(20.0 / geom.ratio),
                                    ))
                                    .clip_children(true)
                                    .clip_content(true)
                                    .pointer_events(false)
                                    .build()
                                    .unwrap(),
                                ),
                                Some(
                                    LayerTreeBuilder::with_key(format!(
                                        "workspace_selector_desktop_content_mirror_{}",
                                        workspace_index.clone()
                                    ))
                                    .layout_style(taffy::Style {
                                        position: taffy::Position::Absolute,
                                        ..Default::default()
                                    })
                                    .size((geometry::layer_size(geom.workspace), None))
                                    .scale(Point::new(geom.ratio, geom.ratio))
                                    .replicate_node(w.workspace_node.filter(|_| mirrors_live))
                                    .picture_cached(true)
                                    .border_corner_radius(BorderRadius::new_single(
                                        otto_kit::corners::radius(20.0 / geom.ratio),
                                    ))
                                    .clip_children(true)
                                    .clip_content(true)
                                    .pointer_events(true)
                                    .on_pointer_press({
                                        let view_ref = view.clone();
                                        move |_layer: &Layer, _x, _y| {
                                            set_preview_dimmed(&view_ref, workspace_index, true);
                                        }
                                    })
                                    // The darkening also marks the drop target of an
                                    // expose window drag; that one is owned by the
                                    // drop-hover state, not by the pointer crossing
                                    // the preview, so leave it alone for the drag.
                                    .on_pointer_release({
                                        let view_ref = view.clone();
                                        move |_layer: &Layer, _x, _y| {
                                            if view_ref.get_state().window_drag {
                                                return;
                                            }
                                            set_preview_dimmed(&view_ref, workspace_index, false);
                                        }
                                    })
                                    .on_pointer_out({
                                        let view_ref = view.clone();
                                        move |_layer: &Layer, _x, _y| {
                                            if view_ref.get_state().window_drag {
                                                return;
                                            }
                                            set_preview_dimmed(&view_ref, workspace_index, false);
                                        }
                                    })
                                    .build()
                                    .unwrap(),
                                ),
                            ])
                            .build()
                            .unwrap(),
                        ),
                        Some(
                            LayerTreeBuilder::with_key(preview_dim_key(workspace_index))
                                .layout_style(taffy::Style {
                                    position: taffy::Position::Absolute,
                                    ..Default::default()
                                })
                                .position(Point::new(0.0, 0.0))
                                .size((geometry::layer_size(geom.preview), None))
                                .background_color(Color::new_rgba(0.0, 0.0, 0.0, PREVIEW_DIM_ALPHA))
                                .border_corner_radius(BorderRadius::new_single(
                                    otto_kit::corners::radius(20.0),
                                ))
                                .opacity((
                                    if is_drop_hover { 1.0 } else { 0.0 },
                                    Some(Transition::ease_out_quad(0.15)),
                                ))
                                .pointer_events(false)
                                .build()
                                .unwrap(),
                        ),
                        Some(
                            LayerTreeBuilder::with_key(format!(
                                "workspace_selector_desktop_border_{}",
                                w.index
                            ))
                            .layout_style(taffy::Style {
                                position: taffy::Position::Absolute,
                                ..Default::default()
                            })
                            .position(Point::new(0.0, 0.0))
                            .size((
                                layers::types::Size {
                                    width: layers::taffy::style::Dimension::Percent(1.0),
                                    height: layers::taffy::style::Dimension::Percent(1.0),
                                },
                                None,
                            ))
                            .border_width((border_width, None))
                            .border_color(border_color)
                            .border_corner_radius(BorderRadius::new_single(
                                otto_kit::corners::radius(20.0),
                            ))
                            .pointer_events(false)
                            .build()
                            .unwrap(),
                        ),
                        // Only show remove button if not current workspace and not a non-empty fullscreen workspace
                        (!(current || w.fullscreen && w.window_count > 0)).then(|| -> LayerTree {
                            LayerTreeBuilder::with_key(format!(
                                "workspace_selector_desktop_remove_{}",
                                w.index
                            ))
                            .layout_style(taffy::Style {
                                position: taffy::Position::Absolute,
                                ..Default::default()
                            })
                            .anchor_point(Point::new(0.5, 0.5))
                            .scale(Point::new(0.2, 0.2))
                            .opacity((0.0, None))
                            .position(Point::new(geom.preview.w, 0.0))
                            .size((
                                layers::types::Size {
                                    width: layers::taffy::style::Dimension::Length(50.0),
                                    height: layers::taffy::style::Dimension::Length(50.0),
                                },
                                None,
                            ))
                            // The strip's own material: a thicker one all but
                            // hides the frost.
                            .background_color(crate::theme::chrome_material(
                                theme_colors().material_medium,
                            ))
                            .blend_mode(crate::theme::chrome_blend_mode())
                            .border_corner_radius(BorderRadius::new_single(25.0))
                            .content(draw_named_icon_any(
                                &["close-symbolic", "window-close-symbolic"],
                                10.0,
                            ))
                            .shadow_color((Color::new_rgba(0.0, 0.0, 0.0, 0.2), None))
                            .shadow_offset(((0.0, 0.0).into(), None))
                            .shadow_radius((5.0, None))
                            // Not image-cached: a cached layer paints its own
                            // frost into its offscreen, where nothing lies
                            // behind it, so the button would not be frosted.
                            .on_pointer_press(button_press_scale(0.9))
                            .on_pointer_release(button_release_scale())
                            .build()
                            .unwrap()
                        }),
                    ];
                    children
                })
                .build()
                .unwrap(),
                LayerTreeBuilder::with_key(format!("workspace_selector_desktop_label_{}", w.index))
                    .layout_style(taffy::Style {
                        position: taffy::Position::Relative,
                        ..Default::default()
                    })
                    // A fixed width, not a percentage: the label is cropped
                    // along with the preview while the item collapses instead
                    // of re-centring its text in a shrinking box.
                    .size((geometry::layer_size(geom.label()), None))
                    .content(
                        match state.editing.as_ref().filter(|e| e.index == w.index) {
                            // Renaming: the field takes the label's place, so the
                            // row keeps its geometry and nothing below it moves.
                            Some(edit) => draw_rename_field(edit.clone()),
                            None => draw_text_content(
                                w.name.clone(),
                                theme::text_styles::title_3_regular(),
                                layers::skia::textlayout::TextAlign::Center,
                            ),
                        },
                    )
                    .build()
                    .unwrap(),
            ])
            .build()
            .unwrap()])
            .build()
            .unwrap()
        })
        .collect();
    LayerTreeBuilder::with_key("workspace_selector_view")
        .layout_style(taffy::Style {
            position: taffy::Position::Absolute,
            display: taffy::Display::Flex,
            justify_content: Some(taffy::JustifyContent::Center),
            align_items: Some(taffy::AlignItems::Center),
            ..Default::default()
        })
        .size((
            layers::types::Size {
                width: layers::taffy::style::Dimension::Percent(1.0),
                height: layers::taffy::style::Dimension::Auto,
            },
            None,
        ))
        .background_color(crate::theme::chrome_material(
            theme_colors().material_medium,
        ))
        .blend_mode(crate::theme::chrome_blend_mode())
        .shadow_color(theme_colors().shadow)
        .shadow_offset(((0.0, -5.0).into(), None))
        .shadow_radius((20.0, None))
        .children({
            let mut children = vec![
                LayerTreeBuilder::with_key("workspace_selector_view_content")
                    .layout_style(taffy::Style {
                        display: taffy::Display::Flex,
                        flex_direction: taffy::FlexDirection::Row,
                        align_items: Some(taffy::AlignItems::Center),
                        justify_content: Some(taffy::AlignContent::Center),
                        gap: taffy::length(0.0_f32),
                        padding: taffy::Rect {
                            bottom: taffy::length(20.0_f32),
                            top: taffy::length(30.0_f32),
                            left: taffy::length(10.0_f32),
                            right: taffy::length(10.0_f32),
                        },
                        ..Default::default()
                    })
                    .size((
                        layers::types::Size {
                            width: layers::taffy::style::Dimension::Percent(1.0),
                            height: layers::taffy::style::Dimension::Length(
                                max_item_height + STRIP_VERTICAL_PADDING,
                            ),
                        },
                        None,
                    ))
                    .children(workspaces_tree)
                    .build()
                    .unwrap(),
                LayerTreeBuilder::default()
                    .key("workspace_selector_desktop_add")
                    .layout_style(taffy::Style {
                        ..Default::default()
                    })
                    .size((
                        layers::types::Size {
                            width: layers::taffy::style::Dimension::Length(80.0),
                            height: layers::taffy::style::Dimension::Length(80.0),
                        },
                        None,
                    ))
                    .content(draw_named_icon_any(
                        &["plus-symbolic", "list-add-symbolic"],
                        0.0,
                    ))
                    .image_cache(true)
                    .on_pointer_press(button_press_scale(0.9))
                    .on_pointer_release(button_release_scale())
                    .build()
                    .unwrap(),
            ];
            // The workspace being dragged, mirrored as the LAST child of the
            // strip so it paints over the ones it passes — it is the thing
            // being moved, not one more preview sliding among them.
            //
            // Neither its position nor its scale is declared here: the drag
            // drives both imperatively, and a re-render (a window opening in a
            // preview, say) must not yank the copy back off the pointer.
            if let Some(ghost) = state.drag_ghost.as_ref() {
                children.push(drag_ghost_tree(ghost, state.scale));
            }
            children
        })
        .build()
        .unwrap()
}

/// Build the lifted copy of the workspace being dragged.
///
/// A self-contained preview rather than a mirror of the one in the strip:
/// same two source nodes, same scale, same rounded crop, plus the label — so
/// what the user picks up looks like the workspace they pressed. It takes no
/// pointer events; the drag owns the pointer until the button comes up.
fn drag_ghost_tree(ghost: &WorkspaceGhostState, ui_scale: f32) -> LayerTree {
    let geom = PreviewGeometry::new(ghost.workspace_size, ui_scale);

    let mirror = |key: &str, node: Option<NodeRef>| {
        LayerTreeBuilder::with_key(key.to_string())
            .layout_style(taffy::Style {
                position: taffy::Position::Absolute,
                ..Default::default()
            })
            .size((geometry::layer_size(geom.workspace), None))
            .scale(Point::new(geom.ratio, geom.ratio))
            .replicate_node(node)
            .picture_cached(true)
            .image_cache(true)
            .border_corner_radius(BorderRadius::new_single(otto_kit::corners::radius(
                20.0 / geom.ratio,
            )))
            .clip_children(true)
            .clip_content(true)
            .pointer_events(false)
            .build()
            .unwrap()
    };

    LayerTreeBuilder::with_key(WORKSPACE_DRAG_GHOST_KEY)
        .layout_style(taffy::Style {
            position: taffy::Position::Absolute,
            display: taffy::Display::Flex,
            flex_direction: taffy::FlexDirection::Column,
            align_items: Some(taffy::AlignItems::Center),
            inset: taffy::Rect {
                left: taffy::LengthPercentageAuto::Length(0.0),
                top: taffy::LengthPercentageAuto::Length(0.0),
                right: taffy::LengthPercentageAuto::Auto,
                bottom: taffy::LengthPercentageAuto::Auto,
            },
            ..Default::default()
        })
        .size((
            geometry::layer_size(PhysicalSize::new(geom.preview.w, geom.item_height())),
            None,
        ))
        // Anchored at its own centre, so the position the drag writes is where
        // the pointer is, and the lift scales about the middle instead of
        // walking off to the right.
        .anchor_point(Point::new(0.5, 0.5))
        .pointer_events(false)
        .children(vec![
            LayerTreeBuilder::with_key(WORKSPACE_DRAG_GHOST_CONTENT_KEY)
                .layout_style(taffy::Style {
                    position: taffy::Position::Relative,
                    ..Default::default()
                })
                .size((geometry::layer_size(geom.preview), None))
                .pointer_events(false)
                .children(vec![
                    mirror(
                        "workspace_selector_drag_ghost_bg_mirror",
                        ghost.background_node,
                    ),
                    mirror(
                        "workspace_selector_drag_ghost_content_mirror",
                        ghost.workspace_node,
                    ),
                    LayerTreeBuilder::with_key("workspace_selector_drag_ghost_border")
                        .layout_style(taffy::Style {
                            position: taffy::Position::Absolute,
                            ..Default::default()
                        })
                        .position(Point::new(0.0, 0.0))
                        .size((
                            layers::types::Size {
                                width: layers::taffy::style::Dimension::Percent(1.0),
                                height: layers::taffy::style::Dimension::Percent(1.0),
                            },
                            None,
                        ))
                        .border_width((if ghost.current { 8.0 } else { 0.0 }, None))
                        .border_color(crate::theme::accent_color())
                        .border_corner_radius(BorderRadius::new_single(otto_kit::corners::radius(
                            20.0,
                        )))
                        .pointer_events(false)
                        .build()
                        .unwrap(),
                ])
                .build()
                .unwrap(),
            LayerTreeBuilder::with_key("workspace_selector_drag_ghost_label")
                .layout_style(taffy::Style {
                    position: taffy::Position::Relative,
                    ..Default::default()
                })
                .size((geometry::layer_size(geom.label()), None))
                .content(draw_carried_label(&ghost.name, ui_scale))
                .pointer_events(false)
                .build()
                .unwrap(),
        ])
        .build()
        .unwrap()
}

/// The name under the workspace being carried, on a plate of its own.
///
/// Free-floating text over whatever the drag is passing — other workspace
/// names, the windows inside the previews — runs together with it. The plate
/// is drawn to the width of the text rather than the width of the label box,
/// so it reads as a tag on the thing being carried and not as a bar across it.
///
/// Geometry matches exposé's window-title plate (see
/// [`crate::workspaces::window_selector`]): the same padding, the same corner
/// radius, both taken times the scale, and the corner routed through
/// [`otto_kit::corners::radius`] so a desktop configured with square corners
/// gets square ones here too.
///
/// `ui_scale` is the scale of the output this selector is on — every length
/// below is in physical pixels, which is the space the draw canvas is in.
fn draw_carried_label(text: &str, ui_scale: f32) -> Option<ContentDrawFunction> {
    let text = text.to_string();
    let mut text_style = theme::text_styles::title_3_regular();
    let foreground_paint = layers::skia::Paint::new(theme_colors().text_primary.c4f(), None);
    text_style.set_foreground_paint(&foreground_paint);
    let family = crate::config::Config::with(|c| c.font_family.clone());
    text_style.set_font_families(&[family]);

    let mut paragraph_style = layers::skia::textlayout::ParagraphStyle::new();
    paragraph_style.set_text_direction(layers::skia::textlayout::TextDirection::LTR);
    paragraph_style.set_text_style(&text_style);
    paragraph_style.set_text_align(layers::skia::textlayout::TextAlign::Center);
    paragraph_style.set_max_lines(1);
    paragraph_style.set_ellipsis("…");

    // The same material the selector's own surfaces use, so the plate is light
    // on a light theme and dark on a dark one without asking which is on.
    let plate_color = theme_colors().material_medium;
    let pad_x_px = 10.0 * ui_scale;
    let pad_y_px = 5.0 * ui_scale;
    let radius_px = otto_kit::corners::radius(8.0 * ui_scale);

    let draw = move |canvas: &layers::skia::Canvas, w: f32, h: f32| -> layers::skia::Rect {
        let mut builder = crate::utils::FONT_CACHE.with(|font_cache| {
            layers::skia::textlayout::ParagraphBuilder::new(
                &paragraph_style,
                font_cache.font_collection.clone(),
            )
        });
        let mut paragraph = builder.add_text(&text).build();
        paragraph.layout(w);

        // `max_intrinsic_width` is the width the line wants; clamped to the box
        // so a long name gives a full-width plate rather than one running off
        // the sides, and the ellipsis does the rest.
        let text_width_px = paragraph.max_intrinsic_width().min(w);
        let plate_width_px = (text_width_px + pad_x_px * 2.0).min(w);
        let plate_height_px = (paragraph.height() + pad_y_px * 2.0).min(h);
        let plate = layers::skia::Rect::from_xywh(
            (w - plate_width_px) / 2.0,
            (h - plate_height_px) / 2.0,
            plate_width_px,
            plate_height_px,
        );
        let mut paint = layers::skia::Paint::new(plate_color.c4f(), None);
        paint.set_anti_alias(true);
        canvas.draw_round_rect(plate, radius_px, radius_px, &paint);

        paragraph.paint(canvas, (0.0, (h - paragraph.height()) / 2.0));
        layers::skia::Rect::from_xywh(0.0, 0.0, w, h)
    };
    Some(draw.into())
}

/// How long the caret stays on (and off) while renaming.
const CARET_BLINK_INTERVAL: Duration = Duration::from_millis(530);

impl WorkspaceSelectorView {
    /// Open the rename editor on `index`: grab the keyboard so keys reach the
    /// field instead of the focused window, and start the caret blinking.
    fn begin_rename<B: crate::state::Backend>(
        &self,
        index: usize,
        otto: &mut crate::Otto<B>,
        seat: &smithay::input::Seat<crate::Otto<B>>,
        serial: smithay::utils::Serial,
    ) {
        let name = self
            .view
            .get_state()
            .workspaces
            .iter()
            .find(|w| w.index == index)
            .map(|w| w.name.clone())
            .unwrap_or_default();
        self.start_editing(index, name);
        if !self.is_editing() {
            return;
        }

        if let Some(keyboard) = seat.get_keyboard() {
            let view = crate::interactive_view::InteractiveView {
                view: Box::new(self.clone()),
            };
            keyboard.set_focus(
                otto,
                Some(crate::focus::KeyboardFocusTarget::View(view)),
                serial,
            );
        }

        let selector = self.clone();
        let _ = otto.handle.insert_source(
            smithay::reexports::calloop::timer::Timer::from_duration(CARET_BLINK_INTERVAL),
            move |_, _, _| {
                if selector.blink_caret() {
                    smithay::reexports::calloop::timer::TimeoutAction::ToDuration(
                        CARET_BLINK_INTERVAL,
                    )
                } else {
                    smithay::reexports::calloop::timer::TimeoutAction::Drop
                }
            },
        );
    }

    /// Close the editor, keeping the typed name when `commit`.
    fn finish_rename<B: crate::state::Backend>(&self, otto: &mut crate::Otto<B>, commit: bool) {
        let Some((index, value)) = self.end_editing() else {
            return;
        };
        if commit {
            let output = self.output_name.read().unwrap().clone();
            otto.workspaces
                .rename_workspace(&output, index, Some(value));
        }
        // The keyboard was ours for the duration of the edit — hand it back to
        // the workspace the user is looking at.
        //
        // Deferred to an idle callback because Enter and Escape arrive from
        // inside key delivery, which runs with the seat keyboard's internal
        // lock held: setting focus there takes the same lock and deadlocks the
        // compositor.
        let current = self.view.get_state().current;
        otto.handle.insert_idle(move |otto| {
            otto.focus_top_window_or_clear(current);
        });
    }

    /// Pointer location in this output's physical scene space. Events arrive
    /// in global logical coordinates; output subtrees render at the scene
    /// origin. The scale is this output's own, set by
    /// [`Self::set_workspaces`].
    fn scene_location(&self, location: smithay::utils::Point<f64, Logical>) -> PhysicalPoint {
        let origin = *self.output_origin.read().unwrap();
        let scale = self.view.get_state().scale as f64;
        geometry::output_local_physical(location, origin, scale)
    }

    /// How many clicks in a row landed on `key`, according to the last press.
    fn click_count_for(&self, key: &str) -> u32 {
        self.last_click
            .read()
            .unwrap()
            .as_ref()
            .filter(|(last_key, _, _)| last_key == key)
            .map(|(_, _, count)| *count)
            .unwrap_or(0)
    }
}

impl<Backend: crate::state::Backend> ViewInteractions<Backend> for WorkspaceSelectorView {
    fn id(&self) -> Option<usize> {
        self.view
            .layer
            .read()
            .unwrap()
            .as_ref()
            .map(|l| l.id.0.into())
    }

    fn is_alive(&self) -> bool {
        !self
            .view
            .layer
            .read()
            .unwrap()
            .as_ref()
            .map(|l| l.hidden())
            .unwrap_or(true)
    }
    /// Entering the strip carries a position but no motion event, so record it
    /// here too — a click right after the pointer arrives must not act on the
    /// last position the strip saw.
    fn on_enter(&self, event: &smithay::input::pointer::MotionEvent) {
        *self.cursor_location.write().unwrap() = self.scene_location(event.location);
    }

    fn on_motion(
        &self,
        _seat: &smithay::input::Seat<crate::Otto<Backend>>,
        data: &mut crate::Otto<Backend>,
        event: &smithay::input::pointer::MotionEvent,
    ) {
        let state = self.view.get_state().clone();
        let location = self.scene_location(event.location);
        // A reorder drag owns the pointer until it is released — nothing on the
        // strip is being hovered while a workspace is riding the cursor.
        if self.drag_update(location) {
            data.set_cursor(&CursorImageStatus::Named(CursorIcon::Grabbing));
            *self.cursor_location.write().unwrap() = location;
            return;
        }
        // A drag inside the rename field extends the selection, and the cursor
        // stays an I-beam over it.
        if let Some(edit_index) = self.editing_index() {
            let field_key = format!("workspace_selector_desktop_label_{edit_index}");
            if self
                .view
                .hover_layer(&field_key, &geometry::layer_point(location))
            {
                self.field_pointer_drag(location.x);
                data.set_cursor(&CursorImageStatus::Named(CursorIcon::Text));
                *self.cursor_location.write().unwrap() = location;
                return;
            }
        }

        let hit = geometry::layer_point(location);
        let mut hover = false;
        if self
            .view
            .hover_layer("workspace_selector_desktop_add", &hit)
        {
            hover = true;
        }
        for w in state.workspaces.iter() {
            if self.is_removing(w.index) {
                continue;
            }
            if self
                .view
                .hover_layer(&format!("workspace_selector_desktop_{}", w.index), &hit)
            {
                hover = true;
                break;
            }
            if self.view.hover_layer(
                &format!("workspace_selector_desktop_remove_{}", w.index),
                &hit,
            ) {
                hover = true;
                break;
            }
        }

        if hover {
            let cursor = CursorImageStatus::Named(CursorIcon::Pointer);
            data.set_cursor(&cursor);
        } else {
            let cursor = CursorImageStatus::Named(CursorIcon::default());
            data.set_cursor(&cursor);
        }
        let mut cursor_location = self.cursor_location.write().unwrap();
        *cursor_location = location;
    }
    fn on_button(
        &self,
        _seat: &smithay::input::Seat<crate::Otto<Backend>>,
        otto: &mut crate::Otto<Backend>,
        event: &smithay::input::pointer::ButtonEvent,
    ) {
        let location = *self.cursor_location.read().unwrap();
        let state = self.view.get_state().clone();
        let get_position_worspace_by_index = |index: usize| -> Option<usize> {
            state.workspaces.iter().position(|w| w.index == index)
        };
        let hovered_key = |location: PhysicalPoint| -> Option<String> {
            let loc = &geometry::layer_point(location);
            // check add first so it has priority over overlaps
            if self.view.hover_layer("workspace_selector_desktop_add", loc) {
                return Some("workspace_selector_desktop_add".to_string());
            }

            for w in state.workspaces.iter() {
                // A workspace collapsing out of the strip is not a target: it
                // is shrinking under the cursor and about to disappear.
                if self.is_removing(w.index) {
                    continue;
                }
                let remove_key = format!("workspace_selector_desktop_remove_{}", w.index);
                if self.view.hover_layer(&remove_key, loc) {
                    return Some(remove_key);
                }

                // The label is checked before the workspace it belongs to:
                // clicking it renames, clicking the preview switches.
                let label_key = format!("workspace_selector_desktop_label_{}", w.index);
                if self.view.hover_layer(&label_key, loc) {
                    return Some(label_key);
                }

                let workspace_key = format!("workspace_selector_desktop_{}", w.index);
                if self.view.hover_layer(&workspace_key, loc) {
                    return Some(workspace_key);
                }
            }
            None
        };

        match event.state {
            ButtonState::Pressed => {
                let key = hovered_key(location);

                if let Some(edit_index) = self.editing_index() {
                    let field_key = format!("workspace_selector_desktop_label_{edit_index}");
                    if key.as_deref() == Some(field_key.as_str()) {
                        // Inside the field: place the caret, or select a word
                        // (2 clicks) / everything (3).
                        let count = self.register_click(&field_key);
                        let shift = self.modifiers.read().unwrap().shift;
                        self.field_pointer_down(location.x, count, shift);
                        *self.pressed_action.write().unwrap() = key;
                        return;
                    }
                    // Anywhere else commits, then the click does its usual job.
                    self.finish_rename(otto, true);
                }

                if let Some(key) = key.as_deref() {
                    self.register_click(key);
                }
                // A press on a workspace may turn into a reorder; it only does
                // once the pointer travels, so the click still switches to it.
                if let Some(index) = key.as_deref().and_then(workspace_index_of_key) {
                    self.begin_drag(index, location);
                }
                let mut pressed = self.pressed_action.write().unwrap();
                *pressed = key;
            }
            ButtonState::Released => {
                // Dropping a workspace commits the new order and eats the
                // click: the release that ends a drag must not also switch to
                // the workspace it happened to land on.
                match self.end_drag() {
                    WorkspaceDragEnd::Dropped { from, to } => {
                        *self.pressed_action.write().unwrap() = None;
                        if from != to {
                            let output = self.output_name.read().unwrap().clone();
                            otto.workspaces
                                .reorder_workspace_on_output(&output, from, to);
                        }
                        return;
                    }
                    WorkspaceDragEnd::NotADrag => self.cancel_drag(),
                }
                let release_key = hovered_key(location);

                if self.is_editing() {
                    self.field_pointer_up();
                    *self.pressed_action.write().unwrap() = None;
                    return;
                }
                let mut pressed = self.pressed_action.write().unwrap();
                if let (Some(pressed_key), Some(release_key)) = (pressed.clone(), release_key) {
                    if pressed_key == release_key {
                        if release_key == "workspace_selector_desktop_add" {
                            // Add a workspace to THIS output only (workspaces are
                            // independent per output).
                            let name = self.output_name.read().unwrap().clone();
                            otto.workspaces.add_workspace_to_output(&name);
                        } else if let Some(index) = release_key
                            .strip_prefix("workspace_selector_desktop_remove_")
                            .and_then(|idx| idx.parse::<usize>().ok())
                        {
                            // Collapse it out of the strip; the post-render hook
                            // owns the animation and tells Otto to drop the
                            // workspace once the gap has closed.
                            self.begin_remove(index);
                        } else if let Some(index) = release_key
                            .strip_prefix("workspace_selector_desktop_label_")
                            .and_then(|idx| idx.parse::<usize>().ok())
                        {
                            if self.click_count_for(&release_key) >= 2 {
                                // Second click on the label: rename in place,
                                // and don't switch workspace under the editor.
                                self.begin_rename(index, otto, _seat, event.serial);
                            } else if let Some(pos) = get_position_worspace_by_index(index) {
                                otto.set_current_workspace_index(pos);
                            }
                        } else if let Some(index) = release_key
                            .strip_prefix("workspace_selector_desktop_")
                            .and_then(|idx| idx.parse::<usize>().ok())
                        {
                            // Navigate to workspace
                            if let Some(pos) = get_position_worspace_by_index(index) {
                                otto.set_current_workspace_index(pos);
                            }
                        }
                    }
                }
                *pressed = None;
            }
        }
    }

    fn on_modifiers(&self, modifiers: ModifiersState) {
        *self.modifiers.write().unwrap() = modifiers;
    }

    fn on_key_with_data(
        &self,
        event: &smithay::input::keyboard::KeysymHandle<'_>,
        key_state: KeyState,
        data: &mut crate::Otto<Backend>,
    ) {
        if key_state != KeyState::Pressed || !self.is_editing() {
            return;
        }
        // Keys with no meaning in the field are swallowed: the grab is
        // exclusive.
        let mods = *self.modifiers.read().unwrap();
        let held = KeyMods {
            shift: mods.shift,
            ctrl: mods.ctrl,
            alt: mods.alt,
            logo: mods.logo,
        };
        let Some((key, key_mods)) = text_input::key_for(event.modified_sym(), None, held) else {
            return;
        };

        let response = {
            let mut editing = self.editing.write().unwrap();
            let Some(edit) = editing.as_mut() else {
                return;
            };
            edit.caret_visible = true;
            edit.input.on_key(key, key_mods)
        };

        match response {
            TextInputResponse::Commit => self.finish_rename(data, true),
            TextInputResponse::Cancel => self.finish_rename(data, false),
            // Clipboard integration needs a data device on the seat; the field
            // itself is ready for it (see `TextInputResponse::Clipboard`).
            TextInputResponse::Clipboard(_) | TextInputResponse::Ignored => {}
            TextInputResponse::Changed | TextInputResponse::Moved => self.sync_edit_state(),
        }
    }

    /// Losing the keyboard (a window took focus, expose closed) commits what
    /// was typed rather than dropping it.
    fn on_keyboard_leave(&self) {
        if let Some((index, value)) = self.end_editing() {
            let output = self.output_name.read().unwrap().clone();
            let _ = self.rename_sender.send((output, index, value));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspaces::workspace::WorkspaceView;
    use smithay::reexports::calloop::channel::channel;

    /// A selector strip holding `count` workspaces on a 2000×1000 output,
    /// settled into its layout. The channel receivers are handed back with it:
    /// dropping them would break the senders the selector holds.
    #[allow(clippy::type_complexity)]
    fn selector_with(
        count: usize,
    ) -> (
        Arc<Engine>,
        WorkspaceSelectorView,
        Vec<Arc<WorkspaceView>>,
        (
            smithay::reexports::calloop::channel::Channel<(Option<String>, usize)>,
            smithay::reexports::calloop::channel::Channel<(String, usize, String)>,
        ),
    ) {
        let engine = Engine::create(2000.0, 1000.0);
        let root = engine.new_layer();
        root.set_layout_style(taffy::Style {
            position: taffy::Position::Absolute,
            ..Default::default()
        });
        root.set_size(layers::types::Size::points(2000.0, 1000.0), None);
        let _ = engine.add_layer(&root);

        let workspaces_layer = engine.new_layer();
        let _ = root.add_sublayer(&workspaces_layer);
        let overlay_layer = engine.new_layer();
        let _ = root.add_sublayer(&overlay_layer);
        let background = engine.new_layer();
        let bottom = engine.new_layer();

        let selector_layer = engine.new_layer();
        let _ = root.add_sublayer(&selector_layer);

        let (remove_tx, remove_rx) = channel::<(Option<String>, usize)>();
        let (rename_tx, rename_rx) = channel::<(String, usize, String)>();
        let selector = WorkspaceSelectorView::new(
            engine.clone(),
            selector_layer,
            remove_tx,
            Arc::new(AtomicBool::new(false)),
            rename_tx,
        );

        let workspaces: Vec<Arc<WorkspaceView>> = (0..count)
            .map(|i| {
                Arc::new(WorkspaceView::new(
                    i + 1,
                    engine.clone(),
                    &workspaces_layer,
                    overlay_layer.clone(),
                    &background,
                    &bottom,
                ))
            })
            .collect();
        selector.set_workspaces(&workspaces, 0, PhysicalSize::new(1000.0, 600.0), 1.0);

        // The strip is parked off screen until expose slides it in; put it on
        // screen so the previews have real bounds to measure against.
        selector.layer.set_position((0.0, 0.0), None);
        settle(&engine);
        (engine, selector, workspaces, (remove_rx, rename_rx))
    }

    /// Run the engine until the strip's spring animations land.
    fn settle(engine: &Arc<Engine>) {
        for _ in 0..200 {
            engine.update(0.016);
        }
    }

    #[test]
    fn preview_geometry_scales_the_workspace_into_the_preview_width() {
        let geom = PreviewGeometry::new(PhysicalSize::new(2000.0, 1200.0), 1.5);
        assert_eq!(geom.ratio, WORKSPACE_SELECTOR_PREVIEW_WIDTH / 2000.0);
        assert_eq!(
            (geom.preview.w, geom.preview.h),
            (WORKSPACE_SELECTOR_PREVIEW_WIDTH, 180.0)
        );
        // The label follows the output's own scale; the preview does not.
        assert_eq!(geom.label_height, 45.0);
        assert_eq!(geom.item_height(), 225.0);
        // A degenerate workspace never divides by zero.
        let empty = PreviewGeometry::new(PhysicalSize::new(0.0, 0.0), 1.0);
        assert_eq!((empty.workspace.w, empty.workspace.h), (1.0, 1.0));
    }

    /// The workspaces in the order the strip currently shows them.
    fn strip_order(selector: &WorkspaceSelectorView) -> Vec<usize> {
        selector
            .view
            .get_state()
            .workspaces
            .iter()
            .map(|w| w.index)
            .collect()
    }

    /// The physical scene-space centre of a workspace's preview.
    fn preview_centre(selector: &WorkspaceSelectorView, index: usize) -> PhysicalPoint {
        let wrap = selector
            .view
            .layer_by_key(&format!("workspace_selector_desktop_wrap_{index}"))
            .expect("the workspace should be laid out");
        geometry::layer_center(&wrap)
    }

    /// A pointer `slots` slots along the strip from `grab`.
    fn drag_to(grab: PhysicalPoint, slots: f32) -> PhysicalPoint {
        PhysicalPoint::new(grab.x + WORKSPACE_SLOT_PITCH * slots, grab.y)
    }

    #[test]
    fn dragging_a_workspace_past_its_neighbour_swaps_them() {
        let (_engine, selector, _ws, _rx) = selector_with(3);
        let order = strip_order(&selector);
        let grab = preview_centre(&selector, order[0]);

        selector.begin_drag(order[0], grab);
        assert!(selector.drag_update(drag_to(grab, 1.0)));
        assert!(selector.is_dragging());
        assert_eq!(
            strip_order(&selector),
            vec![order[1], order[0], order[2]],
            "the neighbour should have moved out of the way"
        );
    }

    #[test]
    fn half_a_slot_is_not_enough_to_swap() {
        let (_engine, selector, _ws, _rx) = selector_with(3);
        let order = strip_order(&selector);
        let grab = preview_centre(&selector, order[0]);

        selector.begin_drag(order[0], grab);
        assert!(selector.drag_update(drag_to(grab, 0.45)));
        assert_eq!(strip_order(&selector), order);
        assert!(selector.drag_update(drag_to(grab, 0.55)));
        assert_eq!(strip_order(&selector), vec![order[1], order[0], order[2]]);
    }

    #[test]
    fn a_short_press_is_a_click_not_a_drag() {
        let (_engine, selector, _ws, _rx) = selector_with(3);
        let order = strip_order(&selector);
        let grab = preview_centre(&selector, order[0]);

        selector.begin_drag(order[0], grab);
        // A hand that wobbles is still clicking.
        assert!(!selector.drag_update(PhysicalPoint::new(grab.x + 4.0, grab.y)));
        assert!(!selector.is_dragging());
        assert!(
            matches!(selector.end_drag(), WorkspaceDragEnd::NotADrag),
            "the click must not be swallowed"
        );
        assert_eq!(strip_order(&selector), order);
    }

    #[test]
    fn a_drag_carries_a_workspace_all_the_way_across_and_back() {
        let (_engine, selector, _ws, _rx) = selector_with(4);
        let order = strip_order(&selector);
        let grab = preview_centre(&selector, order[0]);

        selector.begin_drag(order[0], grab);
        assert!(selector.drag_update(drag_to(grab, 3.0)));
        assert_eq!(
            strip_order(&selector),
            vec![order[1], order[2], order[3], order[0]]
        );

        // And back again in one motion: everything it passed shifts the other way.
        assert!(selector.drag_update(drag_to(grab, 0.0)));
        assert_eq!(strip_order(&selector), order);
    }

    #[test]
    fn a_drag_cannot_push_a_workspace_off_the_end() {
        let (_engine, selector, _ws, _rx) = selector_with(3);
        let order = strip_order(&selector);
        let grab = preview_centre(&selector, order[2]);

        selector.begin_drag(order[2], grab);
        assert!(selector.drag_update(drag_to(grab, 12.0)));
        assert_eq!(
            strip_order(&selector),
            order,
            "the last workspace has nowhere further to go"
        );
    }

    #[test]
    fn dropping_reports_the_move_and_swallows_the_click() {
        let (engine, selector, _ws, _rx) = selector_with(3);
        let order = strip_order(&selector);
        let grab = preview_centre(&selector, order[0]);

        selector.begin_drag(order[0], grab);
        assert!(selector.drag_update(drag_to(grab, 2.0)));
        match selector.end_drag() {
            WorkspaceDragEnd::Dropped { from, to } => assert_eq!((from, to), (0, 2)),
            WorkspaceDragEnd::NotADrag => panic!("the drop should have reported the move"),
        }
        assert!(!selector.is_dragging());
        settle(&engine);
        // The workspace is handed back to its slot once the copy has landed.
        let item = selector
            .view
            .layer_by_key(&format!("workspace_selector_desktop_{}", order[0]))
            .unwrap();
        assert_eq!(item.opacity(), 1.0);
        assert!(
            selector
                .view
                .layer_by_key(WORKSPACE_DRAG_GHOST_KEY)
                .is_none(),
            "the lifted copy should be gone once it has landed"
        );
    }

    #[test]
    fn the_dragged_workspace_rides_above_the_others() {
        let (engine, selector, _ws, _rx) = selector_with(3);
        let order = strip_order(&selector);
        let grab = preview_centre(&selector, order[0]);

        selector.begin_drag(order[0], grab);
        let pointer = drag_to(grab, 0.7);
        assert!(selector.drag_update(pointer));
        engine.update(0.0);

        let item = selector
            .view
            .layer_by_key(&format!("workspace_selector_desktop_{}", order[0]))
            .unwrap();
        assert_eq!(
            item.opacity(),
            0.0,
            "the slot stands empty while the copy has the workspace"
        );

        let ghost = selector
            .view
            .layer_by_key(WORKSPACE_DRAG_GHOST_KEY)
            .expect("the workspace has to be somewhere while its slot is empty");
        let bounds = ghost.render_bounds_transformed();
        assert!(
            (bounds.center_x() - pointer.x).abs() < 2.0,
            "the copy must ride the pointer: {} against {}",
            bounds.center_x(),
            pointer.x
        );
        assert!(
            (bounds.center_y() - grab.y).abs() < 2.0,
            "the copy must stay in line with the row: {} against {}",
            bounds.center_y(),
            grab.y
        );

        // Painting order is child order, so being last in the strip is what
        // puts it over the workspaces it passes.
        let snapshot = engine.scene().snapshot();
        let strip = find_node(&snapshot.nodes, "workspace_selector_view")
            .expect("the strip should be in the scene");
        assert_eq!(
            strip.children.last().map(|n| n.key.as_str()),
            Some(WORKSPACE_DRAG_GHOST_KEY),
            "the dragged workspace must paint over its neighbours"
        );
    }

    #[test]
    fn the_displaced_workspaces_slide_rather_than_jump() {
        let (engine, selector, _ws, _rx) = selector_with(3);
        let order = strip_order(&selector);
        let grab = preview_centre(&selector, order[0]);
        let before = preview_centre(&selector, order[1]);

        selector.begin_drag(order[0], grab);
        assert!(selector.drag_update(drag_to(grab, 1.0)));
        engine.update(0.0);

        // The neighbour has been re-laid-out one slot to the left, but is held
        // back where it was so it can slide there.
        let displaced = preview_centre(&selector, order[1]);
        assert!(
            (displaced.x - before.x).abs() < 2.0,
            "the displaced workspace jumped instead of sliding: {} against {}",
            displaced.x,
            before.x
        );

        settle(&engine);
        let landed = preview_centre(&selector, order[1]);
        assert!(
            (landed.x - (before.x - WORKSPACE_SLOT_PITCH)).abs() < 2.0,
            "the displaced workspace should settle one slot along, got {}",
            landed.x
        );
    }

    fn find_node<'a>(
        nodes: &'a [layers::engine::scene::SceneNodeSnapshot],
        key: &str,
    ) -> Option<&'a layers::engine::scene::SceneNodeSnapshot> {
        for node in nodes {
            if node.key == key {
                return Some(node);
            }
            if let Some(found) = find_node(&node.children, key) {
                return Some(found);
            }
        }
        None
    }
}
