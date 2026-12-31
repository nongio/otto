use std::cell::RefCell;

use layers::prelude::{taffy, Interpolate, Layer, Transition};
use smithay::{
    desktop::{
        find_popup_root_surface, get_popup_toplevel_coords, layer_map_for_output,
        PopupKeyboardGrab, PopupKind, PopupManager, PopupPointerGrab, PopupUngrabStrategy, Window,
        WindowSurface, WindowSurfaceType,
    },
    input::{pointer::Focus, Seat},
    output::Output,
    reexports::{
        wayland_protocols::xdg::{decoration as xdg_decoration, shell::server::xdg_toplevel},
        wayland_server::{
            protocol::{wl_output, wl_seat, wl_surface::WlSurface},
            Resource,
        },
    },
    utils::{Logical, Rectangle, Serial, Size},
    wayland::{
        compositor::{with_states, with_surface_tree_downward, TraversalAction},
        seat::WaylandFocus,
        shell::xdg::{
            Configure, PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler,
            XdgShellState, XdgToplevelSurfaceData,
        },
    },
};

use crate::{
    focus::KeyboardFocusTarget,
    shell::TouchResizeSurfaceGrab,
    state::{Backend, Otto},
    workspaces::ApplicationsInfo,
};

use super::{
    fullscreen_output_geometry, FullscreenSurface, PointerMoveSurfaceGrab,
    PointerResizeSurfaceGrab, PointerTilingResizeGrab, ResizeData, ResizeEdge, ResizeState,
    SurfaceData, TilingResizeStart, TouchMoveSurfaceGrab, WindowElement,
};

impl<BackendData: Backend> XdgShellHandler for Otto<BackendData> {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        // Do not send a configure here, the initial configure
        // of a xdg_surface has to be sent during the commit if
        // the surface is not already configured

        let window_layer = self.layers_engine.new_layer();
        let expose_mirror_layer = self.layers_engine.new_layer();

        // Set key to match View rendering pipeline format so sc-layer can find it immediately
        let surface_id = surface.wl_surface().id();
        window_layer.set_key(format!("surface_{:?}", surface_id));

        // The exposé preview mirrors the whole window subtree, shadow included,
        // and the shadow reaches outside the preview box. Dragging one toward
        // the workspace row shrinks it a few percent per frame, so the rect it
        // covered on the previous frame is always larger than the one it
        // reports now — and the band between the two keeps the old shadow on
        // screen. Report a 20% margin around the mirrored content so each
        // frame repaints what the frame before it covered.
        let mirrored_content = window_layer.as_content();
        expose_mirror_layer.set_draw_content(
            move |canvas: &layers::skia::Canvas, w: f32, h: f32| {
                let damage = (mirrored_content.0)(canvas, w, h);
                damage.with_outset((damage.width() * 0.2, damage.height() * 0.2))
            },
        );
        expose_mirror_layer.set_picture_cached(false);
        // Drawn into the frame rather than replayed from a recording: only
        // there can the window's shadow be the image it is cached as. In a
        // recording it is three wide blurs, done again for every frame.
        expose_mirror_layer.set_content_cached(false);
        expose_mirror_layer.set_key(format!("mirror_window_{}", window_layer.id.0));
        expose_mirror_layer.set_layout_style(taffy::Style {
            position: taffy::Position::Absolute,
            ..Default::default()
        });
        window_layer.add_follower_node(&expose_mirror_layer);

        let window_element = WindowElement::new(
            Window::new_wayland_window(surface.clone()),
            window_layer.clone(),
            expose_mirror_layer,
        );
        let pointer_location = self.pointer.current_location();

        let (bounds, location) = self.workspaces.new_window_placement_at(pointer_location);

        // set the initial toplevel bounds and the window-management actions this
        // compositor implements. The capability set starts out EMPTY, and
        // `maximize_request`, `minimize_request` and `fullscreen_request` all
        // refuse to act on a capability they were never given — so without this
        // every client-initiated request is dropped on the floor, while the
        // client goes on drawing itself as maximized (Chrome restoring a
        // maximized window is the visible case). No window menu is advertised:
        // Otto has no per-window menu for a client to invoke.
        #[allow(irrefutable_let_patterns)]
        if let WindowSurface::Wayland(surface) = window_element.underlying_surface() {
            surface.with_pending_state(|state| {
                state.bounds = Some(bounds.size);
                state.capabilities.replace([
                    xdg_toplevel::WmCapabilities::Maximize,
                    xdg_toplevel::WmCapabilities::Minimize,
                    xdg_toplevel::WmCapabilities::Fullscreen,
                ]);
            });
        }

        tracing::info!("SC::new_toplevel at({}, {})", location.x, location.y);

        // A window opened by a left press (a double click in Files) arrives
        // while the clicked window's raise still waits for the release. Settle
        // that raise now, so the new window maps above it instead of being
        // pushed back under it when the button comes up.
        self.apply_pending_raise();

        // Map window to the output under the pointer, falling back to primary.
        let target_output = self
            .workspaces
            .output_under(pointer_location)
            .next()
            .cloned()
            .or_else(|| self.workspaces.primary_output().cloned());

        // If the target output's current workspace is in fullscreen mode,
        // decide where to map the new window. Fullscreen is per-output.
        if let Some(output) = target_output.as_ref() {
            let name = output.name();
            let (current_index, current_fullscreen) = self
                .workspaces
                .output_workspaces
                .get(&name)
                .map(|ows| {
                    (
                        ows.current_workspace,
                        ows.workspace_views
                            .get(ows.current_workspace)
                            .map(|w| w.get_fullscreen_mode())
                            .unwrap_or(false),
                    )
                })
                .unwrap_or((0, false));

            if current_fullscreen {
                // Check if the new window belongs to the same app as the fullscreen window
                if let Some(fullscreen_window) =
                    self.workspaces.get_fullscreen_window_on_output(output)
                {
                    let new_app_id = window_element.display_app_id(&self.display_handle);
                    let fullscreen_app_id = fullscreen_window.display_app_id(&self.display_handle);

                    if !new_app_id.is_empty() && new_app_id == fullscreen_app_id {
                        // Same app: keep in the fullscreen workspace (e.g., dialogs)
                        tracing::info!(
                            "New window from same fullscreen app '{}': keeping in workspace {}",
                            new_app_id,
                            current_index
                        );
                    } else {
                        // Different app: redirect this output to its previous workspace
                        if current_index > 0 {
                            let prev_workspace = current_index - 1;
                            tracing::info!(
                                "New window from different app in fullscreen workspace: redirecting from workspace {} to workspace {}",
                                current_index,
                                prev_workspace
                            );
                            self.workspaces
                                .set_workspace_for_output(output, prev_workspace, None);
                        } else {
                            tracing::warn!(
                                "Fullscreen workspace 0 detected, cannot redirect to previous workspace"
                            );
                        }
                    }
                }
            }
        }
        tracing::info!(
            "[window_assign] pointer=({:.1},{:.1}) output_under={:?} -> assigning to={:?}",
            pointer_location.x,
            pointer_location.y,
            self.workspaces
                .output_under(pointer_location)
                .next()
                .map(|o| o.name()),
            target_output.as_ref().map(|o| o.name()),
        );
        if let Some(ref output) = target_output {
            self.workspaces
                .map_window_for_output(output, &window_element, location, true, None);
        } else {
            self.workspaces
                .map_window(&window_element, location, true, None);
        }

        // GTK negotiates KDE server decorations on the bare `wl_surface`, one
        // request before `get_toplevel` — so the mode arrived before this
        // window existed. Apply what was stashed for it.
        let wl_surface = surface.wl_surface().clone();
        if let Some(server_side) = self.pending_kde_decorations.remove(&wl_surface.id()) {
            self.set_surface_decorated(&wl_surface, server_side);
        }

        // The placement above assumed a default size because the client hasn't
        // configured yet. Revisit it once the real size arrives.
        self.pending_initial_placement
            .insert(window_element.id(), None);

        // Register with foreign toplevel protocols (both ext and wlr)
        let surface_id = surface.wl_surface().id();
        let app_id = window_element.xdg_app_id();
        let title = window_element.xdg_title();

        let ext_handle = self
            .foreign_toplevel_list_state
            .new_toplevel::<Self>(&app_id, &title);
        let wlr_handle = self.wlr_foreign_toplevel_state.new_toplevel::<Self>(
            &self.display_handle,
            &app_id,
            &title,
            surface_id.clone(),
            target_output.as_ref(),
        );

        let handles = crate::state::foreign_toplevel_shared::ForeignToplevelHandles::new(
            ext_handle,
            wlr_handle,
            target_output,
        );
        self.foreign_toplevels.insert(surface_id.clone(), handles);

        // Create the rendering layer for sc_layers to find
        self.get_or_create_layer_for_surface(surface.wl_surface());

        // A freshly mapped window is the most recent one for its app.
        self.workspaces.note_window_focused(&surface_id);

        let keyboard = self.seat.get_keyboard().unwrap();
        keyboard.set_focus(self, Some(window_element.into()), Serial::from(0));

