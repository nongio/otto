//! The power pane.
//!
//! The idle timeouts first, on battery then plugged in, then how the computer
//! sleeps and what sends it to sleep. Rows carrying an `id` are bound to
//! `org.otto.Settings`.
//!
//! A sleep mode the machine cannot take (logind cannot hibernate) is a
//! suspend everywhere, so the row shows Suspend and says why rather than a
//! mode that never happens.

// Rust guideline compliant 2026-02-21

use std::borrow::Cow;

use crate::model::{group, Control, Group, Pane, Row};
use crate::settings_client::{self, Value};

/// The setting that says how the computer sleeps.
const SLEEP_MODE: &str = "power_management.sleep";

/// The sleep mode that hibernates after a delay.
const SUSPEND_THEN_HIBERNATE: &str = "suspend_then_hibernate";

/// The sleep mode every other one falls back to.
const SUSPEND: &str = "suspend";

/// How long a suspend-then-hibernate sleep stays suspended. Machine-wide.
const HIBERNATE_DELAY: &str = "power_management.hibernate_delay";

/// The hibernate delay shown until the compositor answers: its default.
const DEFAULT_HIBERNATE_DELAY: u32 = 7200;

pub fn build() -> Pane {
    Pane {
        name: otto_kit::t!("settings-pane-power"),
        icon: "battery",
        intro: None,
        groups: vec![
            idle_group(
                otto_kit::t!("settings-group-on-battery"),
                [
                    "power_management.battery.screen_off",
                    "power_management.battery.lock",
                    "power_management.battery.sleep",
                ],
                [300, 300, 900],
            ),
            idle_group(
                otto_kit::t!("settings-group-plugged-in"),
                [
                    "power_management.ac.screen_off",
                    "power_management.ac.lock",
                    "power_management.ac.sleep",
                ],
                [600, 600, 0],
            ),
            sleep_group(),
        ],
    }
}

/// How the computer sleeps, then what sends it to sleep, then whether it
/// locks first. Handling the lid switch at all is the advanced one, last.
fn sleep_group() -> Group {
    let mode = match settings_client::value(SLEEP_MODE) {
        Some(Value::Text(mode)) => Some(mode),
        _ => None,
    };
    let falls_back = mode.as_deref().is_some_and(|mode| {
        settings_client::describe(SLEEP_MODE)
            .is_some_and(|desc| desc.unavailable_choices.iter().any(|c| c == mode))
    });
    let hibernates_later = !falls_back && mode.as_deref() == Some(SUSPEND_THEN_HIBERNATE);

    let detail = if falls_back {
        Cow::Borrowed(otto_kit::t!("settings-sleep-detail-no-hibernate"))
    } else {
        sleep_mode_detail(hibernates_later)
    };
    // The placeholder until the compositor answers is the default mode.
    let mut sleep_mode = Row::new(
        otto_kit::t!("settings-sleep"),
        Control::Select(otto_kit::t!("settings-choice-sleep-suspend-then-hibernate").into()),
    )
    .detail(detail)
    .id(SLEEP_MODE);
    // What happens is a suspend: the row shows that, ticked in the menu too.
    if falls_back {
        sleep_mode.control = match sleep_mode.control {
            Control::Select(_) => Control::Select(SUSPEND.into()),
            Control::Value(_) => {
                Control::Value(settings_client::display_choice(SLEEP_MODE, SUSPEND))
            }
            other => other,
        };
    }
    let mut rows = vec![sleep_mode];
    // Only a suspend that turns into a hibernate has a delay to set.
    if hibernates_later {
        let stops = crate::stepped::stops(HIBERNATE_DELAY).expect("the delay is stepped");
        // An empty detail keeps the schema's sentence off the row: the note
        // that it is saved for everyone is all it needs.
        rows.push(
            Row::new(
                otto_kit::t!("settings-hibernate-after"),
                crate::stepped::control(stops, DEFAULT_HIBERNATE_DELAY),
            )
            .detail("")
            .id(HIBERNATE_DELAY),
        );
    }
    rows.extend([
        Row::new(
            otto_kit::t!("settings-on-lid-close"),
            Control::Select("Sleep".into()),
        )
        .detail(otto_kit::t!("settings-on-lid-close-detail"))
        .id("power_management.on_lid_close"),
        Row::new(
            otto_kit::t!("settings-on-power-button"),
            Control::Select("Lock".into()),
        )
        .id("power_management.on_power_button"),
        // On by default: a sleep from anywhere wakes to the lock screen.
        Row::new(
            otto_kit::t!("settings-lock-on-suspend"),
            Control::Toggle(true),
        )
        .id("lock.on_suspend"),
        Row::new(
            otto_kit::t!("settings-manage-lid-switch"),
            Control::Toggle(true),
        )
        .detail(otto_kit::t!("settings-manage-lid-switch-detail"))
        .id("power_management.manage_lid_switch"),
    ]);
    group(otto_kit::t!("settings-group-sleep"), rows)
}

/// What Sleep mode's row says under it: where the mode is used, and for a
/// suspend that turns into a hibernate, after how long.
fn sleep_mode_detail(hibernates_later: bool) -> Cow<'static, str> {
    if !hibernates_later {
        return Cow::Borrowed(otto_kit::t!("settings-sleep-detail"));
    }
    Cow::Owned(match settings_client::value(HIBERNATE_DELAY) {
        Some(Value::Int(secs)) if secs > 0 => otto_kit::t_owned!(
            "settings-sleep-detail-hibernate",
            duration = crate::stepped::label(secs.unsigned_abs())
        ),
        _ => otto_kit::t_owned!("settings-sleep-detail-hibernate-unknown"),
    })
}

/// One power source's idle timeouts: screen off, lock, sleep.
///
/// Stepped sliders (see `crate::stepped`): a few stops from a minute to three
/// hours, then Never.
///
/// `defaults` are each row's seconds until the compositor answers with the
/// real ones: the compositor's defaults for that power source.
fn idle_group(
    title: &'static str,
    [screen_off, lock, sleep]: [&'static str; 3],
    [screen_off_default, lock_default, sleep_default]: [u32; 3],
) -> Group {
    let slider = |seconds: u32| {
        let stops = crate::stepped::stops(lock).expect("the idle timeouts are stepped");
        crate::stepped::control(stops, seconds)
    };
    // An empty detail keeps the schema's sentence off each row: it counts in
    // seconds for the configuration file, while the slider reads in minutes,
    // and the group title already says which power source it is.
    group(
        title,
        vec![
            Row::new(
                otto_kit::t!("settings-screen-off-after"),
                slider(screen_off_default),
            )
            .detail("")
            .id(screen_off),
            Row::new(otto_kit::t!("settings-lock-after"), slider(lock_default))
                .detail("")
                .id(lock),
            Row::new(otto_kit::t!("settings-sleep-after"), slider(sleep_default))
                .detail("")
                .id(sleep),
        ],
    )
}
