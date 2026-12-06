//! The sound menu: who is recording, the output and input sections, the
//! apps playing and Open Mixer….

use super::glyph::{draw_glyph, stroke};
use super::*;

fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Bluetooth => otto_kit::t!("bar-sound-kind-bluetooth"),
        Kind::Usb => otto_kit::t!("bar-sound-kind-usb"),
        Kind::Hdmi => otto_kit::t!("bar-sound-kind-hdmi"),
        Kind::AirPlay => otto_kit::t!("bar-sound-kind-airplay"),
        Kind::Virtual => otto_kit::t!("bar-sound-kind-virtual"),
        Kind::BuiltIn => otto_kit::t!("bar-sound-kind-built-in"),
    }
}

/// The pixels a toggle's glyph is drawn at: twice its size in the menu, so
/// it stays sharp on a doubled display.
const TOGGLE_GLYPH_PX: i32 = 28;

/// The colour a toggle's glyph is drawn in: white on the lit accent while
/// sound passes, the text tone on the grey of a muted one.
fn toggle_tint(muted: bool) -> Color {
    if muted {
        AppContext::current_theme().text_primary
    } else {
        Color::WHITE
    }
}

/// A glyph drawn by `paint` into a square, as the pixmap a menu row takes.
/// `paint` draws into a 20-point square.
pub(super) fn glyph_pixmap(paint: impl FnOnce(&Canvas)) -> MenuItemIcon {
    let size = TOGGLE_GLYPH_PX;
    let Some(mut surface) = otto_kit::skia::surfaces::raster_n32_premul((size, size)) else {
        return MenuItemIcon::Named("audio-volume-high-symbolic".into());
    };
    let canvas = surface.canvas();
    canvas.clear(Color::TRANSPARENT);
    canvas.scale((size as f32 / 20.0, size as f32 / 20.0));
    paint(canvas);
    let info = otto_kit::skia::ImageInfo::new(
        (size, size),
        otto_kit::skia::ColorType::BGRA8888,
        otto_kit::skia::AlphaType::Premul,
        None,
    );
    let mut bgra = vec![0u8; (size * size * 4) as usize];
    if !surface.read_pixels(&info, &mut bgra, (size * 4) as usize, (0, 0)) {
        return MenuItemIcon::Named("audio-volume-high-symbolic".into());
    }
    // ARGB32 in network byte order, as a menu pixmap is.
    let data = bgra
        .chunks_exact(4)
        .flat_map(|p| [p[3], p[2], p[1], p[0]])
        .collect();
    MenuItemIcon::Pixmap {
        data,
        width: size,
        height: size,
    }
}

fn speaker_icon(muted: bool) -> MenuItemIcon {
    let color = toggle_tint(muted);
    // Full volume, so the waves read as "sound" rather than as a level.
    glyph_pixmap(|canvas| draw_glyph(canvas, 0.0, 20.0, color, 1.0, muted))
}

fn microphone_icon(muted: bool) -> MenuItemIcon {
    let color = toggle_tint(muted);
    glyph_pixmap(|canvas| draw_microphone(canvas, color, muted))
}

/// A microphone in a 20-point square: the capsule, its stand and its foot,
/// struck through when `muted`.
pub(super) fn draw_microphone(canvas: &Canvas, color: Color, muted: bool) {
    let paint = stroke(color, 1.6);
    let capsule = Rect::from_xywh(7.0, 2.5, 6.0, 10.0);
    canvas.draw_round_rect(capsule, 3.0, 3.0, &paint);
    let cradle = Rect::from_xywh(4.0, 4.5, 12.0, 11.0);
    canvas.draw_arc(cradle, 20.0, 140.0, false, &paint);
    canvas.draw_line((10.0, 15.5), (10.0, 18.0), &paint);
    if muted {
        canvas.draw_line((3.5, 2.5), (16.5, 17.5), &paint);
    }
}

