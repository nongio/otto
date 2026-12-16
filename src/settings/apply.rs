//! Reconciling the running compositor with a changed configuration.
//!
//! Every setting the schema marks `live` passes through here, and must
//! genuinely take effect. Some need work — a view rebuilt, a device
//! reconfigured, a keymap pushed — and some need none at all, because the code
//! that acts on them reads the live configuration at the moment it acts. Both
//! are listed below: a setting with no work to do still gets an arm, so that
//! "nothing to do" is a decision recorded next to the reason rather than an
//! omission, and only a setting that a running session truly cannot follow is
//! left `restart`.

use smithay::input::keyboard::XkbConfig;

use crate::config::Config;
use crate::state::{Backend, Otto};

/// Whether `apply_live` knows how to apply this identifier.
///
/// The schema and this module have to agree exactly — a `live` setting with no
/// apply path is the dishonesty the spec forbids — and the test below holds
/// them together.
pub fn is_applied_live(id: &str) -> bool {
    matches!(
        id,
        "dock.size"
            | "dock.position"
            | "dock.autohide"
            | "dock.magnification"
            | "dock.genie_scale"
            | "dock.genie_span"
            | "dock.colorize_icons"
            | "dock.colorize_color"
            | "dock.colorize_intensity"
            | "appswitcher.colorize_icons"
            | "appswitcher.follow_cursor"
            | "keyboard_repeat_delay"
            | "keyboard_repeat_rate"
            | "audio.sound_enabled"
            | "audio.sound_theme"
            | "power_management.manage_lid_switch"
            | "power_management.on_lid_close"
            | "power_management.on_power_button"
            | "power_management.sleep"
            | "power_management.hibernate_delay"
            | "lock.locker_command"
            | "lock.locker_args"
            | "power_management.ac.lock"
            | "power_management.ac.screen_off"
            | "power_management.ac.sleep"
            | "power_management.battery.lock"
            | "power_management.battery.screen_off"
            | "power_management.battery.sleep"
            | "lock.on_suspend"
            | "accent_color"
            | "background_image"
            | "background_color"
            | "background_mode"
            | "background_position_x"
            | "background_position_y"
            | "background_zoom"
            | "theme_scheme"
            | "rounded_corners"
            | "frosting"
            | "window_controls_side"
            | "show_maximize_button"
            | "tiling.decoration"
            | "tiling.inner_gap"
            | "tiling.outer_gap"
            | "tiling.smart_gaps"
            | "tiling.resize_step"
            | "tiling.layout_duration"
            | "tiling.layout_bounce"
            | "tiling.mode_duration"
            | "tiling.mode_bounce"
            | "cursor_theme"
            | "cursor_size"
            | "icon_theme"
            | "input.show_layout_in_bar"
            | "input.press_and_hold_accents"
            | "input.caps_lock_dictation"
            | "desk.enabled"
            | "canvas.width"
            | "canvas.show_in_expose"
            | "desktop.widget"
            | "topbar.show_app_menu"
            | "topbar.show_clock"
            | "topbar.show_network"
            | "topbar.show_sound"
            | "topbar.show_notifications"
            | "topbar.clock_format"
            | "notifications.do_not_disturb"
            | "search.folders"
            | "search.skip_code_repositories"
            | "search.index_removable_drives"
    ) || is_input_id(id)
}

/// Whether `id` is one of the libinput/pointer settings applied by
/// reconfiguring the connected devices.
fn is_input_id(id: &str) -> bool {
    matches!(
        id,
        "input.tap_enabled"
            | "input.tap_drag_enabled"
            | "input.tap_drag_lock_enabled"
            | "input.touchpad_click_method"
            | "input.touchpad_dwt_enabled"
            | "input.touchpad_natural_scroll_enabled"
            | "input.touchpad_left_handed"
            | "input.touchpad_middle_emulation_enabled"
            | "input.pointer_accel_speed"
            | "input.pointer_accel_profile"
            | "input.scroll_speed"
            | "input.xkb_layout"
            | "input.xkb_variant"
            | "input.xkb_options"
    )
}

/// Whether `id` is one of the XKB settings applied by rebuilding the seat's
/// keymap. These reach the keyboard rather than the pointer devices, so they
/// take a different path out of [`apply_live`] to the rest of `input.*`.
fn is_xkb_id(id: &str) -> bool {
    matches!(
        id,
        "input.xkb_layout" | "input.xkb_variant" | "input.xkb_options"
    )
}