        // Notify foreign toplevel watchers that the new window is activated
        self.send_foreign_toplevel_state(&surface_id, true);
    }

    /// A parent can arrive after the window is mapped — the portal's file
    /// picker is adopted through xdg-foreign once it is up — and a dialog
    /// is left out of the dock and the switcher, so they are rebuilt.
    ///
    /// Taskbars and the top bar learn of it through foreign-toplevel's
    /// `parent`, so a dialog is named after the application it belongs to.
    fn parent_changed(&mut self, toplevel: ToplevelSurface) {
        self.workspaces.update_workspace_model();
        let child = self
            .foreign_toplevels
            .get(&toplevel.wl_surface().id())
            .and_then(|handles| handles.wlr.as_ref());
        let parent = toplevel
            .parent()
            .and_then(|surface| self.foreign_toplevels.get(&surface.id()))
            .and_then(|handles| handles.wlr.as_ref());
        if let Some(child) = child {
            child.send_parent(parent);
        }
    }

    fn toplevel_destroyed(&mut self, toplevel: ToplevelSurface) {
        let id = toplevel.wl_surface().id();

        // Read this BEFORE unmapping: once the surface is gone Smithay drops the
        // keyboard focus, and we can no longer tell whether the window that just
        // closed was the focused one.
        let was_focused = self
            .seat
            .get_keyboard()
            .map(|keyboard| match keyboard.current_focus() {
                Some(KeyboardFocusTarget::Window(window)) => {
                    window.wl_surface().map(|s| s.id()) == Some(id.clone())
                }
                // Focus already cleared by the surface going away.
                None => true,
                // A layer surface or popup owns the keyboard — don't steal it.
                Some(_) => false,
            })
            .unwrap_or(false);

        // Cascade destroy all sc-layers attached to this window
        if let Some(layers) = self.surfaces_style.remove(&id) {
            for layer in layers {
                self.delete_layer(layer.layer.id());
                tracing::info!(
                    "Cascade destroyed sc-layer {:?} with parent window {:?}",
                    layer.wl_style.id(),
                    id
                );
            }
        }

        // The fullscreen workspace a closing window leaves empty, removed once
        // the window is unmapped from it (and the output has scrolled away).
        let mut emptied_fullscreen_workspace = None;
        if let Some(window) = self.workspaces.get_window_for_surface(&id).cloned() {
            if window.is_fullscreen() {
                // Fullscreen workspaces are per-output: clear the flags on the
                // owning output's view and switch only that output back.
                let fullscreen_workspace = window.get_fullscreen_workspace();
                if let Some(output) = self.workspaces.output_for_window(&window) {
                    let name = output.name();
                    let mut is_fullscreen_workspace = false;
                    if let Some(workspace) = self
                        .workspaces
                        .output_workspaces
                        .get(&name)
                        .and_then(|ows| ows.workspace_views.get(fullscreen_workspace).cloned())
                    {
                        is_fullscreen_workspace =
                            workspace.get_fullscreen_mode() || workspace.get_fullscreen_animating();
                        workspace.set_fullscreen_mode(false);
                        workspace.set_fullscreen_animating(false);
                        workspace.set_name(None);
                    }
                    let current = self
                        .workspaces
                        .output_workspaces
                        .get(&name)
                        .map(|ows| ows.current_workspace)
                        .unwrap_or(0);
                    let mut scroll = None;
                    if current == fullscreen_workspace {
                        let prev_workspace = fullscreen_workspace.saturating_sub(1);
                        scroll =
                            self.workspaces
                                .set_workspace_for_output(&output, prev_workspace, None);
                    }
                    if is_fullscreen_workspace && fullscreen_workspace > 0 {
                        emptied_fullscreen_workspace = Some((name, fullscreen_workspace, scroll));
                    }
                }
            }
        }
        // The client is dropping its buffers with the toplevel; hold them so
        // the window can fade out showing its last frame.
        let held = self.hold_surface_tree_textures(toplevel.wl_surface());
        let removed_surface_ids = self.workspaces.unmap_window_fading(&id, held);

        // Leaving fullscreen removes the workspace the window had to itself;
        // closing it there must too, or an empty workspace with no dock or
        // bar is left in its place.
        if let Some((output_name, index, scroll)) = emptied_fullscreen_workspace {
            match scroll {
                Some(tr) => {
                    self.workspaces
                        .defer_remove_workspace_on_output(&output_name, index, &tr)
                }
                None => self
                    .workspaces
                    .remove_workspace_from_output(&output_name, index),
            }
        }

        // Notify foreign toplevel list that this toplevel is closed
        if let Some(handle) = self.foreign_toplevels.remove(&id) {
            handle.send_closed();
        }

        // Clean up surface_layers and sc_layers for the main window and removed popup surfaces
        self.surface_layers.remove(&id);
        self.surfaces_style.remove(&id);
        self.view_warm_cache.remove(&id);

        for surface_id in removed_surface_ids {
            self.surface_layers.remove(&surface_id);
            self.surfaces_style.remove(&surface_id);
        }

        if was_focused {
            self.after_client_teardown(toplevel.wl_surface(), |state| {
                state.focus_next_window_after_close()
            });
        }
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {
        // Do not send a configure here, the initial configure
        // of a xdg_surface has to be sent during the commit if
        // the surface is not already configured

        self.unconstrain_popup(&surface);

        let popup_kind = PopupKind::from(surface.clone());
        let popup_surface = popup_kind.wl_surface();
        let popup_id = popup_surface.id();

        // Cache the root surface mapping for fast lookup during commit/destroy.
        // For layer shell popups the parent is still NULL here — it gets set later
        // when zwlr_layer_surface_v1.get_popup fires (handled in WlrLayerShellHandler::new_popup).
        let has_parent = if let Ok(root) = find_popup_root_surface(&popup_kind) {
            tracing::debug!(
                "new_popup: {:?} root={:?} (xdg parent)",
                popup_id,
                root.id()
            );
            self.popup_root_cache.insert(popup_id.clone(), root.id());
            true
        } else {
            tracing::debug!(
                "new_popup: {:?} has no parent yet (layer shell popup — deferred to WlrLayerShellHandler)",
                popup_id
            );
            false
        };

        // Only track popups that already have a parent. Layer shell popups with
        // NULL parent would go into PopupManager::unmapped_popups, and then
        // PopupManager::commit would re-insert them — creating a duplicate entry
        // that breaks popup iteration order (parent checked before child).
        // WlrLayerShellHandler::new_popup handles tracking for those.
        if has_parent {
            if let Err(err) = self.popups.track_popup(popup_kind) {
                tracing::debug!("new_popup: tracking failed for {:?}: {}", popup_id, err);
            }
        }
    }

    fn popup_destroyed(&mut self, popup_surface: PopupSurface) {
        // Use cached root lookup - O(1) instead of traversing popup tree
        let popup_id = popup_surface.wl_surface().id();
        tracing::debug!(target: "otto::popups", "popup_destroyed {:?} → dismiss_all_popups", popup_id);

        // Remove from popup overlay layer and get subsurface IDs for cleanup
        let popup_surface_ids = self.workspaces.popup_overlay.remove_popup(&popup_id);

        // Clean up layers for this popup surface and all its subsurfaces
        self.destroy_layer_for_surface(&popup_id);
        for surface_id in &popup_surface_ids {
            self.destroy_layer_for_surface(surface_id);
        }
        // Also clean up any sc-layers attached to these surfaces
        self.surfaces_style.remove(&popup_id);

        if let Some(root_id) = self.popup_root_cache.remove(&popup_id) {
            if let Some(window) = self.workspaces.get_window_for_surface(&root_id).cloned() {
                window.on_commit();
                self.update_window_view(&window);
            }
        }

        // Release any pointer/keyboard grab that was held by this popup and
        // restore pointer focus to the surface now under the cursor.  Without
        // this the parent window becomes unresponsive to mouse input after the
        // popup is dismissed (e.g. GTK4/Ghostty context menus, fcitx5 popups).
        self.after_client_teardown(popup_surface.wl_surface(), |state| {
            state.dismiss_all_popups()
        });
    }
    fn reposition_request(
        &mut self,
        surface: PopupSurface,
        positioner: PositionerState,
        token: u32,
    ) {
        surface.with_pending_state(|state| {
            let geometry = positioner.get_geometry();
            state.geometry = geometry;
            state.positioner = positioner;
        });
        self.unconstrain_popup(&surface);
        surface.send_repositioned(token);
    }

    fn move_request(&mut self, surface: ToplevelSurface, seat: wl_seat::WlSeat, serial: Serial) {
        let seat: Seat<Otto<BackendData>> = Seat::from_resource(&seat).unwrap();
        self.apply_pending_raise();
        self.move_request_xdg(&surface, &seat, serial)
    }

    fn resize_request(
        &mut self,
        top_level: ToplevelSurface,
        seat: wl_seat::WlSeat,
        serial: Serial,
        edges: xdg_toplevel::ResizeEdge,
    ) {
        let seat: Seat<Otto<BackendData>> = Seat::from_resource(&seat).unwrap();
        self.apply_pending_raise();
        let sid = top_level.wl_surface().id();
        if let Some(touch) = seat.get_touch() {
            if touch.has_grab(serial) {
                let start_data = touch.grab_start_data().unwrap();
                tracing::info!(?start_data);

                // If the client disconnects after requesting a move
                // we can just ignore the request
                let Some(window) = self.workspaces.get_window_for_surface(&sid) else {
                    tracing::info!("no window");
                    return;
                };

                // If the focus was for a different surface, ignore the request.
                if start_data.focus.is_none()
                    || !start_data
                        .focus
                        .as_ref()
                        .unwrap()
                        .0
                        .same_client_as(&top_level.wl_surface().id())
                {
                    tracing::warn!("SC::resize on different surface");
                    return;
                }
                // A minimised window is unmapped from every space: it has no
                // location to resize from, and nothing on screen to drag.
                if window.is_minimised() {
                    return;
                }
                let geometry = window.geometry();
                let Some(loc) = self.workspaces.element_location(window) else {
                    return;
                };
                let (initial_window_location, initial_window_size) = (loc, geometry.size);

                with_states(top_level.wl_surface(), move |states| {
                    states
                        .data_map
                        .get::<RefCell<SurfaceData>>()
                        .unwrap()
                        .borrow_mut()
                        .resize_state = ResizeState::Resizing(ResizeData {
                        edges: edges.into(),
                        initial_window_location,
                        initial_window_size,
                    });
                });

                let window = window.clone();
                self.clear_tiled_marker(&window);

                let grab = TouchResizeSurfaceGrab {
                    start_data,
                    window: window.clone(),
                    edges: edges.into(),
                    initial_window_location,
                    initial_window_size,
                    last_window_size: initial_window_size,
                };

                touch.set_grab(self, grab, serial);
                return;
            }
        }

        let pointer = seat.get_pointer().unwrap();

        // Check that this surface has a click grab.
        if !pointer.has_grab(serial) {
            return;
        }

        let Some(start_data) = pointer.grab_start_data() else {
            return;
        };

        // The client may have destroyed the toplevel's window already.
        let Some(window) = self.workspaces.get_window_for_surface(&sid) else {
            return;
        };

        // If the focus was for a different surface, ignore the request.
        if start_data.focus.is_none()
            || !start_data
                .focus
                .as_ref()
                .unwrap()
                .0
                .same_client_as(&top_level.wl_surface().id())
        {
            return;
        }

        // A minimised window is unmapped from every space: the serial can be
        // from a click in another of the client's windows, but there is
        // nothing on screen to resize (#322).
        if window.is_minimised() {
            return;
        }

        let geometry = window.geometry();
        let Some(loc) = self.workspaces.element_location(window) else {
            return;
        };
        let (initial_window_location, initial_window_size) = (loc, geometry.size);

        let window = window.clone();

        // A tile has no free size: the edge is a split, and the drag moves it
        // (`docs/developer/tiling-plan.md`: resize refused on a tiled window).
        // Ahead of the resize state below, which belongs to a grab that is
        // about to size the window's own rectangle — a tile never has one.
        match self.tiling_resize_begin(&window, edges.into()) {
            TilingResizeStart::Started => {
                self.is_resizing = true;
                let grab = PointerTilingResizeGrab {
                    start_data,
                    window: window.clone(),
                };
                pointer.set_grab(self, grab, serial, Focus::Clear);
                return;
            }
            // The outside of the tree: nothing beyond this edge to give way.
            TilingResizeStart::NoSplit => return,
            TilingResizeStart::NotTiled => {}
        }

        with_states(top_level.wl_surface(), move |states| {
            states
                .data_map
                .get::<RefCell<SurfaceData>>()
                .unwrap()
                .borrow_mut()
                .resize_state = ResizeState::Resizing(ResizeData {
                edges: edges.into(),
                initial_window_location,
                initial_window_size,
            });
        });

        self.clear_tiled_marker(&window);

        let grab = PointerResizeSurfaceGrab {
            start_data,
            window: window.clone(),
            edges: edges.into(),
            initial_window_location,
            initial_window_size,
            last_window_size: initial_window_size,
        };

        pointer.set_grab(self, grab, serial, Focus::Clear);
    }

    fn ack_configure(&mut self, surface: WlSurface, configure: Configure) {
        if let Configure::Toplevel(configure) = configure {
            if let Some(serial) = with_states(&surface, |states| {
                if let Some(data) = states.data_map.get::<RefCell<SurfaceData>>() {
                    if let ResizeState::WaitingForFinalAck(_, serial) = data.borrow().resize_state {
                        return Some(serial);
                    }
                }

                None
            }) {
                // When the resize grab is released the surface
                // resize state will be set to WaitingForFinalAck
                // and the client will receive a configure request
                // without the resize state to inform the client
                // resizing has finished. Here we will wait for
                // the client to acknowledge the end of the
                // resizing. To check if the surface was resizing
                // before sending the configure we need to use
                // the current state as the received acknowledge
                // will no longer have the resize state set
                let id = surface.id();
                let is_resizing = self
                    .workspaces
                    .get_window_for_surface(&id)
                    .and_then(|w| w.toplevel())
                    .map(|toplevel| {
                        toplevel.with_committed_state(|current| {
                            current
                                .is_some_and(|s| s.states.contains(xdg_toplevel::State::Resizing))
                        })
                    })
                    .unwrap_or(false);

                if configure.serial >= serial && is_resizing {
                    with_states(&surface, |states| {
                        let mut data = states
                            .data_map
                            .get::<RefCell<SurfaceData>>()
                            .unwrap()
                            .borrow_mut();
                        if let ResizeState::WaitingForFinalAck(resize_data, _) = data.resize_state {
                            data.resize_state = ResizeState::WaitingForCommit(resize_data);
                        } else {
                            unreachable!()
                        }
                    });
                }
            }

            let _surface_clone = surface.clone();
            use std::borrow::Cow;

            let window = self
                .workspaces
                .spaces_elements()
                .find(|element| element.wl_surface() == Some(Cow::Borrowed(&surface)));
            if let Some(_window) = window {
                use xdg_decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode;
                let _is_ssd = configure
                    .state
                    .decoration_mode
                    .map(|mode| mode == Mode::ServerSide)
                    .unwrap_or(false);
                // window.set_ssd(false);
                if !self.is_resizing {
                    self.workspaces.update_workspace_model();
                }
            }
        }
    }

    // Request to set the window as fullscreen
    // a preferred output may be specified
    fn fullscreen_request(
        &mut self,
        surface: ToplevelSurface,
        mut wl_output: Option<wl_output::WlOutput>,
    ) {
        if surface.with_pending_state(|state| {
            state
                .capabilities
                .contains(xdg_toplevel::WmCapabilities::Fullscreen)
        }) {
            let wl_surface = surface.wl_surface();

            let wid = wl_surface.id();
            let Some(window) = self.workspaces.get_window_for_surface(&wid).cloned() else {
                return;
            };

            // A minimised window stays in its dock drawer: going fullscreen
            // would park its mini layer above everything, slide it to the
            // corner and open an empty fullscreen workspace for it.
            // `wlrctl toplevel fullscreen` asks every matching window,
            // minimised or not. Declined, the client is told its state is
            // unchanged.
            if window.is_minimised() {
                surface.send_configure();
                return;
            }

            // Fullscreen on the output the window actually lives on — never
            // yank it to another screen. Fall back to the client-requested
            // output, then to a real output (never a virtual RDP/mirror one —
            // see `default_client_output`).
            let Some(output) = self
                .workspaces
                .output_for_window(&window)
                .or_else(|| wl_output.as_ref().and_then(Output::from_resource))
                .or_else(|| self.workspaces.default_client_output().cloned())
            else {
                return;
            };
            let client = self.display_handle.get_client(wl_surface.id()).unwrap();
            for output in output.client_outputs(&client) {
                wl_output = Some(output);
            }

            // The surface covers its output.
            let geometry = self.workspaces.output_geometry(&output).unwrap_or_else(|| {
                fullscreen_output_geometry(wl_output.as_ref(), &self.workspaces)
            });

            // Ignore the request if the window is already fullscreen or animating towards fullscreen
            if window.is_fullscreen() {
                return;
            }

            // Also ignore if any of this output's workspaces is animating towards
            // fullscreen. This prevents multiple workspaces from being created
            // when F11 is held down.
            if let Some(ows) = self.workspaces.output_workspaces.get(&output.name()) {
                if ows
                    .workspace_views
                    .iter()
                    .any(|ws| ws.get_fullscreen_animating())
                {
                    return;
                }
            }

            let id = window.id();

            // Remember what to restore to. A client that asked to be fullscreen
            // before it ever committed a buffer has no geometry yet, and an
            // empty rect would restore to nothing at all — give it the size a
            // fresh window gets instead, exactly as the maximize path does.
            if let Some(mut view) = self.workspaces.get_window_view(&id) {
                let current_element_geometry = self
                    .workspaces
                    .element_geometry(&window)
                    .unwrap_or_else(|| Rectangle::new((0, 0).into(), window.geometry().size));
                view.unmaximised_rect =
                    restored_rect_or_default(current_element_geometry, self.usable_zone(&output));
                self.workspaces.set_window_view(&id, view);
            }
            output
                .user_data()
                .insert_if_missing(FullscreenSurface::default);
            output
                .user_data()
                .get::<FullscreenSurface>()
                .unwrap()
                .set(window.clone());

            // Reset buffers to force a full redraw when entering fullscreen
            // This prevents damage tracking artifacts from the scene-based rendering
            self.backend_data.reset_buffers(&output);

            let app_id = window.display_app_id(&self.display_handle);
            let Some((next_workspace_index, next_workspace)) =
                self.workspaces.add_fullscreen_workspace_on_output(
                    &output.name(),
                    Some(app_id.clone()).filter(|id| !id.is_empty()),
                )
            else {
                return;
            };
            next_workspace.set_fullscreen_mode(true);
            next_workspace.set_fullscreen_animating(true);

            // Exit expose mode when entering fullscreen
            self.workspaces.expose_set_visible(false);

            // Fetch app info asynchronously to get the proper display name
            if !app_id.is_empty() {
                let workspace_clone = next_workspace.clone();
                tokio::spawn(async move {
                    if let Some(app_info) = ApplicationsInfo::get_app_info_by_id(&app_id).await {
                        if let Some(name) = app_info.desktop_name() {
                            workspace_clone.set_name(Some(name));
                        } else {
                            // Fallback to app_id if no desktop name
                            workspace_clone.set_name(Some(app_id));
                        }
                    } else {
                        // Fallback to app_id if app info not found
                        workspace_clone.set_name(Some(app_id));
                    }
                });
            }

            window.set_fullscreen(true, next_workspace_index);

            // The workspace to come back to on unfullscreen — this OUTPUT's
            // current one, not the global/focused index.
            let current_workspace_index = self
                .workspaces
                .output_workspaces
                .get(&output.name())
                .map(|ows| ows.current_workspace)
                .unwrap_or(0);

            let id = window.id();
            if let Some(view) = self.workspaces.get_window_view(&id) {
                // Drop the chrome up front, so the bar and the shadow are
                // gone for the whole grow-to-fullscreen animation rather
                // than riding it up to the top of the screen. The window's
                // negotiated decoration mode is untouched — `is_decorated`
                // simply answers `false` while it is fullscreen.
                view.set_decorated(false);
                view.set_shadow_hidden(true);

                let transition = Transition::ease_in_out_quad(1.4);

                // Fade out layer_shell_overlay when entering fullscreen — the
                // layer-shell chrome lives on the primary output only. A modal
                // overlay dialog keeps it up: it is the only thing drawing the
                // prompt the user has to answer.
                let is_primary = self
                    .workspaces
                    .primary_output()
                    .is_some_and(|p| p.name() == output.name());
                if is_primary && !self.modal_overlay_shown {
                    self.workspaces.set_fullscreen_overlay_visibility(true);
                }

                self.workspaces.move_window_to_workspace_on_output(
                    &output,
                    &window,
                    next_workspace_index,
                    output.current_location(),
                );
                window.set_workspace(current_workspace_index);
                self.workspaces.set_workspace_for_output(
                    &output,
                    next_workspace_index,
                    Some(transition.clone()),
                );

                let surface_clone = surface.clone();
                let wl_output_ref = wl_output.clone();
                let next_workspace_layer = next_workspace.windows_layer.clone();
                let next_workspace_clone = next_workspace.clone();

                // Animate size during fullscreen transition
                let current_element_geometry = self.workspaces.element_geometry(&window).unwrap();
                let animation = self
                    .layers_engine
                    .add_animation_from_transition(&transition, false);

                let current_width = current_element_geometry.size.w as f32;
                let current_height = current_element_geometry.size.h as f32;
                let target_width = geometry.size.w as f32;
                let target_height = geometry.size.h as f32;

                let s = surface.clone();
                let growing = window.clone();
                self.layers_engine.on_animation_update(
                    animation,
                    move |p: f32| {
                        // Left fullscreen before getting there: the way out
                        // sizes the window now.
                        if !growing.is_fullscreen() {
                            return;
                        }
                        let width = current_width.interpolate(&target_width, p) as i32;
                        let height = current_height.interpolate(&target_height, p) as i32;
                        let size = Rectangle::new((0, 0).into(), (width, height).into());
                        s.with_pending_state(|state| {
                            state.size = Some(size.size);
                        });
                        s.send_configure();
                    },
                    false,
                );
                self.layers_engine.start_animation(animation, 0.0);

                // Park the window in ITS OUTPUT's overlay plane for the
                // transition — the dnd layer lives on the primary output, so
                // parking there would teleport a secondary-output window
                // across screens for the duration of the animation.
                let park_layer = self
                    .workspaces
                    .output_workspaces
                    .get(&output.name())
                    .map(|ows| ows.overlay_plane.clone());
                if let Some(park_layer) = park_layer {
                    if let Err(e) = park_layer.add_sublayer(&view.window_layer) {
                        tracing::warn!("fullscreen: failed to park window in overlay plane: {e}");
                    }
                }

                view.window_layer
                    .set_position(layers::types::Point { x: 0.0, y: 0.0 }, Some(transition));
                // The un-park MUST NOT hang off the set_position transaction's
                // on_finish: any later set_position on this layer (a client
                // commit repositioning the view mid-animation) REPLACES that
                // transaction and its handlers are silently dropped — the
                // window then stays parked in the overlay plane forever,
                // drawn above everything including expose. The size animation
                // is keyed separately and always completes, so the reparent
                // rides on it instead.
                let fs_window_layer = view.window_layer.clone();
                let fs_window = window.clone();
                self.layers_engine.on_animation_finish(
                    animation,
                    move |_: f32| {
                        next_workspace_clone.set_fullscreen_animating(false);
                        // Left fullscreen before the transition ended (a
                        // minimise does): the way out has the window, and its
                        // workspace, now.
                        if !fs_window.is_fullscreen() {
                            return;
                        }
                        surface_clone.with_pending_state(|state| {
                            state.states.set(xdg_toplevel::State::Fullscreen);
                            state.size = Some(geometry.size);
                            state.fullscreen_output = wl_output_ref.clone();
                        });
                        // Minimised during the transition: the window lives
                        // in its dock drawer now. Moving it to the workspace
                        // would leave a mini window in the workspace's corner
                        // and an empty slot in the dock.
                        if fs_window.is_minimised() {
                            tracing::debug!(
                                "fullscreen: minimised mid-transition, left in the dock"
                            );
                        } else if let Err(e) = next_workspace_layer.add_sublayer(&fs_window_layer) {
                            tracing::warn!(
                                "fullscreen: failed to reparent window to workspace: {e}"
                            );
                        }
                        // The protocol demands us to always reply with a configure,
                        // regardless of we fulfilled the request or not
                        surface_clone.send_configure();
                    },
                    true,
                );
            }
        }
        // The window's geometry just changed under any popup it has open;
        // re-run the unconstrain pass so an open menu stays on screen.
        if let Some(window) = self
            .workspaces
            .get_window_for_surface(&surface.wl_surface().id())
            .cloned()
        {
            self.reposition_popups_for_window(&window);
        }
    }

    fn unfullscreen_request(&mut self, surface: ToplevelSurface) {
        let id = surface.wl_surface().id();
        // The client is told it is fullscreen only when the transition into
        // it ends; a window still on its way there is fullscreen all the same.
        let entering = self
            .workspaces
            .get_window_for_surface(&id)
            .is_some_and(|window| window.is_fullscreen());
        if !entering
            && !surface
                .with_pending_state(|state| state.states.contains(xdg_toplevel::State::Fullscreen))
        {
            return;
        }

        if let Some(mut view) = self.workspaces.get_window_view(&id) {
            let wl_output = surface.with_pending_state(|state| {
                state.states.unset(xdg_toplevel::State::Fullscreen);
                state.fullscreen_output.take()
            });
            if let Some(we) = self.workspaces.get_window_for_surface(&id).cloned() {
                // The output the window is fullscreen on: its actual owner
                // first, falling back to the protocol's fullscreen_output.
                let Some(output) = self
                    .workspaces
                    .output_for_window(&we)
                    .or_else(|| wl_output.as_ref().and_then(Output::from_resource))
                else {
                    return;
                };
                if let Some(fullscreen) = output.user_data().get::<FullscreenSurface>() {
                    fullscreen.clear();
                    self.backend_data.reset_buffers(&output);
                }

                // The workspace the window has to itself — read before the
                // flag is cleared, which resets it.
                let fullscreen_workspace_index = we.get_fullscreen_workspace();
                we.set_fullscreen(false, 0);
                // Nothing to restore to means restoring to nothing: the window
                // would be configured 0x0 and disappear as it left fullscreen.
                // The enter path fills this in, so an empty rect here is a
                // window that was fullscreen before Otto ever saw a size for it
                // — a client mapped straight into fullscreen, or one restored
                // that way across a session.
                if view.unmaximised_rect.size.is_empty() {
                    view.unmaximised_rect = default_restored_rect(self.usable_zone(&output));
                    self.workspaces.set_window_view(&id, view.clone());
                }
                // Fullscreen is off now, so `is_decorated` speaks for the
                // client's negotiated mode again: bring the chrome back for
                // the shrink animation.
                view.set_decorated(we.is_decorated());
                view.set_shadow_hidden(false);
                let scale = output.current_scale().fractional_scale();

                // Scene layer positions are output-local physical pixels.
                let position = (view.unmaximised_rect.loc - output.current_location())
                    .to_f64()
                    .to_physical(scale);

                let output_name = output.name();
                let restore_index = we.get_workspace();
                let next_workspace = self
                    .workspaces
                    .output_workspaces
                    .get(&output_name)
                    .and_then(|ows| ows.workspace_views.get(restore_index).cloned());
                if let Some(next_workspace) = next_workspace {
                    let transition = Transition::ease_in_out_quad(1.4);

                    // The window's own fullscreen workspace, which is not
                    // necessarily the one on screen: another window may be
                    // going fullscreen, or the user may have switched away.
                    // Taking the current one cleared — and removed — whatever
                    // workspace was showing instead.
                    let on_screen = self
                        .workspaces
                        .output_workspaces
                        .get(&output_name)
                        .map(|ows| ows.current_workspace == fullscreen_workspace_index)
                        .unwrap_or(false);
                    let Some(workspace) = self
                        .workspaces
                        .output_workspaces
                        .get(&output_name)
                        .and_then(|ows| {
                            ows.workspace_views.get(fullscreen_workspace_index).cloned()
                        })
                    else {
                        return;
                    };
                    workspace.set_fullscreen_mode(false);
                    workspace.set_fullscreen_animating(false);

                    self.workspaces.move_window_to_workspace_on_output(
                        &output,
                        &we,
                        restore_index,
                        view.unmaximised_rect.loc,
                    );
                    // Scroll back only from the window's own workspace; the
                    // user looking at another one stays there.
                    let scroll_transaction = if on_screen {
                        self.workspaces.set_workspace_for_output(
                            &output,
                            restore_index,
                            Some(transition.clone()),
                        )
                    } else {
                        None
                    };

                    // Defer fullscreen workspace removal until the scroll animation completes,
                    // so the workspace remains visible while scrolling away from it.
                    if fullscreen_workspace_index == restore_index
                        || fullscreen_workspace_index == 0
                    {
                        // Not a workspace of its own: nothing to remove.
                    } else if let Some(tr) = &scroll_transaction {
                        self.workspaces.defer_remove_workspace_on_output(
                            &output_name,
                            fullscreen_workspace_index,
                            tr,
                        );
                    } else {
                        self.workspaces
                            .remove_workspace_from_output(&output_name, fullscreen_workspace_index);
                    }

                    // Exit expose mode
                    self.workspaces.expose_set_visible(false);

                    // Fade in layer_shell_overlay and show the dock when exiting
                    // fullscreen — both live on the primary output only.
                    let is_primary = self
                        .workspaces
                        .primary_output()
                        .is_some_and(|p| p.name() == output_name);
                    if is_primary {
                        self.workspaces.set_fullscreen_overlay_visibility(false);
                        self.workspaces.dock.show(Some(transition.clone()));
                    }

                    // Animate size during unfullscreen transition
                    let current_element_geometry = self.workspaces.element_geometry(&we).unwrap();
                    let animation = self
                        .layers_engine
                        .add_animation_from_transition(&transition, false);

                    // Frame sizes in, client size out: `unmaximised_rect` is
                    // the element geometry, titlebar included. Configuring
                    // the client with it made a decorated window grow by the
                    // titlebar on every fullscreen exit — a maximized one
                    // ended up under the dock.
                    let current_size = current_element_geometry.size;
                    let target_size = view.unmaximised_rect.size;
                    let s = surface.clone();
                    let w = we.clone();
                    self.layers_engine.on_animation_update(
                        animation,
                        move |p: f32| {
                            let size = animated_client_size(&w, current_size, target_size, p);
                            s.with_pending_state(|state| {
                                state.size = Some(size);
                            });
                            s.send_configure();
                        },
                        false,
                    );
                    self.layers_engine.start_animation(animation, 0.0);

                    let surface_clone = surface.clone();
                    let restored_size = we.client_size(view.unmaximised_rect.size);
                    let workspace_layer = next_workspace.windows_layer.clone();

                    // Park the window in its own output's overlay plane for
                    // the transition (the dnd layer is primary-only).
                    let park_layer = self
                        .workspaces
                        .output_workspaces
                        .get(&output_name)
                        .map(|ows| ows.overlay_plane.clone());
                    if let Some(park_layer) = park_layer {
                        if let Err(e) = park_layer.add_sublayer(&view.window_layer) {
                            tracing::warn!(
                                "unfullscreen: failed to park window in overlay plane: {e}"
                            );
                        }
                    }

                    view.window_layer.set_position(
                        crate::workspaces::utils::snap_position_px(position.x, position.y),
                        Some(transition),
                    );
                    // Same as the fullscreen-enter path: the reparent back into
                    // the workspace layer must ride the size ANIMATION, not the
                    // set_position transaction — a client commit repositioning
                    // this layer mid-animation cancels the transaction and its
                    // handlers, stranding the window in the overlay plane on
                    // top of everything (including expose).
                    let unfs_window_layer = view.window_layer.clone();
                    let unfs_window = we.clone();
                    self.layers_engine.on_animation_finish(
                        animation,
                        move |_: f32| {
                            surface_clone.with_pending_state(|state| {
                                state.size = Some(restored_size);
                            });
                            // Minimised during the transition (minimising a
                            // fullscreen window leaves fullscreen first): the
                            // window is in its dock drawer and stays there.
                            if unfs_window.is_minimised() {
                                tracing::debug!(
                                    "unfullscreen: minimised mid-transition, left in the dock"
                                );
                            } else if let Err(e) = workspace_layer.add_sublayer(&unfs_window_layer)
                            {
                                tracing::warn!(
                                    "unfullscreen: failed to reparent window to workspace: {e}"
                                );
                            }
                            surface_clone.send_configure();
                        },
                        true,
                    );
                }
            }
        }
        // The window's geometry just changed under any popup it has open;
        // re-run the unconstrain pass so an open menu stays on screen.
        if let Some(window) = self
            .workspaces
            .get_window_for_surface(&surface.wl_surface().id())
            .cloned()
        {
            self.reposition_popups_for_window(&window);
        }
    }

    fn maximize_request(&mut self, surface: ToplevelSurface) {
        // NOTE: This should use layer-shell when it is implemented to
        // get the correct maximum size
        if surface.with_pending_state(|state| {
            state
                .capabilities
                .contains(xdg_toplevel::WmCapabilities::Maximize)
        }) {
            let id = surface.wl_surface().id();
            let Some(window) = self.workspaces.get_window_for_surface(&id).cloned() else {
                return;
            };

            // A client can ask to be maximized before it has ever committed a
            // buffer — a browser restoring a maximized window does exactly that
            // — so there may be no geometry yet. Fall back to the window's own
            // (possibly empty) geometry rather than unwrapping: what matters is
            // the rect to restore to on unmaximize, and the animation below
            // clamps a zero size to a sane minimum.
            let current_element_geometry = self
                .workspaces
                .element_geometry(&window)
                .unwrap_or_else(|| Rectangle::new((0, 0).into(), window.geometry().size));

            // The window's geometry is ours from here on. Mark it before the
            // animation runs — the `Maximized` state below is only committed on
            // the animation's LAST frame, so anything checking "is this window
            // maximized?" in between (initial placement, above all) would other-
            // wise treat it as an ordinary window and move it back out of the
            // corner. And drop it from the initial-placement queue outright: a
            // client that asks to be maximized before its first commit (a
            // browser restoring a maximized window) must not then be re-placed
            // by a heuristic meant for windows that never said where they want
            // to be.
            // Asking twice must not cost the window its restore target: a
            // second `maximize_request` would store the MAXIMIZED geometry as
            // `unmaximised_rect`, and unmaximizing would then restore the
            // window to the size it already has — looking like nothing
            // happened at all.
            if window.is_maximized() {
                return;
            }
            // A window pinned to one size (min == max) has no maximized form:
            // it would be configured to the screen and go on drawing its fixed
            // layout in the corner of an empty surface. otto-files' Get Info
            // panel is the visible case.
            if !window.is_resizable() {
                return;
            }
            window.set_is_maximized(true);
            self.pending_initial_placement.remove(&id);

            // Maximize onto the output the window actually lives on — the
            // space it is mapped in is authoritative, including for windows
            // on a virtual (RDP) output. Only an unmapped window falls back
            // to a physical screen.
            let outputs_for_window = self.workspaces.outputs_for_element(&window);
            let output = self
                .workspaces
                .output_for_window(&window)
                .or_else(|| outputs_for_window.first().cloned())
                .or_else(|| {
                    self.workspaces
                        .outputs()
                        .find(|o| !crate::virtual_output::is_virtual_output(o))
                        .cloned()
                })
                // Assumes that at least one output exists
                .expect("No outputs found");

            // Recalculate exclusive zones for this output before using them
            // This ensures we have fresh data even if layer surfaces changed
            self.recalculate_exclusive_zones(&output);

            // Usable area = output minus exclusive zones minus (non-autohide) dock
            let new_geometry = self.usable_zone(&output);

            // Remember what to restore to. A client that asked to be
            // maximized before it ever committed a buffer has no geometry
            // yet, and an empty rect would restore to nothing at all — give
            // it the size a fresh window gets instead.
            //
            // A tiled window keeps the rect it had BEFORE it was tiled: the
            // geometry it has right now is the tile, and overwriting with it
            // would lose the floating rect for good — untiling later would
            // then "restore" the window to the half-screen it already has.
            if let Some(mut view) = self.workspaces.get_window_view(&id) {
                if view.tiled_zone.is_none() {
                    view.unmaximised_rect = if current_element_geometry.size.is_empty() {
                        default_restored_rect(new_geometry)
                    } else {
                        current_element_geometry
                    };
                    self.workspaces.set_window_view(&id, view);
                }
            }

            let transition = Transition::ease_out(0.3);
            let animation = self
                .layers_engine
                .add_animation_from_transition(&transition, false);

            // Use minimum size for windows that open already maximized (size 0,0)
            let current_size = Size::<i32, Logical>::from((
                current_element_geometry.size.w.max(600),
                current_element_geometry.size.h.max(400),
            ));
            let new_size = new_geometry.size;

            // The client is told it is maximized NOW, not on the animation's
            // last frame: a client that draws its own decoration decides from
            // this state whether its zoom control maximizes or restores, and
            // one that never hears it asks to be maximized over and over.
            // Only the size is animated.
            surface.with_pending_state(|state| {
                state.states.set(xdg_toplevel::State::Maximized);
            });

            let s = surface.clone();
            let w = window.clone();
            self.layers_engine.on_animation_update(
                animation,
                move |p: f32| {
                    let size = animated_client_size(&w, current_size, new_size, p);
                    s.with_pending_state(|state| {
                        state.size = Some(size);
                    });
                    s.send_configure();
                },
                false,
            );
            self.layers_engine.start_animation(animation, 0.0);

            self.workspaces.map_window_on_output(
                &output,
                &window,
                new_geometry.loc,
                true,
                Some(transition),
            );

            self.reposition_popups_for_window(&window);
        }
    }

    fn unmaximize_request(&mut self, surface: ToplevelSurface) {
        let id = surface.wl_surface().id();
        let Some(window) = self.workspaces.get_window_for_surface(&id).cloned() else {
            return;
        };
        // The window's own flag decides, not the toplevel's pending
        // `Maximized` state: the two are set together, but the flag is the
        // one the rest of the compositor reads, and a request that disagrees
        // with it would restore a window that is not maximized.
        if !window.is_maximized() {
            return;
        }
        window.set_is_maximized(false);

        // Unmaximizing is the inverse of maximizing: a window that was tiled
        // when it got maximized lands back on its tile, not two steps back on
        // the floating rect. Untiling from there is a separate gesture.
        let tiled_zone = self
            .workspaces
            .get_window_view(&id)
            .and_then(|view| view.tiled_zone);
        if let Some(zone) = tiled_zone {
            self.apply_tile(&window, zone);
            return;
        }

        self.restore_to_floating(&window);
    }

    fn minimize_request(&mut self, surface: ToplevelSurface) {
        if surface.with_pending_state(|state| {
            state
                .capabilities
                .contains(xdg_toplevel::WmCapabilities::Minimize)
        }) {
            let id = surface.wl_surface().id();
            if let Some(window) = self.workspaces.get_window_for_surface(&id).cloned() {
                self.minimize_window_element(&window);
            }
        }

        // The protocol demands us to always reply with a configure,
        // regardless of whether we fulfilled the request or not
        surface.send_configure();
    }

    fn grab(&mut self, surface: PopupSurface, seat: wl_seat::WlSeat, serial: Serial) {
        let seat: Seat<Otto<BackendData>> = Seat::from_resource(&seat).unwrap();

        // A popup grab takes the keyboard from whatever has it, and smithay's
        // grab ignores later focus changes: only a client the user just
        // pressed on may take one, never with the session locked (see
        // `src/input/popup_grab.rs`).
        let client = surface.wl_surface().client();
        if let Some(refusal) = self.popup_grab_refusal(&seat, client.as_ref(), serial) {
            tracing::warn!(
                popup = ?surface.wl_surface().id(),
                ?serial,
                ?refusal,
                "xdg grab: refused, popup dismissed"
            );
            surface.send_popup_done();
            return;
        }

        // The popup's window has to hold the keyboard before its grab is set.
        self.apply_pending_raise();
        let kind = PopupKind::Xdg(surface);
        let popup_id = kind.wl_surface().id();

        // Resolve the popup's root surface to a keyboard focus target. A failure
        // here means we silently skip the grab — the popup then never gets
        // dismissed on an outside click — so it must be loud, not silent.
        let root_surface = match find_popup_root_surface(&kind) {
            Ok(root) => Some(root),
            Err(err) => {
                tracing::warn!(
                    "xdg grab: popup {:?} has no resolvable root surface ({:?}) — grab skipped, \
                     this popup will not be dismissed on outside clicks",
                    popup_id,
                    err
                );
                None
            }
        };

        let root = root_surface.and_then(|root| {
            let target = self
                .workspaces
                .spaces_elements()
                .find(|w| w.wl_surface().map(|s| *s == root).unwrap_or(false))
                .cloned()
                .map(KeyboardFocusTarget::from)
                .or_else(|| {
                    self.workspaces
                        .outputs()
                        .find_map(|o| {
                            let map = layer_map_for_output(o);
                            map.layer_for_surface(&root, WindowSurfaceType::TOPLEVEL)
                                .cloned()
                        })
                        .map(KeyboardFocusTarget::LayerSurface)
                });
            if target.is_none() {
                tracing::warn!(
                    "xdg grab: popup {:?} root {:?} is neither a mapped window nor a layer \
                     surface — grab skipped, this popup will not be dismissed on outside clicks",
                    popup_id,
                    root.id()
                );
            }
            target
        });

        if let Some(root) = root {
            let ret = self.popups.grab_popup(root, kind, &seat, serial);

            if let Err(ref err) = ret {
                tracing::warn!("xdg grab: grab_popup failed for {:?}: {:?}", popup_id, err);
            }

            if let Ok(mut grab) = ret {
                // A pointer grab another client holds (an interactive move,
                // say) is left alone: the popup is dismissed instead.
                if let Some(pointer) = seat.get_pointer() {
                    let foreign = pointer.is_grabbed()
                        && !(pointer.has_grab(serial)
                            || pointer
                                .has_grab(grab.previous_serial().unwrap_or_else(|| grab.serial())))
                        && pointer
                            .grab_start_data()
                            .and_then(|data| data.focus)
                            .and_then(|(focus, _)| focus.wl_surface().and_then(|s| s.client()))
                            .is_some_and(|holder| Some(&holder) != client.as_ref());
                    if foreign {
                        tracing::warn!(
                            "xdg grab: another client holds the pointer grab, popup {:?} dismissed",
                            popup_id
                        );
                        grab.ungrab(PopupUngrabStrategy::All);
                        return;
                    }
                }
                if let Some(keyboard) = seat.get_keyboard() {
                    if keyboard.is_grabbed()
                        && !(keyboard.has_grab(serial)
                            || keyboard.has_grab(grab.previous_serial().unwrap_or(serial)))
                    {
                        // What is left in the keyboard's grab slot here is
                        // nobody's live grab: smithay's per-seat popup state
                        // refused `grab_popup` while another client's popups
                        // held a grab, so this is a popup grab that has ended
                        // but not been taken out yet (a click away dismisses
                        // the popups before the keyboard hears of it), or an
                        // input method's. The user's latest press went to
                        // this popup's client (checked above), so the keys
                        // are this client's either way.
                        keyboard.unset_grab(self);
                    }
                    keyboard.set_focus(self, grab.current_grab(), serial);
                    keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), serial);
                }
                if let Some(pointer) = seat.get_pointer() {
                    if pointer.is_grabbed()
                        && !(pointer.has_grab(serial)
                            || pointer
                                .has_grab(grab.previous_serial().unwrap_or_else(|| grab.serial())))
                    {
                        // This client's own leftover grab (checked above).
                        pointer.unset_grab(
                            self,
                            serial,
                            smithay::backend::input::InputTime::from_millis(0),
                        );
                    }
                    pointer.set_grab(self, PopupPointerGrab::new(&grab), serial, Focus::Keep);
                }
            }
        }
    }
}

