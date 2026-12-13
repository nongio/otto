use smithay::{
    desktop::space::SpaceElement, reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    reexports::wayland_server::backend::ObjectId, reexports::wayland_server::Resource,
    utils::IsAlive, utils::SERIAL_COUNTER,
};

use crate::focus::KeyboardFocusTarget;

use super::{Backend, Otto};

/// Where the keyboard goes when exposé closes.
#[derive(Debug)]
enum ExposeExit {
    /// To the window whose preview is hovered, else the top window of the
    /// current workspace.
    HoveredOrTop,
    /// To this window, activated as a click on its preview would.
    Window(ObjectId),
    /// Nowhere: the caller hands it on.
    KeepFocus,
}

impl<BackendData: Backend> Otto<BackendData> {
    pub fn quit_appswitcher_app(&mut self) {
        self.workspaces.quit_appswitcher_app();
        // FIXME focus the previous window
    }
    pub fn toggle_maximize_focused_window(&mut self) {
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

        match window.underlying_surface() {
            smithay::desktop::WindowSurface::Wayland(_) => {
                if let Some(toplevel) = window.toplevel() {
                    let toplevel = toplevel.clone();
                    let is_maximized = toplevel.with_pending_state(|state| {
                        state.states.contains(xdg_toplevel::State::Maximized)
                    });
                    if is_maximized {
                        <Self as smithay::wayland::shell::xdg::XdgShellHandler>::unmaximize_request(
                            self, toplevel,
                        );
                    } else {
                        <Self as smithay::wayland::shell::xdg::XdgShellHandler>::maximize_request(
                            self, toplevel,
                        );
                    }
                }
            }
            #[cfg(feature = "xwayland")]
            smithay::desktop::WindowSurface::X11(surface) => {
                if surface.is_maximized() {
                    self.unmaximize_request_x11(surface);
                } else {
                    self.maximize_request_x11(surface);
                }
            }
        }
    }

    /// Minimise `window` into the dock and hand focus to the window that
    /// takes its place: what a window's own minimise request and the
    /// `minimize` command both do.
    pub fn minimize_window_element(&mut self, window: &crate::shell::WindowElement) {
        // Ignore duplicate minimize requests (e.g. rapid clicks while the
        // genie animation is still running).
        if window.is_minimised() {
            return;
        }
        let Some(id) = window.wl_surface().map(|s| s.id()) else {
            return;
        };
        // A fullscreen window leaves fullscreen first: minimised from its own
        // fullscreen workspace, it would leave that workspace on screen empty,
        // with the dock and the bar hidden. Leaving takes the window back to
        // the workspace it came from, removes the fullscreen one and brings
        // the chrome back; restoring later brings it back windowed.
        let was_fullscreen = window.is_fullscreen();
        if was_fullscreen {
            self.leave_fullscreen(window);
        }
        let Some(current_element_geometry) = self.workspaces.element_geometry(window) else {
            return;
        };

        // The size to restore to. Leaving fullscreen has just restored the
        // window's own; the geometry now is still the fullscreen one.
        if !was_fullscreen {
            if let Some(mut view) = self.workspaces.get_window_view(&id) {
                view.unmaximised_rect = current_element_geometry;
                self.workspaces.set_window_view(&id, view);
            }
        }

        // Leave scanout and re-import the current buffer BEFORE the genie
        // starts: the spawned animation task captures layer bounds and
        // renders scene content that promotion blanked.
        self.demote_scanout_window(window);
        let next_focus = self.workspaces.minimize_window(window);

        match next_focus {
            Some(wid) => self.set_keyboard_focus_on_surface(&wid),
            None => self.clear_keyboard_focus(),
        }
    }

    /// Takes `window` out of fullscreen the way its client's own request
    /// does, whichever kind of client it is.
    fn leave_fullscreen(&mut self, window: &crate::shell::WindowElement) {
        match window.underlying_surface() {
            smithay::desktop::WindowSurface::Wayland(toplevel) => {
                <Self as smithay::wayland::shell::xdg::XdgShellHandler>::unfullscreen_request(
                    self,
                    toplevel.clone(),
                );
            }
            #[cfg(feature = "xwayland")]
            smithay::desktop::WindowSurface::X11(surface) => {
                if let Some(xwm) = self.xwm.as_ref().map(|xwm| xwm.id()) {
                    <Self as smithay::xwayland::XwmHandler>::unfullscreen_request(
                        self,
                        xwm,
                        surface.clone(),
                    );
                }
            }
        }
    }

