//! XDG icon theme lookup, image loading, and caching.
//!
//! Provides `named_icon()` to look up and cache icons by name from the
//! system icon theme, with support for SVG and raster formats.
//!
//! The glyphs Otto's own interface draws (toolbar, menu and control icons)
//! come from the vendored Solar set first, see [`solar`]; the theme answers
//! for every name the set does not have.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

use skia_safe as skia;

mod solar;

pub use solar::{
    solar_icon, solar_icon_path, solar_icon_with_stroke, SolarStyle, LINEAR_STROKE_WIDTH,
};

// ---------------------------------------------------------------------------
// Icon cache
// ---------------------------------------------------------------------------

type IconCache = Arc<RwLock<HashMap<String, Option<skia::Image>>>>;

static ICON_CACHE: OnceLock<IconCache> = OnceLock::new();

fn icon_cache() -> IconCache {
    ICON_CACHE
        .get_or_init(|| Arc::new(RwLock::new(HashMap::new())))
        .clone()
}

/// Forget every resolved icon, including the misses.
///
/// The cache is keyed by name and size, never by theme, because a process only
/// ever had one theme — so the moment the desktop's icon theme changes, every
/// entry in it answers for the theme that is gone. Called from the icon-theme
/// watcher; nothing else has any reason to.
///
/// The unparseable-theme flag goes with it: the theme that panicked is not the
/// theme in force any more, and leaving the flag set would keep a perfectly
/// good new theme on the by-hand path for the rest of the session.
pub fn clear_cache() {
    icon_cache().write().unwrap().clear();
    THEME_IS_BROKEN.store(false, std::sync::atomic::Ordering::Relaxed);
}

/// The Solar glyph for `name`, drawn in the ink callers tint with `SrcIn`.
///
/// `None` for a name the generic lookups leave to the theme.
fn solar_glyph(name: &str, size: i32) -> Option<skia::Image> {
    solar::is_glyph_name(name)
        .then(|| solar_icon(name, size, SolarStyle::Linear, solar::INK))
        .flatten()
}

/// Look up an icon by name from the icon theme, with caching.
///
/// Searches the system icon theme directories for the given icon name,
/// loads it (SVG or raster), caches the result, and returns the image. A name
/// in the Solar set is its glyph instead, in the ink of a symbolic icon.
pub fn named_icon(icon_name: &str) -> Option<skia::Image> {
    let ic = icon_cache();

    // Check cache (includes negative lookups)
    {
        let cache = ic.read().unwrap();
        if let Some(entry) = cache.get(icon_name) {
            return entry.clone();
        }
    }

    // Cache miss — look up and load
    let icon = solar_glyph(icon_name, 512)
        .or_else(|| find_icon(icon_name, 512, 1).and_then(|p| image_from_path(&p, (512, 512))));

    ic.write()
        .unwrap()
        .insert(icon_name.to_string(), icon.clone());
    icon
}

/// Look up an icon by name with a specific size, with caching.
///
/// The cache key includes the size to allow different resolutions. A name in
/// the Solar set is its glyph, as in [`named_icon`].
pub fn named_icon_sized(icon_name: &str, size: i32) -> Option<skia::Image> {
    let cache_key = format!("{icon_name}@{size}");
    let ic = icon_cache();

    {
        let cache = ic.read().unwrap();
        if let Some(entry) = cache.get(&cache_key) {
            return entry.clone();
        }
    }

    let scale = crate::app_runner::context::AppContext::scale_factor().max(1);
    let icon = solar_glyph(icon_name, size).or_else(|| {
        find_icon_any_size(icon_name, size, scale).and_then(|p| image_from_path(&p, (size, size)))
    });

    ic.write().unwrap().insert(cache_key, icon.clone());
    icon
}

/// The directory sizes an XDG icon theme actually ships.
const STANDARD_ICON_SIZES: [i32; 10] = [16, 22, 24, 32, 48, 64, 96, 128, 256, 512];