impl<BackendData: Backend> Otto<BackendData> {
    pub fn move_request_xdg(
        &mut self,
        surface: &ToplevelSurface,
        seat: &Seat<Self>,
        serial: Serial,
    ) {
        if let Some(touch) = seat.get_touch() {
            if touch.has_grab(serial) {
                let start_data = touch.grab_start_data().unwrap();

                // If the client disconnects after requesting a move
                // we can just ignore the request
                let id = surface.wl_surface().id();
                let Some(window) = self.workspaces.get_window_for_surface(&id) else {
                    return;
                };

                // If the focus was for a different surface, ignore the request.
                if start_data.focus.is_none()
                    || !start_data
                        .focus
                        .as_ref()
                        .unwrap()
                        .0
                        .same_client_as(&surface.wl_surface().id())
                {
                    return;
                }

                // A minimised window is unmapped from every space: nothing
                // on screen to move, and no location to move it from (#322).
                if window.is_minimised() {
                    return;
                }
                let Some(mut initial_window_location) = self.workspaces.element_location(window)
                else {
                    return;
                };

                // If surface is maximized then unmaximize it
                let is_maximized = surface.with_pending_state(|state| {
                    state.states.contains(xdg_toplevel::State::Maximized)
                });
                if is_maximized {
                    // Get current maximized geometry before unmaximizing
                    let Some(maximized_geometry) = self.workspaces.element_geometry(window) else {
                        return;
                    };
                    let touch_location = start_data.location;

                    // Calculate grab point relative to maximized window
                    let grab_offset_x = touch_location.x - maximized_geometry.loc.x as f64;
                    let grab_offset_y = touch_location.y - maximized_geometry.loc.y as f64;

                    // Calculate grab ratio (0.0 to 1.0)
                    let grab_ratio_x = if maximized_geometry.size.w > 0 {
                        (grab_offset_x / maximized_geometry.size.w as f64).clamp(0.0, 1.0)
                    } else {
                        0.5
                    };
                    let grab_ratio_y = if maximized_geometry.size.h > 0 {
                        (grab_offset_y / maximized_geometry.size.h as f64).clamp(0.0, 1.0)
                    } else {
                        0.5
                    };

                    surface.with_pending_state(|state| {
                        state.states.unset(xdg_toplevel::State::Maximized);
                        state.size = None;
                    });

                    surface.send_configure();

                    // Get restored window size from unmaximised_rect
                    let id = surface.wl_surface().id();
                    if let Some(view) = self.workspaces.get_window_view(&id) {
                        let restored_size = view.unmaximised_rect.size;

                        // Calculate new grab offset based on restored size
                        let new_grab_offset_x = grab_ratio_x * restored_size.w as f64;
                        let new_grab_offset_y = grab_ratio_y * restored_size.h as f64;

                        // Position window so grab point stays under touch point
                        let new_x = touch_location.x - new_grab_offset_x;
                        let new_y = touch_location.y - new_grab_offset_y;

                        initial_window_location = (new_x as i32, new_y as i32).into();
                    } else {
                        // Fallback: use touch location
                        initial_window_location = start_data.location.to_i32_round();
                    }
                }

                let in_tree = self.window_is_tiled(window);
                let start_location = start_data.location;
                let grab = TouchMoveSurfaceGrab {
                    start_data,
                    window: window.clone(),
                    initial_window_location,
                    pending_tiling_detach: in_tree,
                    tiling_detached: false,
                    last_location: start_location,
                };

                touch.set_grab(self, grab, serial);
                return;
            }
        }

        let pointer = seat.get_pointer().unwrap();

        // Check that this surface has a click grab.
        if !pointer.has_grab(serial) {
            return;
        }

        let start_data = pointer.grab_start_data().unwrap();

        // If the client disconnects after requesting a move
        // we can just ignore the request
        let id = surface.wl_surface().id();
        let Some(window) = self.workspaces.get_window_for_surface(&id).cloned() else {
            return;
        };

        // If the focus was for a different surface, ignore the request.
        if start_data.focus.is_none()
            || !start_data
                .focus
                .as_ref()
                .unwrap()
                .0
                .same_client_as(&surface.wl_surface().id())
        {
            return;
        }

        self.begin_pointer_move(&window, surface, seat, start_data, serial);
    }