    /// Close every window of `window`'s application, as the dock's Quit does.
    /// The application is looked up the way the workspace model files it: by
    /// its raw app id, or the one Otto shows when it has none.
    pub fn quit_app_of(&mut self, window: &crate::shell::WindowElement) {
        let raw = window.xdg_app_id();
        let app_id = if raw.is_empty() {
            window.display_app_id(&self.display_handle)
        } else {
            raw
        };
        self.workspaces.quit_app(&app_id);
    }

    pub fn close_focused_window(&mut self) {
        if let Some(keyboard) = self.seat.get_keyboard() {
            if let Some(KeyboardFocusTarget::Window(window)) = keyboard.current_focus() {
                match window.underlying_surface() {
                    smithay::desktop::WindowSurface::Wayland(toplevel) => toplevel.send_close(),
                    #[cfg(feature = "xwayland")]
                    smithay::desktop::WindowSurface::X11(surface) => {
                        let _ = surface.close();
                    }
                }
            }
        }
    }

    pub fn raise_next_app_window(&mut self) {
        if let Some(wid) = self.workspaces.raise_next_app_window() {
            self.set_keyboard_focus_on_surface(&wid);
        }
    }

    pub fn focus_app(&mut self, app_id: &str) -> bool {
        if let Some(wid) = self.workspaces.focus_app(app_id) {
            self.set_keyboard_focus_on_surface(&wid);
            true
        } else {
            false
        }
    }

    pub fn activate_window(&mut self, wid: &ObjectId) {
        if let Some(focused) = self.workspaces.focus_app_with_window(wid) {
            self.set_keyboard_focus_on_surface(&focused);
        }
    }

    /// The fullscreen self-managing X11 game (Globally-Active / No-Input —
    /// Proton/Unity titles such as Cuphead) that is currently ON SCREEN, if
    /// any: fullscreen *and* on the workspace its output is displaying.
    ///
    /// These clients freeze or quit when the compositor takes focus or
    /// `_NET_ACTIVE_WINDOW` away from them, so Otto pins both to them while
    /// they are fullscreen. That pin has to end at the edge of their own
    /// workspace — a game parked on a workspace you scrolled away from would
    /// otherwise keep swallowing the keyboard of the desktop you are using.
    #[cfg(feature = "xwayland")]
    fn visible_fullscreen_x11_game(&self) -> Option<ObjectId> {
        self.workspaces
            .windows_map
            .values()
            .find(|w| {
                w.is_fullscreen()
                    && w.x11_self_manages_focus()
                    && self.workspaces.is_window_on_visible_workspace(w)
            })
            .map(|w| w.id())
    }

    /// Focus the top (non-minimised) window of the given workspace, or clear
    /// keyboard focus when the workspace is empty.  Used by every code-path that
    /// lands on a workspace (gesture swipe, selector click, expose close, …).
    pub fn focus_top_window_or_clear(&mut self, workspace_index: usize) {
        // While a self-managing X11 game (Cuphead) is fullscreen AND VISIBLE,
        // keep keyboard focus ON IT. Moving focus to another window — or
        // clearing it to None on an empty workspace — makes XWayland send the
        // game an X11 `FocusOut`, and Unity games with "Run In Background =
        // false" PAUSE rendering on FocusOut. Holding focus on the game means
        // it never sees FocusOut while you are on its workspace. Once its
        // workspace scrolls away the stickiness is dropped: the desktop you
        // ARE looking at owns the keyboard.
        #[cfg(feature = "xwayland")]
        if self.visible_fullscreen_x11_game().is_some() {
            return;
        }
        // Read the focused output's space, not the primary output's — each
        // output has its own workspace stack.
        let top = self
            .workspaces
            .focused_output_workspaces()
            .and_then(|ows| ows.spaces.get(workspace_index))
            .and_then(|space| {
                space.elements().rev().find_map(|e| {
                    // A window whose client has gone can still be in the
                    // space: this runs from the toplevel destructor, and an
                    // exiting client is torn down before its objects are.
                    // Focusing one sends wl_keyboard.enter into a client the
                    // backend can no longer resolve, which aborts.
                    if !can_take_focus(e) {
                        return None;
                    }
                    let id = e.id();
                    if let Some(w) = self.workspaces.windows_map.get(&id) {
                        if w.is_minimised() {
                            return None;
                        }
                    }
                    Some(id)
                })
            });
        if let Some(top_wid) = top {
            self.set_keyboard_focus_on_surface(&top_wid);
        } else {
            self.clear_keyboard_focus();
        }
    }

