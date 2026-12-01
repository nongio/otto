//! A segmented control whose selection is a drop of liquid glass.
//!
//! The control and everything around it are recorded into a picture each
//! frame; the selection is then painted with a Skia runtime shader that
//! samples that picture through a lens: the middle magnifies, the rim bends
//! the content inwards with a little chromatic split, a light frost softens
//! it, and a specular edge catches the light. The pill rides a spring, so it
//! stretches with speed and wobbles as it lands, and swells when pressed.
//!
//! Click a segment, drag the pill, or use Left/Right.
//!
//! ```sh
//! cargo run -p otto-kit --example liquid_glass_segmented
//! ```

use std::sync::{Arc, Mutex};
use std::time::Instant;

use otto_kit::input::keycodes;
use otto_kit::prelude::*;
use skia_safe::{
    gradient_shader, BlurStyle, Contains, Data, FilterMode, MaskFilter, PictureRecorder, Point,
    RRect, RuntimeEffect, Shader, TileMode,
};
use smithay_client_toolkit::seat::pointer::PointerEventKind;
use wayland_client::protocol::wl_keyboard;

const WIDTH: f32 = 560.0;
const HEIGHT: f32 = 300.0;

const SEGMENTS: [&str; 4] = ["Day", "Week", "Month", "Year"];
const TRACK: Rect = Rect {
    left: 80.0,
    top: 150.0,
    right: 480.0,
    bottom: 194.0,
};
const INSET: f32 = 4.0;

const GLASS_SKSL: &str = r#"
uniform shader content;
uniform float4 box;        // l, t, r, b
uniform float radius;
uniform float bevel;       // width of the refracting rim
uniform float refraction;  // displacement at the very edge, in points
uniform float magnify;     // > 1 enlarges what sits under the middle
uniform float dispersion;  // share of the displacement split between channels
uniform float4 tint;       // rgb + strength

float sdf(float2 p) {
    float2 c = (box.xy + box.zw) * 0.5;
    float2 hs = (box.zw - box.xy) * 0.5;
    float r = min(radius, min(hs.x, hs.y));
    float2 q = abs(p - c) - hs + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

float3 tap(float2 p, float2 disp) {
    return float3(
        content.eval(p + disp * (1.0 + dispersion)).r,
        content.eval(p + disp).g,
        content.eval(p + disp * (1.0 - dispersion)).b);
}

half4 main(float2 p) {
    float d = sdf(p);
    float aa = clamp(0.5 - d, 0.0, 1.0);
    if (aa <= 0.0) { return half4(0.0); }

    float2 e = float2(0.75, 0.0);
    float2 n = float2(sdf(p + e.xy) - sdf(p - e.xy), sdf(p + e.yx) - sdf(p - e.yx));
    float nl = length(n);
    n = nl > 0.0001 ? n / nl : float2(0.0);

    // 0 in the flat middle, rising steeply to 1 at the edge: a circular
    // profile, so the rim bends like the shoulder of a drop.
    float inside = clamp(-d / bevel, 0.0, 1.0);
    float k = 1.0 - inside;
    float rim = 1.0 - sqrt(max(1.0 - k * k, 0.0));

    float2 c = (box.xy + box.zw) * 0.5;
    float2 base = c + (p - c) / magnify;
    float2 disp = -n * rim * refraction;
    float3 col = tap(base, disp);

    col = mix(col, tint.rgb, tint.a);
    col *= 1.02;

    // Light from the top left: a bright hairline on the lit edge, a fainter
    // one opposite, and a soft sheen across the rim.
    float2 L = normalize(float2(-0.55, -0.85));
    float lit = max(dot(n, L), 0.0);
    float back = max(dot(n, -L), 0.0);
    float edge = smoothstep(1.6, 0.0, -d);
    float sheen = rim * 0.12;
    col += (edge * 0.7 + sheen) * (0.25 + 0.75 * lit) + edge * back * 0.35;
    // A shade along the inner bottom, where the drop is thickest.
    col -= smoothstep(0.0, 1.0, rim) * max(n.y, 0.0) * 0.06;

    col = clamp(col, 0.0, 1.0);
    return half4(half3(col) * aa, aa);
}
"#;

/// A damped spring towards a target.
#[derive(Clone, Copy)]
struct Spring {
    value: f32,
    velocity: f32,
}

impl Spring {
    fn new(value: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
        }
    }

    fn step(&mut self, target: f32, stiffness: f32, damping_ratio: f32, dt: f32) {
        let damping = 2.0 * stiffness.sqrt() * damping_ratio;
        // Sub-steps keep a stiff spring stable on a slow frame.
        let n = (dt / (1.0 / 240.0)).ceil().max(1.0) as usize;
        let h = dt / n as f32;
        for _ in 0..n {
            let force = -stiffness * (self.value - target) - damping * self.velocity;
            self.velocity += force * h;
            self.value += self.velocity * h;
        }
    }

    fn settled(&self, target: f32) -> bool {
        (self.value - target).abs() < 0.01 && self.velocity.abs() < 0.01
    }
}

