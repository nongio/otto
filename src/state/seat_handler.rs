use smithay::{
    backend::input::TabletToolDescriptor,
    desktop::{find_popup_root_surface, space::SpaceElement, PopupManager},
    input::{pointer::CursorImageStatus, tablet::TabletSeatHandler, SeatHandler, SeatState},
    reexports::wayland_server::{protocol::wl_surface::WlSurface, Resource},
    wayland::{
        seat::WaylandFocus,
        selection::{data_device::set_data_device_focus, primary_selection::set_primary_focus},
    },
};

use crate::focus::{KeyboardFocusTarget, PointerFocusTarget};

use super::{Backend, Otto};

/// Live toggle for the cursor trace (`debug-hooks` builds): `touch` this path
/// to start logging what each client asks the pointer to look like, remove it
/// to stop.
const CURSOR_TRACE_TOGGLE: &str = "/tmp/otto-cursordbg";

impl<BackendData: Backend> Otto<BackendData> {
    /// Record where a cursor came from, which is the thing a screenshot cannot
    /// tell you: a client either names a shape and lets Otto draw it, or hands
    /// over a bitmap of its own. Only the first is Otto's to get right, so a
    /// pointer that looks wrong over one window and right over every other is
    /// not diagnosable without knowing which of the two it is.
    fn log_cursor_image(&self, image: &CursorImageStatus) {
        if !crate::debug_hooks::toggle(CURSOR_TRACE_TOGGLE) {
            return;
        }

        let scale = self
            .workspaces
            .outputs()
            .next()
            .map(|o| o.current_scale().integer_scale())
            .unwrap_or(1);

        match image {
            CursorImageStatus::Hidden => {
                tracing::info!(target: "otto::cursordbg", "hidden");
            }
            CursorImageStatus::Named(icon) => {
                let drawn = self
                    .cursor_manager
                    .get_cursor_with_name(*icon, scale)
                    .map(|cursor| {
                        let (_, image) = cursor.frame(0);
                        format!("{}x{}", image.width, image.height)
                    })
                    .unwrap_or_else(|| "unresolved".to_string());
                tracing::info!(
                    target: "otto::cursordbg",
                    "named {} -> {drawn} (scale {scale}, Otto draws it)",
                    icon.name(),
                );
            }
            CursorImageStatus::Surface(surface) => {
                use smithay::backend::renderer::utils::with_renderer_surface_state;
                use smithay::wayland::compositor::with_states;

                let buffer_scale = with_states(surface, |states| {
                    states
                        .cached_state
                        .get::<smithay::wayland::compositor::SurfaceAttributes>()
                        .current()
                        .buffer_scale
                });
                // Logical size: what the buffer covers on screen once its own
                // scale is applied. Compare it against `cursor_size` — a client
                // bitmap half the configured size is the client's own doing.
                let logical = with_renderer_surface_state(surface, |state| state.buffer_size())
                    .flatten()
                    .map(|d| format!("{}x{}", d.w, d.h))
                    .unwrap_or_else(|| "?".to_string());
                let configured = crate::config::Config::with(|c| c.cursor_size);
                tracing::info!(
                    target: "otto::cursordbg",
                    "surface {logical} logical, buffer_scale {buffer_scale} (client drew it; cursor_size is {configured}, output scale {scale})",
                );
            }
        }
    }
}

impl<BackendData: Backend> SeatHandler for Otto<BackendData> {
    type KeyboardFocus = KeyboardFocusTarget<BackendData>;
    type PointerFocus = PointerFocusTarget<BackendData>;
    type TouchFocus = PointerFocusTarget<BackendData>;

    fn seat_state(&mut self) -> &mut SeatState<Otto<BackendData>> {
        &mut self.seat_state
    }

    fn focus_changed(
        &mut self,
        seat: &smithay::input::Seat<Self>,
        target: Option<&KeyboardFocusTarget<BackendData>>,
    ) {
        let dh = &self.display_handle;

        let wl_surface = target.and_then(WaylandFocus::wl_surface);

        let focus = wl_surface.as_ref().and_then(|s| dh.get_client(s.id()).ok());
        set_data_device_focus(dh, seat, focus.clone());
        set_primary_focus(dh, seat, focus);

        // An accent row picks into the window it came up over, never the
        // one taking the focus. Smithay only calls this on a real change.
        self.reset_accent_hold();

        self.update_toplevel_activation(target);
    }