    /// Hand focus to the next window after the focused one is closed.
    ///
    /// Called from the window-destroyed paths (xdg + XWayland): the closed
    /// window is already unmapped, so the top of the focused output's current
    /// workspace is the window that should become active — activated state,
    /// window-view shadow and keyboard focus all follow.
    pub fn focus_next_window_after_close(&mut self) {
        if self.is_session_locked() {
            return;
        }
        let index = self
            .workspaces
            .focused_output_workspaces()
            .map(|ows| ows.current_workspace)
            .unwrap_or_else(|| self.workspaces.get_current_workspace_index());
        self.focus_top_window_or_clear(index);
        self.workspaces.update_workspace_model();
    }

    pub fn set_current_workspace_index(&mut self, index: usize) {
        // Use the focused output from the model cache — safe to call from button handlers
        // (avoids re-acquiring the pointer lock, which would deadlock inside a Smithay handler).
        let target_output = self.workspaces.focused_output().cloned();
        if let Some(output) = target_output {
            self.workspaces
                .set_workspace_for_output(&output, index, None);
        } else {
            self.workspaces.set_current_workspace_index(index, None);
        }
        // Focus the top window of the new workspace, or clear focus if empty
        self.focus_top_window_or_clear(index);
        self.announce_workspace_focus();
    }

    pub fn close_expose_show_all_and_focus_top(&mut self) {
        self.close_expose_onto(ExposeExit::HoveredOrTop);
    }

    /// Activate a window because a client asked: xdg-activation, or
    /// `activate` on a foreign toplevel handle. Both need a recent user
    /// action behind them (a fresh serial, a press, a launcher or bar
    /// click), so the user is going to that window: an open exposé closes
    /// onto it with its usual animation, as a click on its preview would.
    pub fn activate_window_on_request(&mut self, wid: &ObjectId) {
        if self.workspaces.get_show_all() {
            self.close_expose_onto(ExposeExit::Window(wid.clone()));
        } else {
            self.activate_window(wid);
        }
    }

    /// A layer surface that takes the keyboard exclusively (a launcher, a
    /// picker) is getting it: an open exposé closes, with its usual
    /// animation, so the surface shows over the desktop rather than under
    /// exposé, where the overlay layers are faded out. The keyboard is left
    /// for the caller to hand to the surface.
    pub fn close_expose_for_modal_layer(&mut self) {
        if self.workspaces.get_show_all() {
            self.close_expose_onto(ExposeExit::KeepFocus);
        }
    }

    /// Close exposé, then put the keyboard where `exit` says.
    fn close_expose_onto(&mut self, exit: ExposeExit) {
        tracing::debug!(?exit, "close_expose_onto");
        let was_open = self.workspaces.get_show_all();
        tracing::debug!("close_expose_onto: was_open={}", was_open);
        // Read hovered window BEFORE expose_set_visible(false) clears the selection.
        let hovered = if was_open {
            let workspace_index = self.workspaces.get_current_workspace_index();
            let h = self
                .workspaces
                .get_workspace_at(workspace_index)
                .and_then(|wv| wv.window_selector_view.get_selected_window_id());
            tracing::debug!("close_expose_show_all_and_focus_top: hovered={:?}", h);
            h
        } else {
            None
        };
        self.workspaces.expose_set_visible(false);
        if was_open {
            let workspace_index = self.workspaces.get_current_workspace_index();
            self.workspaces
                .apply_window_selector_order_to_workspace(workspace_index);
            let target = match exit {
                ExposeExit::HoveredOrTop => hovered,
                ExposeExit::Window(wid) => Some(wid),
                ExposeExit::KeepFocus => {
                    self.sync_dock_active_after_expose(workspace_index);
                    return;
                }
            };
            if let Some(wid) = target {
                tracing::debug!("close_expose_onto: focused={:?}", wid);
                self.activate_window(&wid);
            } else {
                tracing::debug!("close_expose_onto: no hover, focusing current workspace top");
                self.focus_top_window_or_clear(workspace_index);
                self.sync_dock_active_after_expose(workspace_index);
            }
        }
    }