struct Ui {
    selected: usize,
    /// The pill's centre.
    x: Spring,
    /// 0 at rest, 1 held.
    lift: Spring,
    pressed: bool,
    /// Where on the pill the drag took hold, from its centre.
    grab: Option<f32>,
    pointer_x: f32,
    last: Instant,
    animating: bool,
}

impl Ui {
    fn new() -> Self {
        Self {
            selected: 0,
            x: Spring::new(segment_center(0)),
            lift: Spring::new(0.0),
            pressed: false,
            grab: None,
            pointer_x: 0.0,
            last: Instant::now(),
            animating: false,
        }
    }

    fn target_x(&self) -> f32 {
        match self.grab {
            Some(grab) => {
                // Free inside the track, rubber-banded past either end.
                let want = self.pointer_x - grab;
                let (lo, hi) = (segment_center(0), segment_center(SEGMENTS.len() - 1));
                let band = |over: f32| over.signum() * 24.0 * (1.0 - (-over.abs() / 60.0).exp());
                if want < lo {
                    lo + band(want - lo)
                } else if want > hi {
                    hi + band(want - hi)
                } else {
                    want
                }
            }
            None => segment_center(self.selected),
        }
    }

    fn lift_target(&self) -> f32 {
        if self.pressed || self.grab.is_some() {
            1.0
        } else {
            0.0
        }
    }

    fn step(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32().min(1.0 / 30.0);
        self.last = now;
        let tx = self.target_x();
        let tl = self.lift_target();
        if self.grab.is_some() {
            self.x.step(tx, 900.0, 0.9, dt);
        } else {
            self.x.step(tx, 380.0, 0.62, dt);
        }
        self.lift.step(tl, 320.0, 0.55, dt);
        self.animating = self.grab.is_some() || !self.x.settled(tx) || !self.lift.settled(tl);
    }

    /// The glass drop: stretched along its motion, squashed across it to keep
    /// its volume, and swollen past the track while held.
    fn pill(&self) -> Rect {
        let seg_w = TRACK.width() / SEGMENTS.len() as f32;
        let base_w = seg_w - 2.0 * INSET;
        let base_h = TRACK.height() - 2.0 * INSET;
        let stretch = (self.x.velocity.abs() * 0.0012).min(0.45);
        let lift = self.lift.value;
        let w = base_w * (1.0 + stretch) * (1.0 + 0.18 * lift);
        let h = base_h * (1.0 - stretch * 0.3) * (1.0 + 0.42 * lift);
        Rect::from_xywh(self.x.value - w / 2.0, TRACK.center_y() - h / 2.0, w, h)
    }
}

fn segment_center(index: usize) -> f32 {
    let seg_w = TRACK.width() / SEGMENTS.len() as f32;
    TRACK.left + seg_w * (index as f32 + 0.5)
}

fn segment_at(x: f32) -> usize {
    let seg_w = TRACK.width() / SEGMENTS.len() as f32;
    (((x - TRACK.left) / seg_w).floor().max(0.0) as usize).min(SEGMENTS.len() - 1)
}