    /// Start a pointer move grab for a window Otto itself decorated.
    ///
    /// Unlike [`move_request_xdg`] there is no client request and no
    /// client-focus check to make: the press landed on the server-side
    /// titlebar, which is Otto's own surface-less input target, so the grab's
    /// focus is the decoration view rather than the client.
    ///
    /// Must not be called from inside a pointer dispatch — see the note at the
    /// call site in `WindowDecorationView::on_button`.
    pub fn move_request_ssd(
        &mut self,
        window: &crate::shell::WindowElement,
        seat: &Seat<Self>,
        serial: Serial,
    ) {
        let Some(pointer) = seat.get_pointer() else {
            return;
        };
        if !pointer.has_grab(serial) {
            return;
        }
        self.apply_pending_raise();
        let Some(start_data) = pointer.grab_start_data() else {
            return;
        };
        let Some(surface) = window.toplevel().cloned() else {
            return;
        };
        self.begin_pointer_move(window, &surface, seat, start_data, serial);
    }

    /// Start a pointer resize grab for a window Otto itself decorated.
    ///
    /// A server-decorated client has no frame of its own to grab, so it never
    /// sends `resize_request`; the press landed on Otto's own border strip
    /// (see [`crate::workspaces::WindowResizeView`]) and the grab's focus is
    /// that view rather than the client.
    ///
    /// Must not be called from inside a pointer dispatch — see the note at the
    /// call site in `WindowResizeView::on_button`.
    pub fn resize_request_ssd(
        &mut self,
        window: &crate::shell::WindowElement,
        seat: &Seat<Self>,
        serial: Serial,
        edges: ResizeEdge,
    ) {
        let Some(pointer) = seat.get_pointer() else {
            return;
        };
        if !pointer.has_grab(serial) {
            return;
        }
        self.apply_pending_raise();
        let Some(start_data) = pointer.grab_start_data() else {
            return;
        };
        let Some(toplevel) = window.toplevel().cloned() else {
            return;
        };
        if window.is_minimised() {
            return;
        }
        // A tile's border drags the split under it, not the window.
        match self.tiling_resize_begin(window, edges) {
            TilingResizeStart::Started => {
                self.is_resizing = true;
                let grab = PointerTilingResizeGrab {
                    start_data,
                    window: window.clone(),
                };
                pointer.set_grab(self, grab, serial, Focus::Clear);
                return;
            }
            TilingResizeStart::NoSplit => return,
            TilingResizeStart::NotTiled => {}
        }

        // A maximized or fullscreen window has no free size to drag.
        if window.is_maximized() || window.is_fullscreen() {
            return;
        }
        self.clear_tiled_marker(window);
        let Some(initial_window_location) = self.workspaces.element_location(window) else {
            return;
        };
        let initial_window_size = window.geometry().size;

        with_states(toplevel.wl_surface(), move |states| {
            states
                .data_map
                .get::<RefCell<SurfaceData>>()
                .unwrap()
                .borrow_mut()
                .resize_state = ResizeState::Resizing(ResizeData {
                edges,
                initial_window_location,
                initial_window_size,
            });
        });

        let grab = PointerResizeSurfaceGrab {
            start_data,
            window: window.clone(),
            edges,
            initial_window_location,
            initial_window_size,
            last_window_size: initial_window_size,
        };
        pointer.set_grab(self, grab, serial, Focus::Clear);
    }