    /// expose_set_visible animates the dock position but never updates dock.active.
    /// When a window is clicked, focus_app_with_window → set_current_workspace_index
    /// → dock.show()/hide() fixes this. For the paths that focus no window we must
    /// sync the active flag here so the dock becomes interactive after expose closes.
    fn sync_dock_active_after_expose(&mut self, workspace_index: usize) {
        if !self.workspaces.dock.is_autohide_enabled() {
            let is_fullscreen = self
                .workspaces
                .get_workspace_at(workspace_index)
                .map(|w| w.get_fullscreen_mode())
                .unwrap_or(false);
            self.workspaces.dock.set_active_flag(!is_fullscreen);
        }
    }

    pub fn expose_end_with_velocity_and_focus_top(&mut self, raw_velocity: f32) {
        tracing::debug!(
            "expose_end_with_velocity_and_focus_top: velocity={}",
            raw_velocity
        );
        let was_open = self.workspaces.get_show_all();
        // Read hovered window BEFORE expose_end_with_velocity clears the selection.
        let hovered = if was_open {
            let workspace_index = self.workspaces.get_current_workspace_index();
            let h = self
                .workspaces
                .get_workspace_at(workspace_index)
                .and_then(|wv| {
                    // The close gesture clears the selection before we get here,
                    // so fall back to the snapshot taken at gesture start.
                    wv.window_selector_view
                        .get_selected_window_id()
                        .or_else(|| wv.window_selector_view.take_pre_close_hovered())
                });
            tracing::debug!("expose_end_with_velocity_and_focus_top: hovered={:?}", h);
            h
        } else {
            None
        };
        self.workspaces.expose_end_with_velocity(raw_velocity);
        let is_open_after = self.workspaces.get_show_all();
        tracing::debug!(
            "expose_end_with_velocity_and_focus_top: was_open={} is_open_after={}",
            was_open,
            is_open_after
        );
        // An opening swipe that is undone ends closed too, and its start
        // already took the keyboard (`enter_expose_focus`) while `show_all`
        // was still false — so hand focus back whenever exposé ends up shut,
        // not only when it was open before.
        if !is_open_after {
            let workspace_index = self.workspaces.get_current_workspace_index();
            if was_open {
                self.workspaces
                    .apply_window_selector_order_to_workspace(workspace_index);
            }
            if let Some(wid) = hovered {
                tracing::debug!("expose_end_with_velocity_and_focus_top: focused={:?}", wid);
                self.activate_window(&wid);
            } else {
                tracing::debug!(
                    "expose_end_with_velocity_and_focus_top: no hover, focusing current workspace top"
                );
                self.focus_top_window_or_clear(workspace_index);
            }
        }
    }

    pub fn set_keyboard_focus_on_surface(&mut self, wid: &ObjectId) {
        let window = self.workspaces.get_window_for_surface(wid).cloned();
        if let Some(window) = window {
            self.set_keyboard_focus_on_window(&window);
        }
    }