/// Find `icon_name` for a request of `size`, falling back to the sizes a theme
/// is likely to have on disk.
///
/// A theme directory only answers for the sizes it declares, so an in-between
/// request misses icons that plainly exist: hicolor ships ghostty at 16 and 32,
/// and a request for 20 resolves to nothing at all. Callers scale the result
/// into their own rect anyway, so a neighbouring size is always better than no
/// icon. Larger neighbours come first — downscaling beats upscaling.
fn find_icon_any_size(icon_name: &str, size: i32, scale: i32) -> Option<String> {
    if let Some(path) = find_icon(icon_name, size, scale) {
        return Some(path);
    }
    let mut candidates: Vec<i32> = STANDARD_ICON_SIZES
        .into_iter()
        .filter(|&s| s != size)
        .collect();
    candidates.sort_by_key(|&s| (s < size, (s - size).abs()));
    candidates
        .into_iter()
        .find_map(|s| find_icon(icon_name, s, scale))
}

/// Load an icon from a file path with caching.
pub fn cached_file_icon(path: &str, size: i32) -> Option<skia::Image> {
    let cache_key = format!("file:{path}@{size}");
    let ic = icon_cache();

    {
        let cache = ic.read().unwrap();
        if let Some(entry) = cache.get(&cache_key) {
            return entry.clone();
        }
    }

    let icon = image_from_path(path, (size, size));

    ic.write().unwrap().insert(cache_key, icon.clone());
    icon
}

/// Look up the first icon in `names` that the theme actually has, at `size`.
///
/// Callers pass a most-specific-first chain — `["image-png",
/// "image-x-generic"]` — so a theme shipping only generic icons still
/// resolves. The whole chain is cached under one key, including the miss, so a
/// directory listing does not re-walk the theme for every row.
///
/// Unlike [`named_icon_sized`] this never reads `AppContext`, so it is callable
/// from a bare draw closure — which is what lets the compositor draw the same
/// icons server-side.
///
/// A name in the Solar set answers with its glyph, in the ink of a symbolic
/// icon, ahead of the theme; see [`cached_icon_chain_at`] for when it does not.
pub fn cached_icon_chain(names: &[&str], size: i32) -> Option<skia::Image> {
    cached_icon_chain_at(names, size, size)
}

/// The size at which a theme's icons are its full, colourful artwork.
///
/// Themes commonly ship monochrome outline art in their small fixed
/// directories (Fluent's `16/places/folder.svg` is a grey glyph) and the real
/// icon only in `scalable`, whose `MinSize` starts above those. Asking for
/// anything from this size up lands on the scalable tier.
pub const FULL_COLOUR_SIZE: i32 = 64;

/// [`cached_icon_chain`], with the theme lookup size separated from the size
/// the icon is rasterised at.
///
/// A 16px row still wants the colourful icon, just small — so it looks the
/// chain up at [`FULL_COLOUR_SIZE`] and renders that file at 16. Passing the
/// same value for both is the plain [`cached_icon_chain`] behaviour, which is
/// what a caller wants when it does want the theme's small-size art.
///
/// A small-size lookup is a glyph lookup: each name the Solar set has answers
/// with its glyph before the theme is asked for it, and a later name in the
/// chain is only tried when neither has the earlier one. A lookup at
/// [`FULL_COLOUR_SIZE`] or above wants the theme's artwork and skips the set.
pub fn cached_icon_chain_at(names: &[&str], size: i32, lookup_size: i32) -> Option<skia::Image> {
    let glyphs = lookup_size < FULL_COLOUR_SIZE;
    resolve_chain("chain", names, size, lookup_size, |name| {
        glyphs.then(|| solar_glyph(name, size)).flatten()
    })
}

/// [`cached_icon_chain`] for a caller that draws every icon as a glyph.
///
/// The Files sidebar and path bar draw a folder as a place, not as a file
/// type, so here every name the Solar set has, `folder` included, is its
/// glyph, drawn in `color`. Names the set lacks come from the theme as the
/// plain chain would have them, for the caller to tint.
pub fn cached_glyph_chain(names: &[&str], size: i32, color: skia::Color) -> Option<skia::Image> {
    let kind = format!("glyphs#{}", solar::color_key(color));
    resolve_chain(&kind, names, size, size, |name| {
        solar_icon(name, size, SolarStyle::Linear, color)
    })
}