    /// Install the move grab: restore a maximized/tiled window under the
    /// cursor first, then hand the pointer to `PointerMoveSurfaceGrab`.
    fn begin_pointer_move(
        &mut self,
        window: &crate::shell::WindowElement,
        surface: &ToplevelSurface,
        seat: &Seat<Self>,
        start_data: smithay::input::pointer::GrabStartData<Self>,
        serial: Serial,
    ) {
        let Some(pointer) = seat.get_pointer() else {
            return;
        };
        // A minimised window is unmapped from every space, so it has no
        // location: a client can still ask to move it, with a serial from a
        // click in another of its windows (#322).
        if window.is_minimised() {
            return;
        }
        let Some(initial_window_location) = self.workspaces.element_location(window) else {
            return;
        };

        // A maximized or tiled window is restored INTO the drag, by the grab
        // itself, once the pointer has actually travelled — see
        // `PointerMoveSurfaceGrab::motion`. Doing it here instead would make a
        // plain click on the titlebar unmaximize the window, and would eat the
        // first press of the double click that zooms it.
        let id = surface.wl_surface().id();
        let is_maximized = window.is_maximized();
        let is_tiled = self
            .workspaces
            .get_window_view(&id)
            .map(|v| v.tiled_zone.is_some())
            .unwrap_or(false);

        // A leaf of a tiling tree leaves it into the drag rather than being
        // restored to a floating rect (`specs/tiling.md`, *Dragging a
        // window*); the two are mutually exclusive.
        let in_tree = self.window_is_tiled(window);

        let grab = PointerMoveSurfaceGrab {
            start_data,
            window: window.clone(),
            initial_window_location,
            active_zone: None,
            pending_restore: !in_tree && (is_maximized || is_tiled),
            drag_origin: pointer.current_location(),
            pending_tiling_detach: in_tree,
            tiling_detached: false,
        };

        pointer.set_grab(self, grab, serial, Focus::Clear);
    }