    /// Centralized keyboard focus change: deactivates old window, activates new one,
    /// sends xdg configure and foreign-toplevel state for both.
    pub fn set_keyboard_focus_on_window(&mut self, window: &crate::shell::WindowElement) {
        // Nothing may be sent to a surface whose client has gone: wayland-backend
        // resolves the client id first and aborts the compositor on a dead one.
        if !can_take_focus(window) {
            return;
        }

        // While a self-managing X11 game (Cuphead) is fullscreen on the VISIBLE
        // workspace, never move focus to a DIFFERENT window (pointer, dock,
        // self-activation by Steam Big Picture, …). XWayland would send the
        // game an X11 `FocusOut` and Unity ("Run In Background = false") pauses
        // rendering on it. Focusing the game itself is allowed (target ==
        // game), and so is focusing anything at all once the game's workspace
        // is no longer the one on screen.
        #[cfg(feature = "xwayland")]
        if self
            .visible_fullscreen_x11_game()
            .is_some_and(|game_id| game_id != window.id())
        {
            return;
        }

        // Cross-workspace navigation (app switcher, cycle-windows) needs to know
        // which window of an app was used last; per-workspace stacking cannot say.
        self.workspaces.note_window_focused(&window.id());

        // Directional focus, moves and resizes act relative to the focused
        // leaf, so a focus change that lands on a tile updates the tree too.
        self.tiling_note_focus(&window.id());

        let keyboard = self.seat.get_keyboard().unwrap();
        let serial = SERIAL_COUNTER.next_serial();

        // Deactivate the previously focused window
        if let Some(crate::focus::KeyboardFocusTarget::Window(old_window)) =
            keyboard.current_focus()
        {
            if old_window.wl_surface() != window.wl_surface() {
                old_window.set_activate(false);
                if let Some(view) = self.workspaces.get_window_view(&old_window.id()) {
                    view.set_active(false);
                }
                if let Some(toplevel) = old_window.toplevel() {
                    toplevel.send_configure();
                }
                let old_id = old_window.id();
                self.send_foreign_toplevel_state(&old_id, false);
            }
        }

        // Activate the new window and send configure
        window.set_activate(true);
        if let Some(view) = self.workspaces.get_window_view(&window.id()) {
            view.set_active(true);
        }
        if let Some(toplevel) = window.toplevel() {
            toplevel.send_configure();
        }
        let wid = window.id();
        self.send_foreign_toplevel_state(&wid, true);

        // Always give the window the seat keyboard focus, so its keys are routed.
        // The ICCCM input model is honoured one level down, in
        // `KeyboardFocusTarget`'s `KeyboardTarget` impl (src/focus.rs): for
        // self-managing X11 clients (Globally-Active / No-Input) we deliver the
        // wl_keyboard events straight to the underlying wl_surface and SKIP the X11
        // focus protocol (set_input_focus / WM_TAKE_FOCUS). Forcing that protocol
        // stalls the render loop of Globally-Active Proton/Unity games (e.g.
        // Cuphead) — but they still need to receive keys, hence focus-but-no-X11-
        // state. set_activate above sets _NET_WM_STATE_FOCUSED and the call below
        // sets _NET_ACTIVE_WINDOW, which is what they actually poll for.
        keyboard.set_focus(self, Some(window.clone().into()), serial);
        self.set_x11_active_window(window);

        // The app switcher is ordered by focus recency, and `note_window_focused`
        // above only moved the history — nothing rebuilds the model off it on its
        // own, so without this the switcher keeps the order it had before the
        // focus change.
        self.workspaces.update_workspace_model();

        // Tell the bus, so a status bar or a script following `window` events
        // sees the same focus change a keybinding does
        // (docs/developer/shell-dbus-api.md).
        self.announce_window_focus();
    }

    /// Publish the focused window on `org.otto.Shell1` as i3's `window` event.
    ///
    /// Only the focused window's own node is built, not the whole tree: focus
    /// changes with every click and every alt-tab step, and walking every
    /// workspace on every output to answer one of them would be a cost the
    /// desktop pays whether or not anything is listening.
    pub(crate) fn announce_window_focus(&self) {
        let container = self
            .focused_container_node()
            .unwrap_or(serde_json::Value::Null);
        crate::shell_service::announce_window_focus(container);
    }

    /// Publish something about the focused window other than focus moving to
    /// it, as an i3 `window` event with the given `change`.
    pub(crate) fn announce_window_change(&self, change: &str) {
        let container = self
            .focused_container_node()
            .unwrap_or(serde_json::Value::Null);
        crate::shell_service::announce_window_event(change, container);
    }

    /// Publish the current workspace on `org.otto.Shell1` as i3's `workspace`
    /// event.
    pub(crate) fn announce_workspace_focus(&self) {
        let workspaces = self.workspaces_json();
        let current = workspaces
            .as_array()
            .and_then(|list| {
                list.iter()
                    .find(|entry| entry["focused"] == serde_json::Value::Bool(true))
            })
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        crate::shell_service::announce_workspace_focus(current);
    }