/// Everything under the glass: the backdrop, the copy and the track.
fn draw_content(canvas: &Canvas, ui: &Ui) {
    let bounds = Rect::from_wh(WIDTH, HEIGHT);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_shader(gradient_shader::linear(
        (Point::new(0.0, 0.0), Point::new(WIDTH, HEIGHT)),
        [
            Color::from_rgb(0xFF, 0x8A, 0x65),
            Color::from_rgb(0xC0, 0x4E, 0xC8),
            Color::from_rgb(0x3A, 0x5B, 0xE8),
        ]
        .as_ref(),
        None,
        TileMode::Clamp,
        None,
        None,
    ));
    canvas.draw_rect(bounds, &paint);

    // Soft blobs and stripes, so the refraction has something to bend.
    let mut blob = Paint::default();
    blob.set_anti_alias(true);
    blob.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, 26.0, false));
    blob.set_color(Color::from_argb(0xB0, 0xFF, 0xD1, 0x4D));
    canvas.draw_circle((140.0, 90.0), 70.0, &blob);
    blob.set_color(Color::from_argb(0xA0, 0x2C, 0xE0, 0xC8));
    canvas.draw_circle((440.0, 220.0), 90.0, &blob);
    let mut stripe = Paint::default();
    stripe.set_color(Color::from_argb(0x22, 0xFF, 0xFF, 0xFF));
    for i in 0..14 {
        let x = 20.0 + i as f32 * 40.0;
        canvas.draw_rect(Rect::from_xywh(x, 0.0, 14.0, HEIGHT), &stripe);
    }

    Label::new("Liquid glass")
        .with_style(styles::TITLE_1_EMPHASIZED)
        .with_color(Color::WHITE)
        .centered_at(WIDTH / 2.0, 70.0)
        .render(canvas);
    Label::new("click, drag, or use the arrow keys")
        .with_style(styles::SUBHEADLINE)
        .with_color(Color::from_argb(0xC8, 0xFF, 0xFF, 0xFF))
        .centered_at(WIDTH / 2.0, 102.0)
        .render(canvas);

    let track = RRect::new_rect_xy(TRACK, TRACK.height() / 2.0, TRACK.height() / 2.0);
    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    fill.set_color(Color::from_argb(0x38, 0xFF, 0xFF, 0xFF));
    canvas.draw_rrect(track, &fill);
    let mut hairline = Paint::default();
    hairline.set_anti_alias(true);
    hairline.set_style(skia_safe::paint::Style::Stroke);
    hairline.set_stroke_width(1.0);
    hairline.set_color(Color::from_argb(0x50, 0xFF, 0xFF, 0xFF));
    canvas.draw_rrect(track, &hairline);

    // Labels brighten as the pill passes over them.
    let seg_w = TRACK.width() / SEGMENTS.len() as f32;
    for (i, text) in SEGMENTS.iter().enumerate() {
        let cx = segment_center(i);
        let near = (1.0 - (ui.x.value - cx).abs() / seg_w).clamp(0.0, 1.0);
        let alpha = (0xB0 as f32 + near * (0xFF - 0xB0) as f32) as u8;
        let style = if near > 0.5 {
            styles::HEADLINE_EMPHASIZED
        } else {
            styles::HEADLINE
        };
        Label::new(*text)
            .with_style(style)
            .with_color(Color::from_argb(alpha, 0xFF, 0xFF, 0xFF))
            .centered_at(cx, TRACK.center_y())
            .render(canvas);
    }
}

fn glass_shader(effect: &RuntimeEffect, content: Shader, pill: Rect, lift: f32) -> Option<Shader> {
    let mut uniforms = vec![0u8; effect.uniform_size()];
    let mut set = |name: &str, values: &[f32]| {
        if let Some(u) = effect.uniforms().iter().find(|u| u.name() == name) {
            for (i, v) in values.iter().enumerate() {
                let at = u.offset() + i * 4;
                uniforms[at..at + 4].copy_from_slice(&v.to_ne_bytes());
            }
        }
    };
    set("box", &[pill.left, pill.top, pill.right, pill.bottom]);
    set("radius", &[pill.height() / 2.0]);
    set("bevel", &[pill.height() * (0.32 + 0.08 * lift)]);
    set("refraction", &[9.0 + 7.0 * lift]);
    set("magnify", &[1.08 + 0.14 * lift]);
    set("dispersion", &[0.18 + 0.12 * lift]);
    set("tint", &[1.0, 1.0, 1.0, 0.04]);
    effect.make_shader(Data::new_copy(&uniforms), &[content.into()], None)
}

fn draw(canvas: &Canvas, effect: &RuntimeEffect, ui: &mut Ui) {
    ui.step();

    let bounds = Rect::from_wh(WIDTH, HEIGHT);
    let mut recorder = PictureRecorder::new();
    draw_content(recorder.begin_recording(bounds, false), ui);
    let Some(picture) = recorder.finish_recording_as_picture(Some(&bounds)) else {
        return;
    };
    canvas.draw_picture(&picture, None, None);

    let pill = ui.pill();
    let lift = ui.lift.value.clamp(0.0, 1.5);

    // The drop's shadow grows as it lifts off the track.
    let mut shadow = Paint::default();
    shadow.set_anti_alias(true);
    shadow.set_color(Color::from_argb(
        (40.0 + 50.0 * lift) as u8,
        0x10,
        0x08,
        0x30,
    ));
    shadow.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, 2.0 + 6.0 * lift, false));
    let r = pill.height() / 2.0;
    canvas.draw_rrect(
        RRect::new_rect_xy(pill.with_offset((0.0, 1.5 + 4.0 * lift)), r, r),
        &shadow,
    );

    // What the lens sees, rasterised at the output's own pixel density: a
    // picture shader inside a runtime effect renders at 1x, and the lens
    // would then magnify a blurry copy.
    let Some(content) = snapshot_under(canvas, &picture, pill.with_outset((32.0, 32.0))) else {
        return;
    };
    if let Some(shader) = glass_shader(effect, content, pill, lift) {
        let mut glass = Paint::default();
        glass.set_shader(shader);
        canvas.draw_rect(pill.with_outset((1.0, 1.0)), &glass);
    }
}

