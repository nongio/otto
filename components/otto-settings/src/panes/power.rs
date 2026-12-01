//! The power pane.
//!
//! Rows carrying an `id` are bound to `org.otto.Settings`; rows without one
//! are not wired to the compositor yet.

use crate::model::{group, untitled, Control, Pane, Row};
use crate::panes::lock_and_login::asks_for_password;

pub fn build() -> Pane {
    Pane {
        name: otto_kit::t!("settings-pane-power"),
        icon: "battery",
        intro: None,
        groups: vec![
            untitled(vec![
                Row::new(
                    otto_kit::t!("settings-manage-lid-switch"),
                    Control::Toggle(true),
                )
                .detail(otto_kit::t!("settings-manage-lid-switch-detail"))
                .id("power_management.manage_lid_switch"),
                Row::new(
                    otto_kit::t!("settings-on-lid-close"),
                    Control::Select("Automatic".into()),
                )
                .id("power_management.on_lid_close"),
                Row::new(
                    otto_kit::t!("settings-on-power-button"),
                    Control::Select("Lock".into()),
                )
                .id("power_management.on_power_button"),
                Row::new(
                    otto_kit::t!("settings-sleep"),
                    Control::Select("Suspend".into()),
                )
                .detail(otto_kit::t!("settings-sleep-detail"))
                .id("power_management.sleep"),
            ]),
            idle_group(
                otto_kit::t!("settings-group-plugged-in"),
                [
                    "power_management.ac.lock",
                    "power_management.ac.screen_off",
                    "power_management.ac.suspend",
                    "power_management.ac.hibernate",
                ],
            ),
            idle_group(
                otto_kit::t!("settings-group-on-battery"),
                [
                    "power_management.battery.lock",
                    "power_management.battery.screen_off",
                    "power_management.battery.suspend",
                    "power_management.battery.hibernate",
                ],
            ),
        ],
    }
}

/// One power source's idle timeouts: lock, screen off, suspend, hibernate.
///
/// Pop-ups of intervals rather than sliders: a slider sends a change per
/// pointer motion, and a change to the lock timeout asks for the password.
/// The menu keeps the current value even when it is not one it offers.
fn idle_group(
    title: &'static str,
    [lock, screen_off, suspend, hibernate]: [&'static str; 4],
) -> crate::model::Group {
    group(
        title,
        vec![
            // Whether the session locks at all is protected; the row says so.
            asks_for_password(
                Row::new(
                    otto_kit::t!("settings-lock-after"),
                    Control::Select("0".into()),
                )
                .id(lock),
            ),
            Row::new(
                otto_kit::t!("settings-screen-off-after"),
                Control::Select("600".into()),
            )
            .id(screen_off),
            Row::new(
                otto_kit::t!("settings-suspend-after"),
                Control::Select("0".into()),
            )
            .id(suspend),
            // The idle count stops while the machine sleeps, so a hibernate
            // that comes after the suspend never fires.
            Row::new(
                otto_kit::t!("settings-hibernate-after"),
                Control::Select("0".into()),
            )
            .detail(otto_kit::t!("settings-hibernate-after-detail"))
            .id(hibernate),
        ],
    )
}