    /// Mirror keyboard focus to the X11 world by setting `_NET_ACTIVE_WINDOW`.
    ///
    /// XWayland clients with a Globally Active input model (e.g. Unity games via
    /// Proton, which set `input=False` and list `WM_TAKE_FOCUS`) block their
    /// render loop until they observe activation. `WM_TAKE_FOCUS` + `_NET_WM_STATE_FOCUSED`
    /// alone are not enough — they also poll `_NET_ACTIVE_WINDOW` on the root window.
    /// Without this the window stays black with no frames (the Cuphead startup deadlock).
    pub fn set_x11_active_window(&mut self, window: &crate::shell::WindowElement) {
        #[cfg(feature = "xwayland")]
        use smithay::desktop::WindowSurface;

        // Never hand `_NET_ACTIVE_WINDOW` to another window while a self-managing
        // X11 game is fullscreen on the visible workspace. Unity/Proton games
        // (Cuphead) QUIT when they lose active-window status while fullscreen —
        // losing it to Steam Big Picture on a focus flap makes Cuphead tear down
        // its X11 window (observed: unmap + ReparentWindow BadWindow). Once the
        // game's workspace is scrolled away the user has deliberately left it,
        // and the window they switched to must become the active one.
        #[cfg(feature = "xwayland")]
        if self
            .visible_fullscreen_x11_game()
            .is_some_and(|game_id| game_id != window.id())
        {
            return;
        }

        #[cfg(feature = "xwayland")]
        {
            let WindowSurface::X11(surface) = window.underlying_surface() else {
                return;
            };
            let window_id = surface.window_id();
            if let Some(xwm) = self.xwm.as_mut() {
                if let Err(err) = xwm.set_active_window(window_id) {
                    tracing::warn!(?err, "failed to set _NET_ACTIVE_WINDOW for X11 window");
                }
            }
        }
        #[cfg(not(feature = "xwayland"))]
        let _ = window;
    }

    /// Entering Show All: the keyboard belongs to expose, not to whatever
    /// window happened to be in front.
    ///
    /// Two things depend on this. Keys pressed while the previews are up no
    /// longer leak into the window underneath them, which is what a modal
    /// overview is supposed to mean. And clients hear about it: `wl_keyboard`
    /// `leave` is the only signal a client gets that expose opened, which is
    /// how apps take down transient chrome of their own — `dismiss_all_popups`
    /// reaches popups, but nothing else. Focus comes back on the way out, in
    /// `close_expose_show_all_and_focus_top` and its gesture twin.
    ///
    /// A side canvas item keeps the keyboard: the canvas is part of exposé
    /// (see [`Self::canvas_enter_expose`]), which itself keeps only Escape.
    pub fn enter_expose_focus(&mut self) {
        if self.canvas_item_has_keyboard() {
            return;
        }
        self.clear_keyboard_focus();
    }

    pub fn clear_keyboard_focus(&mut self) {
        if let Some(keyboard) = self.seat.get_keyboard() {
            let serial = SERIAL_COUNTER.next_serial();

            // Deactivate the currently focused window when clearing focus
            if let Some(crate::focus::KeyboardFocusTarget::Window(old_window)) =
                keyboard.current_focus()
            {
                old_window.set_activate(false);
                // Update shadow for deactivated window
                if let Some(view) = self.workspaces.get_window_view(&old_window.id()) {
                    view.set_active(false);
                }
                if let Some(toplevel) = old_window.toplevel() {
                    toplevel.send_configure();
                }
                let old_id = old_window.id();
                self.send_foreign_toplevel_state(&old_id, false);
            }

            keyboard.set_focus(self, None, serial);
        }
        // Smithay does not call `focus_changed` for no focus.
        self.reset_accent_hold();
        // No window has focus now (an empty workspace, the last window
        // closing): say so, or a bar following `window` events keeps showing
        // the window that had it.
        self.announce_window_focus();
    }
}

/// Whether a window can still be given the keyboard focus.
///
/// `IsAlive` alone is not enough. A client is destroyed before the objects it
/// owns, so during `wl_client_destroy` a toplevel still reports itself alive
/// while the backend can no longer resolve its client id — and every send on
/// it aborts the process from inside a destructor that must not unwind.
/// Asking the surface for its client is the check that covers both.
fn can_take_focus(window: &crate::shell::WindowElement) -> bool {
    window.alive()
        && window
            .wl_surface()
            .is_some_and(|surface| surface.client().is_some())
}
