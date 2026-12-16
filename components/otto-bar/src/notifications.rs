//! The notifications indicator: a bell, struck through while Do Not Disturb
//! is on, with a menu to turn Do Not Disturb on and off and a way to the
//! notification settings.
//!
//! Both values are the compositor's settings: `topbar.show_notifications`
//! decides whether the bell is there, and `notifications.do_not_disturb` is
//! what otto-islands follows to keep arrivals from opening. The menu writes
//! the second through `org.otto.Settings` and shows it once `Changed` says
//! it took.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use futures_util::StreamExt;
use otto_kit::components::menu_item::{MenuItem as KitMenuItem, MenuItemIcon};
use otto_kit::dbus::settings::SettingsProxy;
use otto_kit::prelude::*;
use otto_kit::skia::paint::Style as PaintStyle;
use otto_kit::skia::{Canvas, Color, Paint, PathBuilder, Rect};
use zbus::zvariant::Value;
use zbus::Connection;

use crate::settings::get_bool;

const SHOW_ID: &str = "topbar.show_notifications";
const DND_ID: &str = "notifications.do_not_disturb";

/// The glyph's width and height, centred in the bar.
const GLYPH_WIDTH: f32 = 16.0;
const GLYPH_HEIGHT: f32 = 15.0;

static SHOWN: AtomicBool = AtomicBool::new(false);
static DND: AtomicBool = AtomicBool::new(false);
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn bump() {
    GENERATION.fetch_add(1, Ordering::Relaxed);
    AppContext::request_wakeup();
}

/// Changes whenever what the indicator shows changes.
pub fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

/// Whether the bell is drawn.
pub fn visible() -> bool {
    SHOWN.load(Ordering::Relaxed)
}

/// Whether Do Not Disturb is on, as the compositor last said.
pub fn do_not_disturb() -> bool {
    DND.load(Ordering::Relaxed)
}

/// How wide the indicator is, or zero when it is not drawn.
pub fn width() -> f32 {
    if visible() {
        GLYPH_WIDTH
    } else {
        0.0
    }
}

/// Follow both settings for as long as the bar runs.
pub fn spawn_watcher() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    tokio::spawn(async {
        if let Err(e) = follow_settings().await {
            tracing::warn!("notifications indicator settings: {e}");
        }
    });
}

async fn follow_settings() -> zbus::Result<()> {
    let conn = Connection::session().await?;
    let proxy = SettingsProxy::new(&conn).await?;
    let mut changes = proxy.receive_changed().await?;
    let mut owners = proxy.inner().receive_owner_changed().await?;
    read_settings(&proxy).await;
    loop {
        tokio::select! {
            Some(signal) = changes.next() => {
                if signal.args().is_ok_and(|args| {
                    args.values.contains_key(SHOW_ID) || args.values.contains_key(DND_ID)
                }) {
                    read_settings(&proxy).await;
                }
            }
            Some(owner) = owners.next() => {
                if owner.is_some() {
                    read_settings(&proxy).await;
                }
            }
            else => break,
        }
    }
    Ok(())
}

async fn read_settings(proxy: &SettingsProxy<'_>) {
    let mut changed = false;
    if let Some(show) = get_bool(proxy, SHOW_ID).await {
        changed |= SHOWN.swap(show, Ordering::Relaxed) != show;
    }
    if let Some(on) = get_bool(proxy, DND_ID).await {
        changed |= DND.swap(on, Ordering::Relaxed) != on;
    }
    if changed {
        bump();
    }
}

/// Turn Do Not Disturb on or off. The bell follows once the compositor's
/// `Changed` says the value took.
pub fn set_do_not_disturb(on: bool) {
    tokio::runtime::Handle::current().spawn(async move {
        let result = async {
            let conn = Connection::session().await?;
            let proxy = SettingsProxy::new(&conn).await?;
            proxy.set(DND_ID, &Value::Bool(on)).await
        }
        .await;
        if let Err(e) = result {
            tracing::warn!(
                "could not turn Do Not Disturb {}: {e}",
                if on { "on" } else { "off" }
            );
        }
    });
}