/// The first of `names` that `glyph` or the theme has, cached as one entry.
///
/// `kind` keeps apart chains that resolve the same names differently.
fn resolve_chain(
    kind: &str,
    names: &[&str],
    size: i32,
    lookup_size: i32,
    glyph: impl Fn(&str) -> Option<skia::Image>,
) -> Option<skia::Image> {
    if names.is_empty() {
        return None;
    }
    let cache_key = format!("{kind}:{}@{size}/{lookup_size}", names.join("|"));
    let ic = icon_cache();

    {
        let cache = ic.read().unwrap();
        if let Some(entry) = cache.get(&cache_key) {
            return entry.clone();
        }
    }

    // Deliberately not `find_icon_in_theme`: that one substitutes a generic
    // icon when a name misses, so the first entry in a chain would always
    // "succeed" and the rest would never be consulted.
    let theme = crate::icon_theme::current_icon_theme();
    let icon = names.iter().find_map(|name| {
        glyph(name).or_else(|| {
            exact_icon_in_theme(name, lookup_size, theme.as_deref())
                .and_then(|path| image_from_path(&path, (size, size)))
        })
    });

    ic.write().unwrap().insert(cache_key, icon.clone());
    icon
}

// ---------------------------------------------------------------------------
// Icon theme lookup
// ---------------------------------------------------------------------------

/// Find an icon file path in the XDG icon theme directories.
///
/// Searches the desktop's configured icon theme first (from the portal), then
/// hicolor, then the other standard locations.
///
/// An `icon_name` that is already an absolute path — some desktop entries, and
/// most Waydroid ones, write one — is used as it stands.
pub fn find_icon(icon_name: &str, size: i32, scale: i32) -> Option<String> {
    if icon_name.starts_with('/') {
        return std::path::Path::new(icon_name)
            .is_file()
            .then(|| icon_name.to_string());
    }
    let theme = crate::icon_theme::current_icon_theme();
    find_icon_in_theme(icon_name, size, scale, theme.as_deref())
}

/// Whether the configured icon theme has already been found unparseable.
///
/// One flag for the process: a session has one icon theme, and once the crate
/// has choked on it there is nothing to be gained by handing it the same file
/// again for every icon on screen — it was 37 panics in the first 15 seconds.
static THEME_IS_BROKEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Run a `freedesktop-icons` lookup, surviving a theme it cannot parse.
///
/// The crate `.expect`s its way through `index.theme`: a directory section that
/// declares no `Size=` panics with "Size not found for icon", and themes in the
/// wild ship exactly that (Mkos-Big-Sur has two such sections). An icon is
/// wanted from whatever thread happens to want it — the compositor looks one up
/// while it builds the dock — so left alone a malformed theme is not a missing
/// icon but a dead session.
///
/// A theme that panics once is not handed to the crate again. It is still the
/// user's theme, though, and two bad sections out of thirty-six are no reason
/// to repaint the desktop: the files are looked for in it by hand instead, and
/// only a name it really does not have falls through to the default theme.
fn guarded_lookup(
    icon_name: &str,
    size: i32,
    scale: i32,
    theme_name: Option<&str>,
) -> Option<String> {
    use std::sync::atomic::Ordering;

    let find_at = |theme: Option<&str>, size: i32| {
        let mut lookup = freedesktop_icons::lookup(icon_name)
            .with_size(size.clamp(1, i32::from(u16::MAX)) as u16)
            .with_scale(scale.clamp(1, i32::from(u16::MAX)) as u16);
        if let Some(theme) = theme {
            lookup = lookup.with_theme(theme);
        }
        lookup
            .with_cache()
            .find()
            .map(|path| path.to_string_lossy().into_owned())
    };
    let find = |theme: Option<&str>| largest_at_or_below(size, |s| find_at(theme, s));

    let broken = THEME_IS_BROKEN.load(Ordering::Relaxed);
    if let Some(theme) = theme_name.filter(|_| broken) {
        return by_hand(icon_name, theme, size).or_else(|| find(None));
    }

    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| find(theme_name))) {
        Ok(found) => found,
        Err(_) => {
            let Some(theme) = theme_name else {
                // The default theme itself is the broken one: there is nothing
                // left to fall back to.
                return None;
            };
            if !THEME_IS_BROKEN.swap(true, Ordering::Relaxed) {
                tracing::warn!(
                    theme,
                    "icon theme could not be parsed (a directory in its index.theme \
                     declares no Size=); looking its icons up by hand instead"
                );
            }
            by_hand(icon_name, theme, size).or_else(|| {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| find(None)))
                    .ok()
                    .flatten()
            })
        }
    }
}