/// One of the two device sections: its caption, the default's slider and
/// the devices to pick from, the chosen one's effects under it.
fn section(
    items: &mut Vec<KitMenuItem>,
    endpoint: Endpoint,
    device: Option<&Device>,
    choices: &[Choice],
    effects: &[EffectSwitch],
) {
    if device.is_none() && choices.is_empty() {
        return;
    }
    let (caption, id, prefix) = match endpoint {
        Endpoint::Output => (otto_kit::t!("bar-sound-output"), "output", "output:"),
        Endpoint::Input => (otto_kit::t!("bar-sound-input"), "input", "input:"),
    };
    if !items.is_empty() {
        items.push(KitMenuItem::separator());
    }
    items.push(KitMenuItem::header(caption));
    if let Some(device) = device {
        let (name, mute, icon) = match endpoint {
            Endpoint::Output => (
                otto_kit::t!("bar-sound-output-volume"),
                otto_kit::t!("bar-sound-mute-output"),
                speaker_icon(device.muted),
            ),
            Endpoint::Input => (
                otto_kit::t!("bar-sound-input-volume"),
                otto_kit::t!("bar-sound-mute-input"),
                microphone_icon(device.muted),
            ),
        };
        items.push(
            KitMenuItem::slider(id, name, device.volume).with_slider_toggle(
                icon,
                !device.muted,
                mute,
            ),
        );
    }
    let side = match endpoint {
        Endpoint::Output => EffectSide::Output,
        Endpoint::Input => EffectSide::Input,
    };
    for choice in choices {
        items.push(
            KitMenuItem::action(choice.title.clone())
                .with_action_id(format!("{prefix}{}", choice.name))
                .with_shortcut(kind_label(choice.kind))
                .with_checked(choice.default),
        );
        if !choice.default {
            continue;
        }
        // The chosen device's effects, each a switch under it.
        for effect in effects
            .iter()
            .filter(|e| e.side == side && e.device == choice.name)
        {
            items.push(
                KitMenuItem::action(effect.name.clone())
                    .with_action_id(format!("{EFFECT_SWITCH}{}", effect.id))
                    .with_check_gutter()
                    .with_switch(effect.enabled),
            );
        }
    }
}

/// The output picker of `app`'s row: the button's label and its list.
fn output_picker(app: &App, outputs: &[Choice]) -> (String, Vec<KitMenuItem>) {
    let label = match &app.target {
        None => otto_kit::t!("bar-sound-app-output-default").to_string(),
        Some(name) => outputs
            .iter()
            .find(|c| &c.name == name)
            .map_or_else(|| name.clone(), |c| c.title.clone()),
    };
    let id = |output: &str| format!("{APP_OUTPUT}{}{FIELD}{output}", app.name);
    let mut items = vec![
        KitMenuItem::action(otto_kit::t!("bar-sound-app-follow-default"))
            .with_action_id(id(""))
            .with_checked(app.target.is_none()),
        KitMenuItem::separator(),
    ];
    items.extend(outputs.iter().map(|output| {
        KitMenuItem::action(output.title.clone())
            .with_action_id(id(&output.name))
            .with_checked(app.target.as_deref() == Some(output.name.as_str()))
    }));
    (label, items)
}

/// The menu's items for `snapshot`.
pub fn menu_items(snapshot: &Snapshot) -> Vec<KitMenuItem> {
    let mut items = Vec::new();
    recording::section(&mut items, &snapshot.recorders);
    section(
        &mut items,
        Endpoint::Output,
        snapshot.output.as_ref(),
        &snapshot.outputs,
        &snapshot.effects,
    );
    // The input has no level meter under its slider yet; the Mixer's come
    // from `Connection::watch_levels`.
    section(
        &mut items,
        Endpoint::Input,
        snapshot.input.as_ref(),
        &snapshot.inputs,
        &snapshot.effects,
    );
    if !snapshot.apps.is_empty() {
        if !items.is_empty() {
            items.push(KitMenuItem::separator());
        }
        items.push(KitMenuItem::header(otto_kit::t!("bar-sound-apps")));
        for app in &snapshot.apps {
            let (output, outputs) = output_picker(app, &snapshot.outputs);
            items.push(
                KitMenuItem::slider(
                    format!("app:{}", app.name),
                    otto_kit::t_owned!("bar-sound-app-volume", app = app.name.clone()),
                    app.volume,
                )
                .with_slider_label(app.name.clone())
                .with_slider_toggle(
                    speaker_icon(app.muted),
                    !app.muted,
                    otto_kit::t_owned!("bar-sound-mute-app", app = app.name.clone()),
                )
                .with_slider_picker(
                    output,
                    otto_kit::t_owned!("bar-sound-app-output", app = app.name.clone()),
                    outputs,
                ),
            );
        }
    }
    if !items.is_empty() {
        items.push(KitMenuItem::separator());
    }
    items.push(KitMenuItem::action(otto_kit::t!("bar-sound-open-mixer")).with_action_id("mixer"));
    items
}

/// The indicator in words, for a screen reader: who records from a
/// microphone, else the output, its volume, and whether it is muted.
pub fn label() -> String {
    let snapshot = snapshot();
    if let Some(label) = recording::label(&snapshot.recorders) {
        return label;
    }
    match snapshot.output {
        Some(output) if output.muted => {
            otto_kit::t_owned!("bar-sound-label-muted", device = output.title)
        }
        Some(output) => otto_kit::t_owned!(
            "bar-sound-label",
            percent = (output.volume * 100.0).round() as f64,
            device = output.title
        ),
        None => otto_kit::t!("bar-sound-label-none").to_string(),
    }
}