    /// Restore a maximized or tiled window into a drag that has just started,
    /// keeping the point the user grabbed under the cursor.
    ///
    /// Returns the window's new origin, for the grab to measure from.
    pub fn restore_window_for_drag(
        &mut self,
        window: &crate::shell::WindowElement,
        pointer_location: smithay::utils::Point<f64, smithay::utils::Logical>,
    ) -> Option<smithay::utils::Point<i32, smithay::utils::Logical>> {
        let surface = window.toplevel()?.clone();
        let id = surface.wl_surface().id();
        let initial_window_location;
        {
            // The geometry it is being restored FROM.
            let maximized_geometry = self.workspaces.element_geometry(window)?;

            // Calculate grab point relative to maximized window
            let grab_offset_x = pointer_location.x - maximized_geometry.loc.x as f64;
            let grab_offset_y = pointer_location.y - maximized_geometry.loc.y as f64;

            // Calculate grab ratio (0.0 to 1.0)
            let grab_ratio_x = if maximized_geometry.size.w > 0 {
                (grab_offset_x / maximized_geometry.size.w as f64).clamp(0.0, 1.0)
            } else {
                0.5
            };
            let grab_ratio_y = if maximized_geometry.size.h > 0 {
                (grab_offset_y / maximized_geometry.size.h as f64).clamp(0.0, 1.0)
            } else {
                0.5
            };

            surface.with_pending_state(|state| {
                state.states.unset(xdg_toplevel::State::Maximized);
                state.states.unset(xdg_toplevel::State::TiledLeft);
                state.states.unset(xdg_toplevel::State::TiledRight);
                state.states.unset(xdg_toplevel::State::TiledTop);
                state.states.unset(xdg_toplevel::State::TiledBottom);
                state.size = None;
            });

            surface.send_configure();

            // Clear the tiled marker now that the window is being dragged free.
            if let Some(mut view) = self.workspaces.get_window_view(&id) {
                view.tiled_zone = None;
                self.workspaces.set_window_view(&id, view);
            }

            // Get restored window size from unmaximised_rect
            if let Some(view) = self.workspaces.get_window_view(&id) {
                let restored_size = view.unmaximised_rect.size;

                // Calculate new grab offset based on restored size
                let new_grab_offset_x = grab_ratio_x * restored_size.w as f64;
                let new_grab_offset_y = grab_ratio_y * restored_size.h as f64;

                // Position window so grab point stays under cursor
                let new_x = pointer_location.x - new_grab_offset_x;
                let new_y = pointer_location.y - new_grab_offset_y;

                initial_window_location = (new_x as i32, new_y as i32).into();
            } else {
                // Fallback: position window centered under cursor
                initial_window_location =
                    (pointer_location.x as i32, pointer_location.y as i32).into();
            }
        }

        // The window is no longer maximized as far as the rest of the
        // compositor is concerned either — the flag and the state the client
        // was just told go together.
        window.set_is_maximized(false);

        // The window's geometry just changed under any popup it has open;
        // re-run the unconstrain pass so an open menu stays on screen.
        self.reposition_popups_for_window(window);

        Some(initial_window_location)
    }

    /// Snap `window` into the given tiling `zone` on its current output, animating
    /// size and position the same way maximize does. Records the pre-snap geometry
    /// in the window view so dragging the window off later restores it.
    pub fn apply_tile(&mut self, window: &WindowElement, zone: crate::workspaces::TileZone) {
        use crate::workspaces::TileZone;

        let Some(output) = self
            .workspaces
            .output_for_window(window)
            .or_else(|| self.workspaces.outputs_for_element(window).first().cloned())
            .or_else(|| {
                self.workspaces
                    .outputs()
                    .find(|o| !crate::virtual_output::is_virtual_output(o))
                    .cloned()
            })
        else {
            return;
        };

        // Fresh exclusive zones, then derive the target rect for this zone.
        self.recalculate_exclusive_zones(&output);
        let target = zone.target_rect(self.usable_zone(&output));

        let Some(current_geometry) = self.workspaces.element_geometry(window) else {
            return;
        };

        // Remember the pre-snap geometry for restore-on-drag-off, unless the
        // window is already tiled/maximized (keep the original restore rect).
        let id = window.id();
        if let Some(mut view) = self.workspaces.get_window_view(&id) {
            let already_tiled = view.tiled_zone.is_some()
                || window
                    .toplevel()
                    .map(|t| {
                        t.with_pending_state(|s| s.states.contains(xdg_toplevel::State::Maximized))
                    })
                    .unwrap_or(false);
            if !already_tiled {
                view.unmaximised_rect = current_geometry;
            }
            view.tiled_zone = Some(zone);
            self.workspaces.set_window_view(&id, view);
        }

        match window.underlying_surface() {
            WindowSurface::Wayland(_) => {
                let Some(toplevel) = window.toplevel().cloned() else {
                    return;
                };

                let transition = Transition::ease_out(0.3);
                let animation = self
                    .layers_engine
                    .add_animation_from_transition(&transition, false);

                // `current_geometry` and `target` are both decorated (space)
                // rects; the client is configured without the titlebar Otto
                // draws on top of it — stripped per frame, see
                // `animated_client_size`.
                let current_size = Size::<i32, Logical>::from((
                    current_geometry.size.w.max(600),
                    current_geometry.size.h.max(400),
                ));
                let new_size = target.size;

                let maximize = matches!(zone, TileZone::Maximize);
                // Same reason as in `maximize_request`: the state below lands on
                // the animation's last frame, this flag has to be true now.
                window.set_is_maximized(maximize);

                let s = toplevel.clone();
                let w = window.clone();
                self.layers_engine.on_animation_update(
                    animation,
                    move |p: f32| {
                        let size = animated_client_size(&w, current_size, new_size, p);
                        s.with_pending_state(|state| {
                            if (p - 1.0).abs() < f32::EPSILON {
                                // Replace any prior maximized/tiled flags with this
                                // zone's. A half-snapped window is still a floating
                                // one: it keeps its full decoration, as the
                                // compositor's own titlebar does, so it is not told
                                // it is tiled. Only the tiling tree's cells are.
                                state.states.unset(xdg_toplevel::State::Maximized);
                                state.states.unset(xdg_toplevel::State::TiledLeft);
                                state.states.unset(xdg_toplevel::State::TiledRight);
                                state.states.unset(xdg_toplevel::State::TiledTop);
                                state.states.unset(xdg_toplevel::State::TiledBottom);
                                if maximize {
                                    state.states.set(xdg_toplevel::State::Maximized);
                                }
                            }
                            state.size = Some(size);
                        });
                        s.send_configure();
                    },
                    false,
                );
                self.layers_engine.start_animation(animation, 0.0);

                // Pin the destination output: `target` comes from this output's
                // usable zone, and the window still has its pre-tile size here.
                self.workspaces.map_window_on_output(
                    &output,
                    window,
                    target.loc,
                    true,
                    Some(transition),
                );
            }
            #[cfg(feature = "xwayland")]
            WindowSurface::X11(x11) => {
                let x11 = x11.clone();
                self.apply_tile_x11(&x11, &output, target, matches!(zone, TileZone::Maximize));
            }
        }

        // The window sits at its new rect now, so its menus have to be placed
        // against it again.
        self.reposition_popups_for_window(window);
    }

