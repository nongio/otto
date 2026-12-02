//! The lock and login pane.
//!
//! Rows carrying an `id` are bound to `org.otto.Settings`; rows without one
//! are not wired to the compositor yet.
//!
//! The lock settings are the user's own, like any other. The greeter's are
//! saved system-wide only, since the greeter runs before anyone logs in; a
//! change to one asks for an administrator's password (see `main::apply`).

use crate::model::{group, Control, Pane, Row};

pub fn build() -> Pane {
    Pane {
        name: otto_kit::t!("settings-pane-lock-and-login"),
        icon: "lock",
        intro: None,
        groups: vec![
            group(
                otto_kit::t!("settings-group-lock"),
                vec![
                    // A pop-up of intervals. The menu keeps the current value
                    // even when it is not one of the offered intervals.
                    Row::new(
                        otto_kit::t!("settings-lock-after"),
                        Control::Select("600".into()),
                    )
                    .id("lock.auto_lock_timeout"),
                    // On by default: a suspend from anywhere wakes to the lock
                    // screen.
                    Row::new(
                        otto_kit::t!("settings-lock-on-suspend"),
                        Control::Toggle(true),
                    )
                    .id("lock.on_suspend"),
                    Row::new(
                        otto_kit::t!("settings-lock-screen"),
                        Control::Select("otto-lock".into()),
                    )
                    .detail(otto_kit::t!("settings-lock-screen-detail"))
                    .id("lock.locker_command"),
                    Row::new(
                        otto_kit::t!("settings-lock-screen-arguments"),
                        Control::Text(String::new()),
                    )
                    .id("lock.locker_args"),
                ],
            ),
            group(
                otto_kit::t!("settings-group-login"),
                vec![
                    Row::new(
                        otto_kit::t!("settings-greeter"),
                        Control::Select("otto-greeter".into()),
                    )
                    .detail(otto_kit::t!("settings-greeter-detail"))
                    .id("login.greeter_command"),
                    Row::new(
                        otto_kit::t!("settings-greeter-arguments"),
                        Control::Text(String::new()),
                    )
                    .id("login.greeter_args"),
                ],
            ),
        ]
        .into_iter()
        // What the session starts once it has begun, and in which order.
        // Not settings: they run after login, as the user.
        .chain(super::startup::groups())
        .collect(),
    }
}
