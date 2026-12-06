//! The recording indicator: while any app records from a microphone, the
//! sound indicator is a red microphone and the menu opens on who is
//! recording.
//!
//! Who records comes from the graph the indicator already follows
//! ([`Graph::recorders`](otto_audio_graph::Graph::recorders)). Dictation
//! (otto-stt) records like any app and is listed like one, with a way to
//! stop it through `org.otto.Dictation1` and a way to its settings.

// Rust guideline compliant 2026-02-21

use otto_audio_graph::Recorder;
use otto_kit::components::menu_item::{MenuItem as KitMenuItem, MenuItemIcon};
use otto_kit::skia::{Canvas, Color, Paint, PathBuilder, Rect};
use zbus::zvariant::OwnedObjectPath;

use otto_kit::prelude::AppContext;

use super::glyph::stroke;
use super::menu::{draw_microphone as draw_menu_microphone, glyph_pixmap};

/// The program behind dictation, as its stream names it.
const DICTATION_BINARY: &str = "otto-stt";
/// otto-stt's bus name, object and interfaces.
const DICTATION_SERVICE: &str = "org.otto.Dictation";
const DICTATION_PATH: &str = "/org/otto/Dictation";
const DICTATION_INTERFACE: &str = "org.otto.Dictation1";
const DICTATION_SESSION_INTERFACE: &str = "org.otto.Dictation1.Session";

/// The action id of the dictation's Stop row.
pub(super) const STOP_DICTATION: &str = "dictation-stop";
/// The action id of the dictation's settings row.
pub(super) const DICTATION_SETTINGS: &str = "dictation-settings";

/// The microphone's height, centred in the bar; it is 10.5 wide, centred
/// in the indicator's slot.
const GLYPH_HEIGHT: f32 = 15.0;

/// The last themed icon an app's row tries, before the drawn microphone.
const FALLBACK_ICON: &str = "audio-input-microphone";

/// Whether `recorder` is dictation.
fn is_dictation(recorder: &Recorder) -> bool {
    recorder.binary.as_deref() == Some(DICTATION_BINARY)
}

/// The app's icon: the one it names, else its program's, else a
/// microphone. Dictation, and an app that names neither, get the
/// microphone drawn in the text colour, which every theme has.
fn icon(recorder: &Recorder) -> MenuItemIcon {
    if is_dictation(recorder) || (recorder.icon.is_none() && recorder.binary.is_none()) {
        let color = AppContext::current_theme().text_primary;
        return glyph_pixmap(|canvas| draw_menu_microphone(canvas, color, false));
    }
    let names = recorder
        .icon
        .iter()
        .chain(recorder.binary.iter())
        .cloned()
        .chain(std::iter::once(FALLBACK_ICON.to_string()))
        .collect();
    MenuItemIcon::Themed(names)
}

/// The Recording section at the top of the menu: a caption, then a row per
/// app recording, which opens the Mixer. Dictation's row is followed by
/// Stop and its settings. Nothing while no app records.
pub(super) fn section(items: &mut Vec<KitMenuItem>, recorders: &[Recorder]) {
    if recorders.is_empty() {
        return;
    }
    items.push(KitMenuItem::header(otto_kit::t!("bar-sound-recording")));
    for recorder in recorders {
        items.push(
            KitMenuItem::action(recorder.app.clone())
                .with_action_id("mixer")
                .with_icon(icon(recorder)),
        );
        if is_dictation(recorder) {
            items.push(
                KitMenuItem::action(otto_kit::t!("bar-sound-recording-stop-dictation"))
                    .with_action_id(STOP_DICTATION),
            );
            items.push(
                KitMenuItem::action(otto_kit::t!("bar-sound-recording-dictation-settings"))
                    .with_action_id(DICTATION_SETTINGS),
            );
        }
    }
}

/// The indicator in words while apps record, for a screen reader; `None`
/// while none does.
pub(super) fn label(recorders: &[Recorder]) -> Option<String> {
    if recorders.is_empty() {
        return None;
    }
    let apps = recorders
        .iter()
        .map(|r| r.app.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    Some(otto_kit::t_owned!("bar-sound-label-recording", apps = apps))
}

/// Draw the recording microphone in the indicator's `slot_width` at `x`,
/// vertically centred in a bar `height` tall: a filled capsule, the cradle
/// around its lower half, the stem and the foot.
pub(super) fn draw_microphone(canvas: &Canvas, x: f32, slot_width: f32, height: f32, color: Color) {
    let top = ((height - GLYPH_HEIGHT) / 2.0).round();
    let cx = (x + slot_width / 2.0).round();

    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    fill.set_color(color);
    let capsule = Rect::from_xywh(cx - 3.0, top, 6.0, 9.5);
    canvas.draw_round_rect(capsule, 3.0, 3.0, &fill);

    let paint = stroke(color, 1.5);
    let cradle = Rect::from_xywh(cx - 5.25, top + 1.75, 10.5, 10.5);
    canvas.draw_arc(cradle, 0.0, 180.0, false, &paint);

    let foot_y = top + GLYPH_HEIGHT - 0.75;
    let mut foot = PathBuilder::new();
    foot.move_to((cx, top + 12.25));
    foot.line_to((cx, foot_y));
    foot.move_to((cx - 3.0, foot_y));
    foot.line_to((cx + 3.0, foot_y));
    canvas.draw_path(&foot.detach(), &paint);
}

/// Stop the current dictation; its app types what was said.
///
/// The session is asked for when Stop is chosen, so a dictation that ended
/// meanwhile is left alone.
pub(super) fn stop_dictation() {
    tokio::spawn(async {
        if let Err(e) = stop_active_session().await {
            tracing::warn!("stopping dictation: {e}");
        }
    });
}

async fn stop_active_session() -> zbus::Result<()> {
    let conn = zbus::Connection::session().await?;
    let manager = zbus::proxy::Builder::<zbus::Proxy<'_>>::new(&conn)
        .destination(DICTATION_SERVICE)?
        .path(DICTATION_PATH)?
        .interface(DICTATION_INTERFACE)?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .await?;
    let session: OwnedObjectPath = manager.get_property("ActiveSession").await?;
    if session.as_str() == "/" {
        return Ok(());
    }
    let session = zbus::proxy::Builder::<zbus::Proxy<'_>>::new(&conn)
        .destination(DICTATION_SERVICE)?
        .path(session)?
        .interface(DICTATION_SESSION_INTERFACE)?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .await?;
    session.call_method("Stop", &()).await?;
    Ok(())
}