/// `picture`'s `region`, drawn into an offscreen surface at the canvas's
/// device scale and handed back as a shader in the canvas's local space.
fn snapshot_under(canvas: &Canvas, picture: &skia_safe::Picture, region: Rect) -> Option<Shader> {
    let region = {
        let mut r = region;
        r.intersect(Rect::from_wh(WIDTH, HEIGHT)).then_some(r)?
    };
    let region = Rect::from_ltrb(
        region.left.floor(),
        region.top.floor(),
        region.right.ceil(),
        region.bottom.ceil(),
    );
    let scale = canvas.local_to_device_as_3x3().scale_x().abs().max(1.0);
    let size = (
        (region.width() * scale).ceil() as i32,
        (region.height() * scale).ceil() as i32,
    );
    let info = skia_safe::ImageInfo::new_n32_premul(size, None);
    let mut surface = canvas.new_surface(&info, None)?;
    let offscreen = surface.canvas();
    offscreen.scale((scale, scale));
    offscreen.translate((-region.left, -region.top));
    offscreen.draw_picture(picture, None, None);
    let image = surface.image_snapshot();
    let mut local = skia_safe::Matrix::translate((region.left, region.top));
    local.pre_scale((1.0 / scale, 1.0 / scale), None);
    image.to_shader(
        (TileMode::Clamp, TileMode::Clamp),
        skia_safe::SamplingOptions::new(FilterMode::Linear, skia_safe::MipmapMode::None),
        &local,
    )
}

struct LiquidGlassApp {
    window: Option<Window>,
    ui: Arc<Mutex<Ui>>,
}

impl App for LiquidGlassApp {
    fn on_app_ready(&mut self, _ctx: &AppContext) -> Result<(), Box<dyn std::error::Error>> {
        let mut window = Window::new("Liquid Glass", WIDTH as i32, HEIGHT as i32)?;
        window.set_background(Color::BLACK);

        {
            let ui = self.ui.clone();
            let effect = RuntimeEffect::make_for_shader(GLASS_SKSL, None)
                .map_err(|e| format!("glass shader: {e}"))?;
            // `on_draw` wants `Send`; the effect is only ever used from the
            // draw closure, on the loop's thread.
            struct Effect(RuntimeEffect);
            unsafe impl Send for Effect {}
            let effect = Effect(effect);
            window.on_draw(move |canvas| {
                let effect = &effect;
                draw(canvas, &effect.0, &mut ui.lock().unwrap());
            });
        }

        {
            let ui = self.ui.clone();
            let window_ref = window.clone();
            window.on_pointer_event(move |events| {
                let mut ui = ui.lock().unwrap();
                for event in events {
                    let (x, y) = (event.position.0 as f32, event.position.1 as f32);
                    ui.pointer_x = x;
                    match event.kind {
                        PointerEventKind::Press { .. } => {
                            let hit = TRACK.with_outset((0.0, 8.0)).contains(Point::new(x, y));
                            if !hit {
                                continue;
                            }
                            ui.pressed = true;
                            let pill = ui.pill();
                            if pill.with_outset((4.0, 4.0)).contains(Point::new(x, y)) {
                                ui.grab = Some(x - ui.x.value);
                            } else {
                                ui.selected = segment_at(x);
                            }
                        }
                        PointerEventKind::Release { .. } | PointerEventKind::Leave { .. } => {
                            if ui.grab.take().is_some() {
                                ui.selected = segment_at(ui.x.value);
                            }
                            ui.pressed = false;
                        }
                        _ => {}
                    }
                }
                ui.last = ui.last.min(Instant::now());
                window_ref.request_frame();
            });
        }

        if let Some(surface) = window.surface() {
            let ui = self.ui.clone();
            let window_ref = window.clone();
            surface.on_frame(move || {
                if ui.lock().unwrap().animating {
                    window_ref.request_frame();
                }
            });
        }

        AppContext::register_window(window.clone());
        window.request_frame();
        self.window = Some(window);
        Ok(())
    }

    fn on_keyboard_event(
        &mut self,
        _ctx: &AppContext,
        key: u32,
        key_state: wl_keyboard::KeyState,
        _serial: u32,
    ) {
        if key_state != wl_keyboard::KeyState::Pressed {
            return;
        }
        let mut ui = self.ui.lock().unwrap();
        match key {
            keycodes::LEFT => ui.selected = ui.selected.saturating_sub(1),
            keycodes::RIGHT => ui.selected = (ui.selected + 1).min(SEGMENTS.len() - 1),
            _ => return,
        }
        if let Some(window) = &self.window {
            window.request_frame();
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tokio::runtime::Runtime::new()?.block_on(async {
        AppRunner::new(LiquidGlassApp {
            window: None,
            ui: Arc::new(Mutex::new(Ui::new())),
        })
        .run()
    })
}
