//! Exposé with parts of its previews left out, to measure what each costs.
//!
//! In a `debug-hooks` build, `touch /tmp/otto-preview-<part>` before opening
//! exposé; the files are read when it opens and undone once it has closed:
//!
//! - `no-shadow`, `no-titlebar`, `no-content`: the windows without that layer
//! - `no-wallpaper`: exposé without its own copy of the wallpaper
//! - `no-widgets`: exposé without its copy of the widget layer, which is only
//!   there while exposé opens and closes
//! - `linear`, `nearest`: window contents sampled with that filter instead of
//!   the bicubic one
//! - `recorded`: previews replayed from a recording instead of drawn live
//! - `blur-shadow`: shadows drawn as blurs instead of from their images

use std::sync::Mutex;

use layers::prelude::Layer;

use super::WindowView;
use crate::debug_hooks;

/// What to put back when exposé has closed.
#[derive(Default)]
struct Changed {
    hidden: Vec<Layer>,
    recorded: Vec<Layer>,
    blurred: Vec<Layer>,
}

static CHANGED: Mutex<Option<Changed>> = Mutex::new(None);

fn on(part: &str) -> bool {
    debug_hooks::toggle(&format!("/tmp/otto-preview-{part}"))
}

/// Reads the files and leaves the parts out, once per opening.
pub(super) fn leave_out(windows: &[WindowView], wallpapers: &[Layer]) {
    let mut changed = CHANGED.lock().unwrap();
    if changed.is_some() {
        return;
    }
    let mut now = Changed::default();
    let mut hide = |layer: &Layer| {
        if !layer.hidden() {
            layer.set_hidden(true);
            now.hidden.push(layer.clone());
        }
    };
    for (part, layer) in [
        (
            "no-shadow",
            (|w| &w.shadow_layer) as fn(&WindowView) -> &Layer,
        ),
        ("no-titlebar", |w| &w.decoration_layer),
        ("no-content", |w| &w.content_layer),
    ] {
        if on(part) {
            windows.iter().for_each(|window| hide(layer(window)));
        }
    }
    if on("no-wallpaper") {
        wallpapers.iter().for_each(&mut hide);
    }
    if on("blur-shadow") {
        for window in windows {
            window.shadow_layer.set_image_cached(false);
            now.blurred.push(window.shadow_layer.clone());
        }
    }
    if on("recorded") {
        for window in windows {
            window.mirror_layer.set_content_cached(true);
            window.mirror_layer.redraw();
            now.recorded.push(window.mirror_layer.clone());
        }
    }
    *changed = Some(now);
}

/// The copies of the widget layer exposé is to show and fade: none, and all of
/// them hidden, with `no-widgets`. They need no putting back, since exposé
/// shows them itself whenever it handles them.
pub(super) fn without_widgets(copies: Vec<Layer>) -> Vec<Layer> {
    if !on("no-widgets") {
        return copies;
    }
    copies.iter().for_each(|copy| copy.set_hidden(true));
    Vec::new()
}

/// Puts back what [`leave_out`] changed.
pub(super) fn put_back() {
    let Some(changed) = CHANGED.lock().unwrap().take() else {
        return;
    };
    for layer in &changed.hidden {
        layer.set_hidden(false);
    }
    for layer in &changed.blurred {
        layer.set_image_cached(true);
    }
    for layer in &changed.recorded {
        layer.set_content_cached(false);
        layer.redraw();
    }
}