/// What a click on a menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    ToggleDoNotDisturb,
    Settings,
}

/// The menu: Do Not Disturb, ticked while on, then the settings when there
/// is a way to open them.
pub fn menu_items(with_settings: bool) -> Vec<KitMenuItem> {
    let mut dnd = KitMenuItem::action(otto_kit::t!("bar-notifications-do-not-disturb"))
        .with_action_id("dnd".to_string());
    if do_not_disturb() {
        // The check column, as the keyboard layouts use it.
        dnd = dnd.with_icon(MenuItemIcon::Named("object-select-symbolic".into()));
    }
    let mut items = vec![dnd];
    if with_settings {
        items.push(KitMenuItem::separator());
        items.push(
            KitMenuItem::action(otto_kit::t!("bar-notifications-settings"))
                .with_action_id("settings".to_string()),
        );
    }
    items
}

/// The action behind a menu item's id.
pub fn action(id: &str) -> Option<Action> {
    match id {
        "dnd" => Some(Action::ToggleDoNotDisturb),
        "settings" => Some(Action::Settings),
        _ => None,
    }
}

/// What a screen reader calls the bell.
pub fn label() -> String {
    if do_not_disturb() {
        otto_kit::t_owned!("bar-notifications-label-dnd")
    } else {
        otto_kit::t_owned!("bar-notifications-label")
    }
}

/// Draw the bell at `x`, vertically centred in a bar `height` tall, in
/// `color`; struck through while Do Not Disturb is on.
pub fn draw(canvas: &Canvas, x: f32, height: f32, color: Color) {
    if !visible() {
        return;
    }
    let top = ((height - GLYPH_HEIGHT) / 2.0).round();
    let dnd = do_not_disturb();
    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    // Dimmed under the stroke while Do Not Disturb is on, so the stroke
    // reads over it.
    fill.set_color(if dnd {
        crate::battery::with_alpha(color, 0.45)
    } else {
        color
    });

    // The bell: a dome over flared sides, a rim, and the clapper below.
    let cx = x + GLYPH_WIDTH / 2.0;
    let rim = top + GLYPH_HEIGHT - 3.5;
    let mut bell = PathBuilder::new();
    bell.move_to((cx - 6.5, rim));
    bell.cubic_to(
        (cx - 4.5, rim - 2.0),
        (cx - 5.0, top + 4.5),
        (cx - 4.5, top + 3.5),
    );
    bell.cubic_to(
        (cx - 3.5, top + 0.5),
        (cx + 3.5, top + 0.5),
        (cx + 4.5, top + 3.5),
    );
    bell.cubic_to(
        (cx + 5.0, top + 4.5),
        (cx + 4.5, rim - 2.0),
        (cx + 6.5, rim),
    );
    bell.close();
    canvas.draw_path(&bell.detach(), &fill);
    canvas.draw_round_rect(
        Rect::from_xywh(cx - 7.0, rim - 0.5, 14.0, 1.5),
        0.75,
        0.75,
        &fill,
    );
    canvas.draw_circle((cx, top + GLYPH_HEIGHT - 1.2), 1.6, &fill);

    if dnd {
        let mut stroke = Paint::default();
        stroke.set_anti_alias(true);
        stroke.set_style(PaintStyle::Stroke);
        stroke.set_stroke_width(1.75);
        stroke.set_stroke_cap(otto_kit::skia::paint::Cap::Round);
        stroke.set_color(color);
        canvas.draw_line(
            (x + 1.0, top + 0.5),
            (x + GLYPH_WIDTH - 1.0, top + GLYPH_HEIGHT - 0.5),
            &stroke,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_items_map_to_their_actions() {
        assert_eq!(action("dnd"), Some(Action::ToggleDoNotDisturb));
        assert_eq!(action("settings"), Some(Action::Settings));
        assert_eq!(action("other"), None);
    }

    #[test]
    fn settings_are_offered_only_with_a_way_to_open_them() {
        assert_eq!(menu_items(false).len(), 1);
        assert_eq!(menu_items(true).len(), 3);
    }
}