    /// Re-send the client size of a window whose geometry is owned by a zone
    /// — maximized, or tiled — after something under it changed: the client
    /// size is the zone minus Otto's titlebar, and a window that just gained
    /// or lost that titlebar is otherwise a bar's height off its zone. Does
    /// nothing for a floating window.
    pub fn refit_window_to_zone(&mut self, window: &WindowElement) {
        let Some(toplevel) = window.toplevel().cloned() else {
            return;
        };
        let Some(target) = self.zone_target(window) else {
            return;
        };
        let size = window.client_size(target.size);
        toplevel.with_pending_state(|state| {
            state.size = Some(size);
        });
        // Before the initial configure the size simply rides along with it.
        let initial_configure_sent = with_states(toplevel.wl_surface(), |states| {
            states
                .data_map
                .get::<XdgToplevelSurfaceData>()
                .unwrap()
                .lock()
                .unwrap()
                .initial_configure_sent
        });
        if initial_configure_sent {
            toplevel.send_pending_configure();
        }
    }

    /// The rect a maximized or half-tiled window should fill right now, with
    /// fresh exclusive zones; `None` for a floating window.
    fn zone_target(&mut self, window: &WindowElement) -> Option<Rectangle<i32, Logical>> {
        let tiled_zone = self
            .workspaces
            .get_window_view(&window.id())
            .and_then(|view| view.tiled_zone);
        let zone = match (window.is_maximized(), tiled_zone) {
            (true, _) => crate::workspaces::TileZone::Maximize,
            (false, Some(zone)) => zone,
            (false, None) => return None,
        };
        let output = self
            .workspaces
            .output_for_window(window)
            .or_else(|| self.workspaces.outputs_for_element(window).first().cloned())?;
        self.recalculate_exclusive_zones(&output);
        Some(zone.target_rect(self.usable_zone(&output)))
    }

    /// Move and resize every maximized or half-tiled window whose zone no
    /// longer matches the usable area — the dock moved to another edge, or a
    /// layer-shell panel reserved or released space. `output` limits the sweep
    /// to one screen. Windows on hidden workspaces are refitted in place; the
    /// stacking order and restore rects are left alone. Tiling workspaces are
    /// laid out again for the same reason.
    pub fn refit_zoned_windows(&mut self, output: Option<&Output>) {
        let windows: Vec<WindowElement> = self.workspaces.spaces_elements().cloned().collect();
        for window in windows {
            if window.is_fullscreen() {
                continue;
            }
            if let Some(output) = output {
                if self
                    .workspaces
                    .output_for_window(&window)
                    .is_none_or(|o| o.name() != output.name())
                {
                    continue;
                }
            }
            self.move_window_to_zone(&window);
        }

        let outputs: Vec<Output> = match output {
            Some(output) => vec![output.clone()],
            None => self.workspaces.outputs().cloned().collect(),
        };
        for output in outputs {
            self.relayout_workspace(&output, true);
        }
    }

    /// Animate a zoned window to its zone's current rect. Nothing happens when
    /// it is already there or is floating.
    fn move_window_to_zone(&mut self, window: &WindowElement) {
        let Some(target) = self.zone_target(window) else {
            return;
        };
        let Some(current) = self.workspaces.element_geometry(window) else {
            return;
        };
        if current == target {
            return;
        }
        let transition = Transition::ease_out(0.3);

        match window.underlying_surface() {
            WindowSurface::Wayland(_) => {
                let Some(toplevel) = window.toplevel().cloned() else {
                    return;
                };
                let animation = self
                    .layers_engine
                    .add_animation_from_transition(&transition, false);
                let (from, to) = (current.size, target.size);
                let w = window.clone();
                self.layers_engine.on_animation_update(
                    animation,
                    move |p: f32| {
                        let size = animated_client_size(&w, from, to, p);
                        toplevel.with_pending_state(|state| {
                            state.size = Some(size);
                        });
                        toplevel.send_configure();
                    },
                    false,
                );
                self.layers_engine.start_animation(animation, 0.0);
            }
            #[cfg(feature = "xwayland")]
            WindowSurface::X11(x11) => {
                let _ = x11.configure(target);
            }
        }

        self.workspaces
            .relocate_window(window, target.loc, Some(transition));
        self.reposition_popups_for_window(window);
    }

    /// Forget that `window` is tiled, without moving it: a window the user
    /// resizes by hand is floating again at whatever size the drag leaves it,
    /// and the tile shortcut must snap it afresh rather than untile it to a
    /// rect that no longer means anything.
    pub fn clear_tiled_marker(&mut self, window: &WindowElement) {
        let id = window.id();
        let Some(mut view) = self.workspaces.get_window_view(&id) else {
            return;
        };
        if view.tiled_zone.is_none() {
            return;
        }
        view.tiled_zone = None;
        self.workspaces.set_window_view(&id, view);

        if let Some(toplevel) = window.toplevel() {
            toplevel.with_pending_state(|state| {
                state.states.unset(xdg_toplevel::State::TiledLeft);
                state.states.unset(xdg_toplevel::State::TiledRight);
                state.states.unset(xdg_toplevel::State::TiledTop);
                state.states.unset(xdg_toplevel::State::TiledBottom);
            });
        }
    }

    /// Drop `window` out of its tile, back to the floating rect saved when it
    /// was first snapped. Clears the tiled marker and the tiled/maximized
    /// states the client was told about.
    pub fn untile(&mut self, window: &WindowElement) {
        let id = window.id();
        let Some(mut view) = self.workspaces.get_window_view(&id) else {
            return;
        };
        if view.tiled_zone.is_none() {
            return;
        }
        view.tiled_zone = None;
        self.workspaces.set_window_view(&id, view);
        window.set_is_maximized(false);
        self.restore_to_floating(window);
    }

    /// Animate `window` back to its saved floating rect, dropping every
    /// maximized/tiled state. Shared by unmaximize and untile — the caller
    /// owns `is_maximized` and `tiled_zone`, this only moves the window.
    pub fn restore_to_floating(&mut self, window: &WindowElement) {
        match window.underlying_surface() {
            WindowSurface::Wayland(_) => {}
            #[cfg(feature = "xwayland")]
            WindowSurface::X11(x11) => {
                let x11 = x11.clone();
                self.unmaximize_request_x11(&x11);
                return;
            }
        }

        let Some(surface) = window.toplevel().cloned() else {
            return;
        };
        let id = surface.wl_surface().id();
        let Some(mut view) = self.workspaces.get_window_view(&id) else {
            return;
        };

        // Nothing to restore to means restoring to nothing: the window
        // would be configured 0x0, keep the size it has, and the click
        // would look like it did nothing at all.
        if view.unmaximised_rect.size.is_empty() {
            let zone = self
                .workspaces
                .output_for_window(window)
                .map(|output| self.usable_zone(&output))
                .unwrap_or(view.unmaximised_rect);
            view.unmaximised_rect = default_restored_rect(zone);
            self.workspaces.set_window_view(&id, view.clone());
        }

        let current_element_geometry = self
            .workspaces
            .element_geometry(window)
            .unwrap_or(view.unmaximised_rect);

        let transition = Transition::ease_out(0.3);
        let animation = self
            .layers_engine
            .add_animation_from_transition(&transition, false);

        // Both rects are decorated (space) geometry — strip the titlebar
        // before handing sizes to the client.
        let current_client_size = window.client_size(current_element_geometry.size);
        let new_client_size = window.client_size(view.unmaximised_rect.size);

        let current_width = current_client_size.w as f32;
        let current_height = current_client_size.h as f32;

        let new_width = new_client_size.w as f32;
        let new_height = new_client_size.h as f32;

        // Dropped up front, for the same reason it is set up front in
        // `maximize_request`.
        surface.with_pending_state(|state| {
            state.states.unset(xdg_toplevel::State::Maximized);
            state.states.unset(xdg_toplevel::State::TiledLeft);
            state.states.unset(xdg_toplevel::State::TiledRight);
            state.states.unset(xdg_toplevel::State::TiledTop);
            state.states.unset(xdg_toplevel::State::TiledBottom);
        });

        let s = surface.clone();
        self.layers_engine.on_animation_update(
            animation,
            move |p: f32| {
                let width = current_width.interpolate(&new_width, p) as i32;
                let height = current_height.interpolate(&new_height, p) as i32;
                let size = Rectangle::new((0, 0).into(), (width, height).into());
                s.with_pending_state(|state| {
                    state.size = Some(size.size);
                });
                s.send_configure();
            },
            false,
        );
        self.layers_engine.start_animation(animation, 0.0);

        self.workspaces
            .map_window(window, view.unmaximised_rect.loc, true, Some(transition));

        self.reposition_popups_for_window(window);
    }

    /// Snap the keyboard-focused window into `zone` (keyboard-shortcut entry point).
    ///
    /// The shortcut toggles: asking for the zone a window is already tiled to
    /// drops it back to its floating rect. Asking for the OTHER zone re-tiles
    /// it, keeping the floating rect it has held since the first snap.
    pub fn tile_focused_window(&mut self, zone: crate::workspaces::TileZone) {
        let Some(window) = self
            .seat
            .get_keyboard()
            .and_then(|keyboard| keyboard.current_focus())
            .and_then(|focus| match focus {
                KeyboardFocusTarget::Window(window) => Some(window),
                _ => None,
            })
        else {
            return;
        };

        // A window pinned to one size cannot fill half a screen any more than
        // it can fill a whole one — see `maximize_request`.
        if !window.is_resizable() {
            return;
        }

        // Keyed off the stored zone, never off geometry: a window the user
        // resized after tiling is floating again, and comparing rects would
        // have it untile to a stale position instead of snapping.
        let current_zone = self
            .workspaces
            .get_window_view(&window.id())
            .and_then(|view| view.tiled_zone);
        if current_zone == Some(zone) && !window.is_maximized() {
            self.untile(&window);
            return;
        }

        self.apply_tile(&window, zone);
    }

    /// Re-run the unconstrain pass for every popup of `window`, and tell the
    /// clients about it.
    ///
    /// A popup's placement is resolved once, against the parent window as it
    /// stood when the popup mapped. Move or resize that window afterwards —
    /// tiling it to half the screen, say — and the popup keeps its offset
    /// inside the parent and rides out past the screen edge. Recomputing the
    /// unconstrained geometry pulls it back onto the output.
    ///
    /// Only reactive positioners (xdg_positioner v3+) can be reconfigured; for
    /// the rest `send_pending_configure` errors out and the popup keeps the
    /// placement it committed, which is what the protocol asks of us.
    pub(crate) fn reposition_popups_for_window(&mut self, window: &WindowElement) {
        let Some(surface) = window.wl_surface().map(|s| s.into_owned()) else {
            return;
        };
        let popups: Vec<PopupSurface> = PopupManager::popups_for_surface(&surface)
            .filter_map(|(kind, _)| match kind {
                PopupKind::Xdg(popup) => Some(popup),
                _ => None,
            })
            .collect();

        for popup in popups {
            self.unconstrain_popup(&popup);
            if let Err(err) = popup.send_pending_configure() {
                tracing::debug!(
                    target: "otto::popups",
                    "reposition {:?} declined: {:?}",
                    popup.wl_surface().id(),
                    err
                );
            }
        }
    }