/// What [`size_from_path`] answers for a `scalable` directory: an icon drawn
/// at whatever size it is asked for, so no bitmap beats it and no ceiling
/// applies to it.
const SCALABLE: i32 = i32::MAX;

/// The pixel size a themed icon's path implies: the numeric part of its
/// directory (`apps/256`, `256x256/apps`), or no ceiling at all for a
/// `scalable` one. A path with no size in it — `/usr/share/pixmaps` — is left
/// unjudged.
fn size_from_path(path: &str) -> Option<i32> {
    std::path::Path::new(path)
        .components()
        .rev()
        .skip(1)
        .find_map(|component| {
            let part = component.as_os_str().to_str()?;
            if part == "scalable" {
                return Some(SCALABLE);
            }
            part.split(['x', '@']).next()?.parse::<i32>().ok()
        })
}

/// Ask for `wanted`, but settle for the largest size the theme really ships.
///
/// When no directory declares the size asked for, `freedesktop-icons` falls
/// back to its nearest directory — and for the fixed-size directories most
/// themes are built from it ranks that fallback by a signed distance, so every
/// directory scores negative and the *smallest* one wins. A theme whose `apps`
/// stops at 256 therefore answers a request for 512 with its 16px icon, and the
/// dock, which asks big on purpose, draws a smear.
///
/// So walk the standard sizes down from the request and keep the biggest icon
/// at or below it. The first probe that lands in a directory of its own size is
/// the largest there is, so the walk stops there.
///
/// A `scalable` directory ends the walk wherever it turns up: it is drawn at
/// whatever size is asked for, so nothing a bitmap directory holds can beat
/// it. It is the one answer that is *not* held to `wanted`, which is why the
/// ceiling below is checked after it rather than before — a theme that pairs
/// one small bitmap directory with a scalable one (Adwaita's `places` is
/// exactly that) would otherwise have its SVG thrown away for being "too
/// big" and fall back to the bitmap.
fn largest_at_or_below(wanted: i32, find: impl Fn(i32) -> Option<String>) -> Option<String> {
    let first = find(wanted)?;
    let mut best = match size_from_path(&first) {
        Some(found) if found < wanted => (found, first),
        _ => return Some(first),
    };
    for probe in STANDARD_ICON_SIZES
        .into_iter()
        .rev()
        .filter(|&size| size < wanted)
    {
        let Some(path) = find(probe) else { continue };
        let found = size_from_path(&path).unwrap_or(0);
        if found == SCALABLE {
            return Some(path);
        }
        if found > best.0 && found <= wanted {
            best = (found, path);
        }
        if found >= probe {
            break;
        }
    }
    Some(best.1)
}

/// The directories a theme may live in, most specific first.
fn icon_search_roots() -> Vec<std::path::PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = crate::xdg::home() {
        roots.push(home.join(".icons"));
    }
    roots.extend(crate::xdg::data_home().map(|data| data.join("icons")));
    roots.extend(crate::xdg::data_dirs().iter().map(|dir| dir.join("icons")));
    roots
}