    fn cursor_image(&mut self, _seat: &smithay::input::Seat<Self>, image: CursorImageStatus) {
        self.log_cursor_image(&image);
        *self.cursor_status.lock().unwrap() = image.clone();
        self.cursor_manager.set_cursor_image(image);
    }
    fn led_state_changed(
        &mut self,
        _seat: &smithay::input::Seat<Self>,
        led_state: smithay::input::keyboard::LedState,
    ) {
        let leds = self.keyboard_leds(led_state);
        self.backend_data.update_keyboard_leds(leds);
    }
}

impl<BackendData: Backend> Otto<BackendData> {
    /// The surface of the window the keyboard focus belongs to, which is not
    /// the same as the surface holding the focus.
    ///
    /// A popup is chrome the focused window put up — a menu, a tooltip — so
    /// the window behind it is still the focused window. A layer surface with
    /// a menu open is the same: an otto-bar menu takes the keyboard for its
    /// arrow keys, not the focus of the window it is about, so the last
    /// focused window keeps it. Anything else with the keyboard (a layer
    /// surface such as the launcher, the lock screen, Otto's own views) means
    /// no window has it.
    ///
    /// Everything that draws a window differently when it is focused must
    /// agree on this, or a window dims itself the moment a menu opens.
    pub fn focused_window_surface(
        &self,
        target: Option<&KeyboardFocusTarget<BackendData>>,
    ) -> Option<WlSurface> {
        match target {
            Some(KeyboardFocusTarget::Window(window)) => {
                window.wl_surface().map(|surface| surface.into_owned())
            }
            Some(KeyboardFocusTarget::Popup(popup)) => find_popup_root_surface(popup).ok(),
            Some(KeyboardFocusTarget::LayerSurface(layer))
                if PopupManager::popups_for_surface(layer.wl_surface())
                    .next()
                    .is_some() =>
            {
                let id = self.workspaces.last_focused_window()?;
                self.workspaces
                    .get_window_for_surface(&id)?
                    .wl_surface()
                    .map(|surface| surface.into_owned())
            }
            _ => None,
        }
    }

    /// Keep every toplevel's `activated` state in step with the keyboard.
    ///
    /// Clients draw themselves differently when they lose the focus — a
    /// grayed-out title and traffic lights, and no blurred backdrop, in the
    /// otto-kit apps — so the state has to reach the windows being deactivated
    /// as much as the one taking the focus. Raising a window only settles
    /// activation within its own space, which leaves a window on another
    /// workspace or another output believing it is still the focused one.
    fn update_toplevel_activation(&self, target: Option<&KeyboardFocusTarget<BackendData>>) {
        let focused = self.focused_window_surface(target);

        for window in self.workspaces.spaces_elements() {
            let active = match (&focused, window.wl_surface()) {
                (Some(focused), Some(surface)) => *surface == *focused,
                _ => false,
            };
            SpaceElement::set_activate(window, active);
            if let Some(toplevel) = window.toplevel() {
                toplevel.send_pending_configure();
            }
            // Otto's own chrome for the window follows the same change, here
            // rather than on the window's next commit: every `set_focus` lands
            // in this handler, while only some callers go through
            // `set_keyboard_focus_on_window`, and a window need not commit.
            if let Some(view) = self.workspaces.get_window_view(&window.id()) {
                view.set_active(active);
            }
        }
    }
}

impl<BackendData: Backend> TabletSeatHandler for Otto<BackendData> {
    type ToolFocus = PointerFocusTarget<BackendData>;

    fn tablet_tool_image(&mut self, _tool: &TabletToolDescriptor, image: CursorImageStatus) {
        let mut cursor_status = self.cursor_status.lock().unwrap();
        *cursor_status = image.clone();
        self.cursor_manager.set_cursor_image(image);
    }
}