    pub(crate) fn unconstrain_popup(&self, popup: &PopupSurface) {
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else {
            return;
        };
        let root_id = root.id();

        // Try window path first, then layer shell path
        if let Some(window) = self.workspaces.get_window_for_surface(&root_id) {
            let mut outputs_for_window = self.workspaces.outputs_for_element(window);
            if outputs_for_window.is_empty() {
                return;
            }

            let mut outputs_geo = self
                .workspaces
                .output_geometry(&outputs_for_window.pop().unwrap())
                .unwrap();
            for output in outputs_for_window {
                outputs_geo = outputs_geo.merge(self.workspaces.output_geometry(&output).unwrap());
            }

            let window_geo = self.workspaces.element_geometry(window).unwrap();

            let mut target = outputs_geo;
            target.loc -= get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone()));
            // `target` has to end up in the popup's own space, which is the
            // client's *window geometry* — one titlebar below the decorated
            // frame `element_geometry` reports. Subtracting only the frame
            // origin leaves the pass believing there is a bar's worth of room
            // below the output that isn't there.
            target.loc -= window_geo.loc;
            target.loc -= smithay::utils::Point::from((0, window.decoration_height()));

            popup.with_pending_state(|state| {
                state.geometry = state.positioner.get_unconstrained_geometry(target);
                clamp_popup_to_target(&mut state.geometry, target);
            });
        } else if let Some(layer_shell_surf) = self.layer_surfaces.get(&root_id) {
            // Layer shell popup: constrain within the output bounds
            let output = layer_shell_surf.output().clone();
            let Some(output_geo) = self.workspaces.output_geometry(&output) else {
                return;
            };
            let layer_geo = layer_shell_surf.compute_geometry(output_geo);

            // Target is relative to the layer surface position
            let mut target = output_geo;
            target.loc -= get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone()));
            target.loc -= layer_geo.loc;

            popup.with_pending_state(|state| {
                state.geometry = state.positioner.get_unconstrained_geometry(target);
                tracing::debug!(
                    "unconstrain layer popup: geo={:?} target={:?}",
                    state.geometry,
                    target
                );
                clamp_popup_to_target(&mut state.geometry, target);
                tracing::debug!("  after clamp: geo={:?}", state.geometry);
            });
        }
    }

    /// Get or create a layer for a surface
    /// Returns existing layer from cache if available, otherwise creates a new one
    pub(crate) fn get_or_create_layer_for_surface(&mut self, surface: &WlSurface) -> Layer {
        let surface_id = surface.id();

        if let Some(layer) = self.surface_layers.get(&surface_id) {
            if self.layers_engine.is_layer_alive(&layer.id) {
                return layer.clone();
            }
            self.surface_layers.remove(&surface_id);
        }

        let key = format!("surface_{:?}", surface_id);
        let layer = self.layers_engine.new_layer();
        layer.set_key(&key);
        layer.set_picture_cached(true);

        self.surface_layers
            .insert(surface_id.clone(), layer.clone());
        layer
    }

    /// Ensure all surfaces in the tree have rendering layers
    /// This is called during rendering to lazily create layers as needed
    /// Note: get_or_create_layer_for_surface already handles cache insertion
    pub(crate) fn ensure_surface_tree_layers(&mut self, surface: &WlSurface) {
        with_surface_tree_downward(
            surface,
            (),
            |_, _, _| TraversalAction::DoChildren(()),
            |surface, _states, _| {
                // This will create and cache the layer if it doesn't exist
                // If it exists, it just returns it without modifying the cache
                let _ = self.get_or_create_layer_for_surface(surface);
            },
            |_, _, _| true,
        );
    }

    fn layer_has_parent(&self, layer: layers::engine::NodeRef) -> bool {
        self.layers_engine.scene().with_arena(|arena| {
            arena
                .get(layer.into())
                .is_some_and(|node| !node.is_removed() && node.parent().is_some())
        })
    }

    /// Delete a layer, whether or not it is in the scene's tree.
    ///
    /// The engine only frees deleted layers it finds below the scene root, so
    /// `mark_for_delete` on a layer that never got a parent keeps it for the
    /// whole session. Such a layer is put under the root, hidden, first.
    pub(crate) fn delete_layer(&self, layer: layers::engine::NodeRef) {
        if !self.layer_has_parent(layer) {
            if let Some(orphan) = self.layers_engine.get_layer(&layer) {
                orphan.set_hidden(true);
                let _ = self.layers_engine.append_layer(&layer, None);
            }
        }
        self.layers_engine.mark_for_delete(layer);
    }

    /// Destroy the layer associated with a surface
    /// Removes from surface_layers hashmap and marks for deletion in layers_engine
    ///
    /// The layer of a surface whose window is fading out, or is about to
    /// (see `Otto::hold_frame_of_dying_surface`), is only forgotten here: the
    /// fade still draws it, and it goes with the window layer once
    /// the fade has ended (`Workspaces::reap_closed_windows`).
    /// A layer without a parent is in no window (a subsurface that was never
    /// shown), so nothing would take it along: it goes at once.
    pub(crate) fn destroy_layer_for_surface(
        &mut self,
        surface_id: &smithay::reexports::wayland_server::backend::ObjectId,
    ) {
        if let Some(layer) = self.surface_layers.remove(surface_id) {
            let in_a_window = self.layer_has_parent(layer.id);
            let fades_out = in_a_window
                && (self.workspaces.is_closing_surface(surface_id)
                    || self.is_dying_window_surface(surface_id));
            if !fades_out {
                self.delete_layer(layer.id);
            }
        }
        self.surface_layer_parents.remove(surface_id);
        crate::surface_config_cache::invalidate(surface_id);
    }

    /// Hide the layer of a surface that has left its window's surface tree.
    ///
    /// Destroying a `wl_subsurface` unmaps its surface at once, but the
    /// `wl_surface` lives on and a client may make it a subsurface again
    /// (Chrome reuses one for its omnibox dropdown). So the layer is hidden,
    /// not destroyed: the window sync un-hides it when the surface is back
    /// in a tree with a buffer. Dropping the recorded parent makes that sync
    /// append the layer to whichever parent it has then.
    pub(crate) fn hide_detached_surface_layer(
        &mut self,
        surface_id: &smithay::reexports::wayland_server::backend::ObjectId,
    ) {
        if let Some(layer) = self.surface_layers.get(surface_id) {
            layer.set_hidden(true);
        }
        self.surface_layer_parents.remove(surface_id);
    }
}

/// Slide popup geometry so it stays within the target rectangle.
/// This is the compositor's final safety net — applied regardless of the
/// client's constraint_adjustment flags.
fn clamp_popup_to_target(
    geo: &mut Rectangle<i32, smithay::utils::Logical>,
    target: Rectangle<i32, smithay::utils::Logical>,
) {
    // Slide horizontally
    let right_overshoot = (geo.loc.x + geo.size.w) - (target.loc.x + target.size.w);
    if right_overshoot > 0 {
        geo.loc.x -= right_overshoot;
    }
    if geo.loc.x < target.loc.x {
        geo.loc.x = target.loc.x;
    }

    // Slide vertically
    let bottom_overshoot = (geo.loc.y + geo.size.h) - (target.loc.y + target.size.h);
    if bottom_overshoot > 0 {
        geo.loc.y -= bottom_overshoot;
    }
    if geo.loc.y < target.loc.y {
        geo.loc.y = target.loc.y;
    }
}

/// The size to configure a client with, `p` of the way through a maximize or
/// tile animation from `from` to `to` — both decorated (space) rects.
///
/// The titlebar is stripped HERE, on every frame, rather than once when the
/// animation is set up: a client can change its decoration mode while the
/// animation is in flight. Chrome restoring a maximized window does exactly
/// that — it asks to be maximized, then asks for client-side decorations — and
/// a height fixed at set-up time would leave it a titlebar short of its zone,
/// with a strip of desktop showing under the maximized window.
pub(crate) fn animated_client_size(
    window: &WindowElement,
    from: Size<i32, Logical>,
    to: Size<i32, Logical>,
    p: f32,
) -> Size<i32, Logical> {
    let from = window.client_size(from);
    let to = window.client_size(to);
    let width = (from.w as f32).interpolate(&(to.w as f32), p) as i32;
    let height = (from.h as f32).interpolate(&(to.h as f32), p) as i32;
    Size::from((width, height))
}

/// Where a window goes when it is unmaximized but never had a size of its own
/// — a client that asked to be maximized before its first buffer.
///
/// Two thirds of the usable zone, centred in it: big enough to work in, small
/// enough that the restore is unmistakable.
pub(crate) fn default_restored_rect(
    zone: Rectangle<i32, smithay::utils::Logical>,
) -> Rectangle<i32, smithay::utils::Logical> {
    let size = (zone.size.w * 2 / 3, zone.size.h * 2 / 3);
    let loc = (
        zone.loc.x + (zone.size.w - size.0) / 2,
        zone.loc.y + (zone.size.h - size.1) / 2,
    );
    Rectangle::new(loc.into(), size.into())
}

/// The rect to remember as a window's restored geometry, given where it is
/// now and the usable area of the output it is on.
///
/// `current` is empty when the client asked to be fullscreen (or maximized)
/// before it ever committed a buffer — a game, a video player or a browser
/// restoring its last session does exactly that — and remembering an empty
/// rect is remembering 0x0: leaving fullscreen later would configure the
/// window to nothing at all and it would vanish. A window that has never had
/// a size of its own gets the size a fresh window gets.
pub(crate) fn restored_rect_or_default(
    current: Rectangle<i32, smithay::utils::Logical>,
    zone: Rectangle<i32, smithay::utils::Logical>,
) -> Rectangle<i32, smithay::utils::Logical> {
    if current.size.is_empty() {
        default_restored_rect(zone)
    } else {
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, smithay::utils::Logical> {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    #[test]
    fn a_window_with_a_size_is_remembered_as_it_is() {
        let current = rect(120, 80, 640, 480);
        assert_eq!(
            restored_rect_or_default(current, rect(0, 0, 1920, 1080)),
            current
        );
    }

    /// The bug this guards: a client that goes fullscreen before it has ever
    /// been given a size has no geometry, and remembering that empty rect made
    /// leaving fullscreen configure the window to 0x0.
    #[test]
    fn a_window_with_no_size_yet_falls_back_to_a_fresh_windows_rect() {
        let zone = rect(0, 30, 1920, 1050);
        let restored = restored_rect_or_default(rect(0, 0, 0, 0), zone);
        assert!(!restored.size.is_empty());
        assert_eq!(restored, default_restored_rect(zone));
    }

    /// A window can have a position but no size — the location is as
    /// meaningless as the size when the client has never been configured, so
    /// the whole rect is replaced rather than only the size.
    #[test]
    fn a_zero_size_at_an_offset_is_still_empty() {
        let zone = rect(0, 30, 1920, 1050);
        let restored = restored_rect_or_default(rect(400, 300, 0, 0), zone);
        assert_eq!(restored, default_restored_rect(zone));
    }
}