/// Find `icon_name` in `theme` without the lookup crate.
///
/// A hand-rolled read of `index.theme`, used only for a theme the crate has
/// already refused: every section is a directory, its `Size=` is a hint, and a
/// section that has none — the very thing that panics — falls back to the size
/// in its own name (`16x16/places`) or is simply tried last. That is the whole
/// difference: a missing size costs this lookup its ordering, not the session.
fn by_hand(icon_name: &str, theme: &str, size: i32) -> Option<String> {
    // A name with a path in it is not a themed icon.
    if icon_name.contains('/') {
        return None;
    }
    let theme_dir = icon_search_roots()
        .into_iter()
        .map(|root| root.join(theme))
        .find(|dir| dir.join("index.theme").is_file())?;
    let index = std::fs::read_to_string(theme_dir.join("index.theme")).ok()?;

    let mut best: Option<(i32, bool, String)> = None;
    let mut section: Option<&str> = None;
    let mut declared: Option<i32> = None;
    // `+ [""]` so the last section is considered like every other one.
    for line in index.lines().chain(std::iter::once("[]")) {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            if let Some(directory) = section.filter(|d| *d != "Icon Theme") {
                let hinted = declared.or_else(|| size_from_directory_name(directory));
                consider_directory(&theme_dir, directory, hinted, icon_name, size, &mut best);
            }
            section = Some(name);
            declared = None;
        } else if let Some(value) = line.strip_prefix("Size=") {
            declared = value.trim().parse().ok();
        }
    }
    best.map(|(_, _, path)| path)
}

/// The size in a directory name like `16x16/places` or `scalable/apps`.
fn size_from_directory_name(directory: &str) -> Option<i32> {
    let head = directory.split('/').next()?;
    head.split(['x', '@']).next()?.parse().ok()
}

/// Keep whichever of this directory's files is the better answer so far.
///
/// Better is: a size at least as big as the one asked for, then the closest to
/// it, then SVG over a bitmap — the dock asks for 512 and wants the largest
/// thing the theme has rather than a 16px icon blown up.
fn consider_directory(
    theme_dir: &std::path::Path,
    directory: &str,
    directory_size: Option<i32>,
    icon_name: &str,
    wanted: i32,
    best: &mut Option<(i32, bool, String)>,
) {
    for extension in ["svg", "png", "xpm"] {
        let candidate = theme_dir
            .join(directory)
            .join(format!("{icon_name}.{extension}"));
        if !candidate.is_file() {
            continue;
        }
        let size = directory_size.unwrap_or(0);
        let is_svg = extension == "svg";
        let score = |size: i32, is_svg: bool| (size.min(wanted), size == wanted, is_svg);
        let replace = best
            .as_ref()
            .is_none_or(|(had, had_svg, _)| score(size, is_svg) > score(*had, *had_svg));
        if replace {
            *best = Some((size, is_svg, candidate.to_string_lossy().into_owned()));
        }
        break;
    }
}

/// Look up exactly this icon name, with no generic substitution on a miss.
///
/// [`find_icon_in_theme`] deliberately falls back to a generic icon so a
/// single lookup never draws an empty square. That behaviour is wrong when the
/// caller has its own fallback chain, so this is the honest form: a miss is a
/// `None`.
pub fn exact_icon_in_theme(icon_name: &str, size: i32, theme_name: Option<&str>) -> Option<String> {
    if icon_name.starts_with('/') {
        return std::path::Path::new(icon_name)
            .is_file()
            .then(|| icon_name.to_string());
    }
    guarded_lookup(icon_name, size, 1, theme_name)
}

/// Find an icon in a specific theme (or the default one if `theme_name` is
/// `None`).
///
/// Backed by `freedesktop-icons`, which builds the theme index once and keeps
/// it. The obvious alternative, xdgkit, re-walks every icon directory on the
/// system for every single lookup — a third of a second each, and twice that
/// for a miss, which is unusable anywhere a screenful of icons is wanted at
/// once. It also missed icons that are plainly there.
pub fn find_icon_in_theme(
    icon_name: &str,
    size: i32,
    scale: i32,
    theme_name: Option<&str>,
) -> Option<String> {
    let lookup = |name: &str| guarded_lookup(name, size, scale, theme_name);

    lookup(icon_name).or_else(|| {
        // A generic icon is better than an empty square — but only for names
        // that are not already the generic ones, or a miss would recurse.
        if icon_name != "application-default-icon" && icon_name != "application-x-executable" {
            lookup("application-default-icon").or_else(|| lookup("application-x-executable"))
        } else {
            None
        }
    })
}

// ---------------------------------------------------------------------------
// Image loading
// ---------------------------------------------------------------------------