/// Bring the running system in line with the current configuration for `id`.
///
/// The new value is read from the live configuration rather than passed in, so
/// this is the same operation whether the change came from the bus, from a dock
/// interaction, or from a file reload.
pub fn apply_live<B: Backend + 'static>(state: &mut Otto<B>, id: &str) -> Result<(), String> {
    match id {
        // `render_dock` rebuilds the icon strip from the live configuration —
        // slot sizes, the icon colour filter — and then re-applies
        // magnification at the pointer's current position, which is where the
        // genie values are read. So every dock setting that only changes how
        // the strip is drawn lands with the same call.
        "dock.size" | "dock.genie_scale" | "dock.genie_span" => {
            state.workspaces.dock.render_dock();
            Ok(())
        }
        // The tint belongs to the icons rather than to the dock: the app
        // switcher mirrors the same sources and applies the same filter, so
        // both have to be redrawn. Neither reads the tint from view state, so
        // the switcher needs a forced render rather than a state update.
        "dock.colorize_icons" | "dock.colorize_color" | "dock.colorize_intensity" => {
            state.workspaces.dock.render_dock();
            state.workspaces.app_switcher.rerender();
            Ok(())
        }
        // Whether the switcher joins in that tint. The dock is unaffected —
        // its own icons, and its drag ghost, follow `dock.colorize_icons` —
        // so only the switcher has to be redrawn.
        "appswitcher.colorize_icons" => {
            state.workspaces.app_switcher.rerender();
            Ok(())
        }
        "dock.position" => {
            state.workspaces.dock.apply_dock_position();
            Ok(())
        }
        "dock.autohide" => {
            let dock = state.workspaces.dock.clone();
            dock.apply_autohide();
            Ok(())
        }
        "dock.magnification" => {
            state.workspaces.dock.apply_magnification();
            Ok(())
        }
        // The accent is read inside render functions rather than held in view
        // state, so the views have to be re-rendered rather than updated: an
        // unchanged state hash would make `update_state` a no-op. Publishing
        // comes first — the render functions read the store, not the config.
        "accent_color" => {
            crate::theme::publish_accent();
            state.workspaces.rerender_accent_colored_views();
            Ok(())
        }
        // The background settings are read together by `reload_background`:
        // each is part of what a wallpaper frame is — the colour is also the
        // gradient behind a wallpaper that is absent or unreadable — so
        // changing any one is the same reconciliation.
        "background_image"
        | "background_color"
        | "background_mode"
        | "background_position_x"
        | "background_position_y"
        | "background_zoom" => state.workspaces.reload_background(),
        // Light against dark changes the palette every render function reads,
        // so all of Otto's own chrome is repainted. The accent is republished
        // first: it is usually a palette *name*, and the colour that name
        // stands for is different under the other scheme.
        //
        // Client applications hear about it from the Settings portal, which
        // relays Otto's `Changed` signal as `color-scheme`; the environment is
        // updated too, so a process started after this point agrees with the
        // ones already running even where no portal is answering.
        "theme_scheme" => {
            crate::export_color_scheme();
            // libadwaita reads it from GSettings, not the portal.
            crate::gnome_interface::sync_color_scheme();
            crate::theme::publish_accent();
            state.workspaces.rerender_chrome();
            state.refresh_window_decorations();
            Ok(())
        }
        // Corner rounding is read through `otto_kit::corners` by every draw
        // routine, in this process and in the ones drawing the bar and their
        // own titlebars. Publishing updates this process and the session
        // environment; the portal's `org.otto.desktop` namespace is what
        // carries it to the windows already on screen.
        "rounded_corners" => {
            crate::export_rounded_corners();
            state.workspaces.rerender_chrome();
            state.refresh_window_decorations();
            Ok(())
        }
        // Frosting travels like the corners: the dock and the desktop's own
        // panels read it while they draw, the bar and the launcher hear it
        // from the portal and ask the compositor for their material again.
        "frosting" => {
            crate::export_frosting();
            state.workspaces.rerender_chrome();
            state.refresh_window_decorations();
            Ok(())
        }
        // Both travel the same way, and both are read while a titlebar is
        // drawn rather than being held in its model — so only the bars have to
        // be rebuilt, not the rest of the chrome.
        "window_controls_side" => {
            crate::export_window_controls_side();
            state.refresh_window_decorations();
            Ok(())
        }
        // A tile's bar height is part of what its client is configured with,
        // so this is a geometry change as much as an appearance one: every
        // tiling workspace is laid out again, and the value goes out to the
        // apps that draw their own bars the way the controls side does.
        "tiling.decoration" => {
            crate::export_tiling_decoration();
            state.refresh_tiling_decorations();
            state.refresh_window_decorations();
            Ok(())
        }
        // The gaps are geometry: every tile's rectangle is resolved from them,
        // so each tiling workspace is laid out again and its clients are
        // reconfigured. Forced, because a gap change can leave a lone tile's
        // cell exactly where it was while the smart-gap rule changes what is
        // inside it.
        //
        // These sliders are the session default, which is what `gaps <n> all`
        // sets — so they do what that command does, overrides and all. A
        // workspace given its own gaps by `gaps <n>` would otherwise go on
        // ignoring the slider, and on that workspace the setting would be
        // dead in the hand while it looked live in the pane.
        "tiling.inner_gap" | "tiling.outer_gap" => {
            state.clear_workspace_gap_overrides();
            state.relayout_tiling_workspaces();
            Ok(())
        }
        // `smart_gaps` is read through `TilingConfig::gaps` every time a
        // workspace resolves its tree, but the workspaces already on screen
        // were resolved with the old value, so they are laid out again too.
        "tiling.smart_gaps" => {
            state.relayout_tiling_workspaces();
            Ok(())
        }
        // Read from the live configuration at the moment they are used: the
        // step when a resize command runs (`TilingConfig::step`), each spring
        // when `relayout_workspace` picks its transition. The next keystroke
        // already uses the new value, so there is nothing to reconcile.
        "tiling.resize_step"
        | "tiling.layout_duration"
        | "tiling.layout_bounce"
        | "tiling.mode_duration"
        | "tiling.mode_bounce" => Ok(()),
        "show_maximize_button" => {
            crate::export_maximize_button();
            state.refresh_window_decorations();
            Ok(())
        }
        // The pointer's own theme and size. `reload` drops the loaded theme
        // and every cursor resolved from it; the texture cache is keyed by
        // icon and scale rather than by theme, so it has to go as well or the
        // old bitmaps are re-uploaded for the new names.
        "cursor_theme" | "cursor_size" => {
            let (theme, size) = Config::with(|c| (c.cursor_theme.clone(), c.cursor_size));
            state
                .cursor_manager
                .reload(&theme, size.clamp(1, 255) as u8);
            state.cursor_texture_cache.clear();
            // X11 clients draw their own pointer from XSETTINGS, so the new
            // theme and size have to be republished or XWayland keeps the old
            // one (see `Otto::apply_xwayland_xsettings`).
            #[cfg(feature = "xwayland")]
            state.apply_xwayland_xsettings();
            // Nothing else invalidates on a pointer that is not moving.
            state.backend_data.request_redraw();
            Ok(())
        }
        // Icons are decoded once and kept, so the theme reaches nothing until
        // the caches are dropped and the dock's applications are looked up
        // again. Chrome icons (the workspace selector's) come out of the same
        // otto-kit cache, so they are repainted here too; the app switcher
        // resolves its applications when it is next opened.
        "icon_theme" => {
            state.workspaces.dock.reload_icons();
            state.workspaces.rerender_chrome();
            Ok(())
        }
        // Read from the live configuration each time the switcher is shown
        // (`Workspaces::app_switcher_output_for`), so the next Alt-Tab already
        // uses the new value.
        "appswitcher.follow_cursor" => Ok(()),
        // Otto's own scroll handling multiplies by the live configuration on
        // every axis event (`input::pointer`), so there is nothing to push
        // anywhere — the next scroll already uses the new value.
        "input.scroll_speed" => Ok(()),
        // Caps Lock is matched against the live configuration on every press
        // (`input::dictation_key`); its light and any capitals left locked
        // are brought in line now.
        "input.caps_lock_dictation" => {
            state.caps_lock_dictation_changed();
            Ok(())
        }
        // The keymap belongs to the seat, not to the devices, and replacing it
        // sends the new one to every client that has the keyboard focus — so
        // the layout changes under the running applications rather than at the
        // next login. The three settings are one keymap, so any of them
        // rebuilds it from the whole live configuration.
        //
        // `input.mac_style_modifiers` and the `altwin:ctrl_win` fallback are
        // read from the configuration on each shortcut match, so the modifier
        // behaviour follows the new options with nothing else pushed.
        id if is_xkb_id(id) => {
            let Some(keyboard) = state.seat.get_keyboard() else {
                return Err("the seat has no keyboard".to_string());
            };
            let (layout, variant, options) = Config::with(|c| {
                (
                    c.input.xkb_layout.clone().unwrap_or_default(),
                    c.input.xkb_variant.clone().unwrap_or_default(),
                    (!c.input.xkb_options.is_empty()).then(|| c.input.xkb_options.join(",")),
                )
            });
            keyboard
                .set_xkb_config(
                    state,
                    XkbConfig {
                        layout: &layout,
                        variant: &variant,
                        options,
                        ..Default::default()
                    },
                )
                .map_err(|err| format!("the keymap was rejected: {err}"))?;
            // A status bar showing the layout hears about the new list.
            state.announce_keymap();
            // An option may have remapped Caps Lock, or let it go, which
            // decides what its light shows.
            state.refresh_keyboard_leds();
            Ok(())
        }
        // otto-bar reads it from the `InputChanged` event it already follows
        // for the layout, so announcing the keyboard again is the whole apply.
        "input.show_layout_in_bar" => {
            state.announce_keymap();
            Ok(())
        }
        // Repeat timing lives on the keyboard handle, which pushes it to the
        // focused client; Otto's own repeat (`input::keyboard`) reads the
        // delay from the live configuration as it repeats.
        "keyboard_repeat_delay" | "keyboard_repeat_rate" => {
            let Some(keyboard) = state.seat.get_keyboard() else {
                return Err("the seat has no keyboard".to_string());
            };
            let (delay, rate) = Config::with(|c| (c.keyboard_repeat_delay, c.keyboard_repeat_rate));
            keyboard.change_repeat_info(rate, delay);
            Ok(())
        }
        // The sound player reads both on every sound it plays
        // (`audio::sound_player`), so the next interface sound already follows
        // them — including the one this change itself might make.
        "audio.sound_enabled" | "audio.sound_theme" => Ok(()),
        // Read when the event happens rather than held anywhere: the lid
        // settings by `update_display_power_state` as the switch reports, the
        // button action by the key handler as it is pressed.
        "power_management.manage_lid_switch"
        | "power_management.on_lid_close"
        | "power_management.on_power_button" => Ok(()),
        // Not the compositor's: the login and lock screens and the bar read
        // it from the config files as they draw their sleep buttons.
        "power_management.sleep" => Ok(()),
        // Machine-wide and logind's: `otto-system-config` writes systemd's
        // drop-in with it, and nothing in the session holds the value.
        "power_management.hibernate_delay" => Ok(()),
        // `lock::locker_command` reads both at the moment something asks for
        // the session to be locked, so the next lock uses the new locker.
        "lock.locker_command" | "lock.locker_args" => Ok(()),
        // The idle timer holds the deadline it was armed with, and is not
        // scheduled at all while every stage is off, so these re-arm it
        // rather than being left to read themselves.
        "power_management.ac.lock"
        | "power_management.ac.screen_off"
        | "power_management.ac.sleep"
        | "power_management.battery.lock"
        | "power_management.battery.screen_off"
        | "power_management.battery.sleep" => {
            state.rearm_idle();
            Ok(())
        }
        // Read by `lock::prepare_for_sleep` when logind announces a suspend.
        "lock.on_suspend" => Ok(()),
        // The desk is a process the compositor owns, so the setting starts or
        // stops it.
        "desk.enabled" => {
            state.apply_desk_setting();
            Ok(())
        }
        // Every canvas item is configured at the new width and the column is
        // laid out again, on screen or not.
        "canvas.width" => {
            state.canvas_config_changed();
            Ok(())
        }
        // Read when exposé opens (`canvas_enter_expose` and the overlay fade),
        // so the next exposé follows it.
        "canvas.show_in_expose" => Ok(()),
        // ewwii is a process the compositor owns too: the setting swaps the
        // window it shows, or starts or stops it.
        "desktop.widget" => {
            state.apply_desktop_widget_setting();
            Ok(())
        }
        // Nothing to do here: otto-bar and otto-islands follow `Changed`
        // and read the new value back themselves.
        "topbar.show_app_menu"
        | "topbar.show_clock"
        | "topbar.show_network"
        | "topbar.show_sound"
        | "topbar.show_notifications"
        | "topbar.clock_format"
        | "notifications.do_not_disturb" => Ok(()),
        // LocalSearch's own settings: pushed to it on a thread of its own,
        // since writing them runs `gsettings`.
        "search.folders" => {
            crate::search_index::sync(Some("search.folders"));
            Ok(())
        }
        "search.skip_code_repositories" => {
            crate::search_index::sync(Some("search.skip_code_repositories"));
            Ok(())
        }
        "search.index_removable_drives" => {
            crate::search_index::sync(Some("search.index_removable_drives"));
            Ok(())
        }
        // The rest of `input.*` is libinput device state, and one device is as
        // cheap to reconfigure as all of them, so the whole set is re-pushed
        // rather than mapping each identifier to its own setter.
        id if is_input_id(id) => {
            state.backend_data.reconfigure_input_devices();
            Ok(())
        }
        other => Err(format!("`{other}` cannot be applied while Otto is running")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::schema::{self, Apply};

    #[test]
    fn every_live_setting_has_an_apply_path() {
        for spec in schema::SETTINGS {
            if spec.apply == Apply::Live {
                assert!(
                    is_applied_live(spec.id),
                    "`{}` is declared live but apply_live does not handle it",
                    spec.id
                );
            } else {
                assert!(
                    !is_applied_live(spec.id),
                    "`{}` has an apply path but is not declared live",
                    spec.id
                );
            }
        }
    }

    /// The appearance settings a user changes in the settings app and expects
    /// to see at once, plus the dock's magnification numbers. Each of these
    /// needed an apply path written for it, and putting one back on `Restart`
    /// would silently reintroduce "log out for this to take effect".
    #[test]
    fn the_appearance_settings_apply_live() {
        for id in [
            "theme_scheme",
            "rounded_corners",
            "frosting",
            "window_controls_side",
            "show_maximize_button",
            "tiling.decoration",
            "tiling.inner_gap",
            "tiling.outer_gap",
            "cursor_theme",
            "cursor_size",
            "icon_theme",
            "desktop.widget",
            "appswitcher.follow_cursor",
            "dock.genie_scale",
            "dock.genie_span",
        ] {
            assert_eq!(
                schema::lookup(id).expect("in schema").apply,
                Apply::Live,
                "`{id}` should apply live"
            );
        }
        // The display scale is deliberately not among them: nothing
        // reconciles the outputs, the bar and maximized geometry against a new
        // one, so the schema says so rather than half-applying it.
        assert_eq!(
            schema::lookup("screen_scale").expect("in schema").apply,
            Apply::Restart
        );
    }

    #[test]
    fn every_input_setting_that_reaches_a_device_is_live() {
        // The pointer, touchpad and keyboard settings all reach the seat or a
        // device while the session runs — the keymap included, which is pushed
        // to the focused client rather than waiting for the next login.
        for id in [
            "input.tap_enabled",
            "input.touchpad_click_method",
            "input.pointer_accel_speed",
            "input.scroll_speed",
            "input.xkb_layout",
            "input.xkb_variant",
            "input.xkb_options",
            "input.show_layout_in_bar",
            "keyboard_repeat_delay",
            "keyboard_repeat_rate",
        ] {
            assert_eq!(
                schema::lookup(id).expect("in schema").apply,
                Apply::Live,
                "`{id}` should apply live"
            );
        }
    }

    /// Settings whose only "apply" is that the code reading them reads the live
    /// configuration. Nothing has to happen for these to take effect, which is
    /// exactly why they must not be marked `restart`: a restart badge on a
    /// change that is already in force is a lie the user can catch.
    #[test]
    fn settings_read_at_the_point_of_use_are_live() {
        for id in [
            "audio.sound_enabled",
            "audio.sound_theme",
            "power_management.manage_lid_switch",
            "power_management.on_lid_close",
            "power_management.on_power_button",
            "power_management.sleep",
            "lock.locker_command",
            "lock.locker_args",
            "power_management.ac.lock",
            "power_management.battery.sleep",
            "power_management.hibernate_delay",
            "lock.on_suspend",
            "topbar.show_app_menu",
            "topbar.show_clock",
            "topbar.show_network",
            "topbar.show_sound",
            "topbar.show_notifications",
            "topbar.clock_format",
            "notifications.do_not_disturb",
        ] {
            assert_eq!(
                schema::lookup(id).expect("in schema").apply,
                Apply::Live,
                "`{id}` should apply live"
            );
        }
    }

    /// What genuinely cannot follow a running session. The scale reaches
    /// outputs, the bar and every maximized window and nothing reconciles
    /// those; the font is baked into caches shared with the client toolkits;
    /// the locale list is read once, before anything is built; the greeter runs
    /// before this session exists; the renderer is created once, when the
    /// backend brings the GPU up. Each of these is a promise that the badge
    /// means something.
    #[test]
    fn the_settings_that_really_need_a_restart_say_so() {
        for id in [
            "screen_scale",
            "font_family",
            "locales",
            "login.greeter_command",
            "login.greeter_args",
            "rendering.renderer",
        ] {
            assert_eq!(
                schema::lookup(id).expect("in schema").apply,
                Apply::Restart,
                "`{id}` cannot be applied to a running session"
            );
        }
    }
}