/// Load an image from a file path, supporting both SVG and raster formats.
///
/// SVGs are rasterized at the given size using resvg. Raster images are loaded as-is.
pub fn image_from_path(path: &str, size: impl Into<skia::ISize>) -> Option<skia::Image> {
    let image_path = std::path::Path::new(path);

    if image_path.extension().and_then(std::ffi::OsStr::to_str) == Some("svg") {
        let svg_data = std::fs::read(image_path).ok()?;
        svg_image_from_bytes(&svg_data, size.into())
    } else {
        let image_data = std::fs::read(image_path).ok()?;
        skia::Image::from_encoded(skia::Data::new_copy(&image_data))
    }
}

/// Rasterize SVG bytes at the given size using resvg.
///
/// Public so callers can rasterize icons embedded with `include_bytes!` —
/// bundling a fixed, small icon set at compile time sidesteps the runtime
/// resource-path and icon-theme lookups entirely, which matters for icons
/// that must always render (e.g. OSD glyphs) regardless of the compositor's
/// working directory or the desktop's installed icon theme.
pub fn svg_image_from_bytes(svg_data: &[u8], size: skia::ISize) -> Option<skia::Image> {
    let pixmap_size = resvg::tiny_skia::IntSize::from_wh(size.width as u32, size.height as u32)?;

    let options = usvg::Options {
        languages: vec!["en".to_string()],
        dpi: 1.0,
        default_size: usvg::Size::from_wh(pixmap_size.width() as f32, pixmap_size.height() as f32)?,
        ..Default::default()
    };
    let rtree = usvg::Tree::from_data(svg_data, &options).ok()?;
    let svg_size = rtree.size().to_int_size();

    let mut pixmap = resvg::tiny_skia::Pixmap::new(pixmap_size.width(), pixmap_size.height())?;
    let transform = resvg::tiny_skia::Transform::from_scale(
        pixmap_size.width() as f32 / svg_size.width() as f32,
        pixmap_size.height() as f32 / svg_size.height() as f32,
    );
    resvg::render(&rtree, transform, &mut pixmap.as_mut());

    let info = skia::ImageInfo::new(
        (pixmap_size.width() as i32, pixmap_size.height() as i32),
        skia::ColorType::RGBA8888,
        skia::AlphaType::Premul,
        None,
    );
    skia::images::raster_from_data(
        &info,
        skia::Data::new_copy(pixmap.data()),
        pixmap_size.width() as usize * 4,
    )
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Draw the icon `image` into `dst`, in the canvas's own units.
///
/// An icon rasterised for the canvas's scale — `dst` covering as many device
/// pixels as the image has — is put on whole device pixels and copied 1:1;
/// any other is resampled linearly. Skia's default sampling, nearest, is
/// right only for a 1:1 copy that lands on whole pixels: at a fractional
/// scale half the points fall between two pixels, and a copy sampled there
/// doubles one column and drops the next, breaking thin strokes apart.
pub fn draw_icon(canvas: &skia::Canvas, image: &skia::Image, dst: skia::Rect, paint: &skia::Paint) {
    let size = (image.width() as f32, image.height() as f32);
    match one_to_one(&canvas.local_to_device_as_3x3(), dst, size) {
        Some(snapped) => {
            canvas.draw_image_rect(image, None, snapped, paint);
        }
        None => {
            canvas.draw_image_rect_with_sampling_options(
                image,
                None,
                dst,
                skia::SamplingOptions::new(skia::FilterMode::Linear, skia::MipmapMode::Linear),
                paint,
            );
        }
    }
}

/// `size` points in the canvas's device pixels, for rasterising a glyph sharp.
pub fn device_px(canvas: &skia::Canvas, size: f32) -> i32 {
    let scale = canvas.local_to_device_as_3x3().scale_x().abs().max(1.0);
    (size * scale).round() as i32
}

/// Draws the Linear Solar glyph `name`, `size` points square, centred on `center`.
///
/// The glyph is tinted `color`, its strokes `stroke_width` wide in the set's
/// 24-unit grid ([`LINEAR_STROKE_WIDTH`] is Otto's standard weight), and
/// rasterised at the canvas's scale. Returns `false` when the set is not
/// installed or lacks the glyph, for the caller to draw a stand-in.
pub fn draw_solar_glyph(
    canvas: &skia::Canvas,
    name: &str,
    center: skia::Point,
    size: f32,
    color: skia::Color,
    stroke_width: f32,
) -> bool {
    let Some(image) = solar_icon_with_stroke(
        name,
        device_px(canvas, size),
        SolarStyle::Linear,
        color,
        stroke_width,
    ) else {
        return false;
    };
    let half = size / 2.0;
    let dst = skia::Rect::from_ltrb(
        center.x - half,
        center.y - half,
        center.x + half,
        center.y + half,
    );
    draw_icon(canvas, &image, dst, &skia::Paint::default());
    true
}

/// `dst` moved onto whole device pixels, when `matrix` maps it onto an
/// image of `size` pixels 1:1 — to within the half pixel a size rounded to
/// whole pixels is off by. `None` for any other mapping.
fn one_to_one(matrix: &skia::Matrix, dst: skia::Rect, size: (f32, f32)) -> Option<skia::Rect> {
    if !matrix.is_scale_translate() {
        return None;
    }
    let (device, _) = matrix.map_rect(dst);
    if (device.width() - size.0).abs() > 0.5 || (device.height() - size.1).abs() > 0.5 {
        return None;
    }
    let snapped = skia::Rect::from_xywh(
        (device.center_x() - size.0 / 2.0).round(),
        (device.center_y() - size.1 / 2.0).round(),
        size.0,
        size.1,
    );
    Some(matrix.invert()?.map_rect(snapped).0)
}

#[cfg(test)]
mod tests {
    use skia_safe as skia;

    /// The 1:1 case at 1.5x: a 16-point icon at x = 9 lands on device
    /// x = 13.5, between two pixels, and is moved onto a whole one, its
    /// size kept.
    #[test]
    fn a_one_to_one_icon_lands_on_whole_pixels() {
        let matrix = skia::Matrix::scale((1.5, 1.5));
        let dst = skia::Rect::from_xywh(9.0, 9.0, 16.0, 16.0);
        let snapped = super::one_to_one(&matrix, dst, (24.0, 24.0)).unwrap();
        let (device, _) = matrix.map_rect(snapped);
        assert!((device.left - device.left.round()).abs() < 1e-4);
        assert!((device.top - device.top.round()).abs() < 1e-4);
        assert!((device.width() - 24.0).abs() < 1e-4);
    }

    /// An icon drawn bigger or smaller than its pixels is resampled where
    /// it is, not moved.
    #[test]
    fn a_resampled_icon_is_not_moved() {
        let matrix = skia::Matrix::scale((1.5, 1.5));
        let dst = skia::Rect::from_xywh(9.0, 9.0, 16.0, 16.0);
        assert_eq!(super::one_to_one(&matrix, dst, (16.0, 16.0)), None);
    }

    /// The distinction `cached_icon_chain` depends on: an exact lookup must
    /// report a miss, where `find_icon_in_theme` deliberately substitutes a
    /// generic icon. Without this, the first name in a fallback chain always
    /// "succeeds" and the rest are never consulted.
    #[test]
    fn an_exact_lookup_reports_a_miss() {
        let missing = "otto-kit-no-such-icon-9f3a";
        assert_eq!(
            super::exact_icon_in_theme(missing, 16, None),
            None,
            "exact lookup must not substitute"
        );
    }

    /// A chain falls through to the entry the theme actually has. Skipped where
    /// no icon theme is installed, since that is an environment fact rather
    /// than a defect.
    #[test]
    fn a_chain_falls_through_to_what_exists() {
        let theme = crate::icon_theme::current_icon_theme();
        let Some(known) = ["folder", "text-x-generic", "application-x-executable"]
            .into_iter()
            .find(|n| super::exact_icon_in_theme(n, 16, theme.as_deref()).is_some())
        else {
            return;
        };
        assert!(
            super::cached_icon_chain(&["otto-kit-no-such-icon-9f3a", known], 16).is_some(),
            "the second entry in the chain should have resolved"
        );
    }
}
