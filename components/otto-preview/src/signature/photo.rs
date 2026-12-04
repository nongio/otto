//! The card that takes a signature from a photo: the camera live on the
//! left, the ink it finds on the right, a slider for how dark ink has to
//! be, and a picture from a file as the other way in.
//!
//! The camera comes through the desktop portal (asked for by the window,
//! which hands the answer to [`Photo::start_camera`]) and plays in
//! otto-media-kit's sandboxed worker; with no camera behind the portal, a
//! capture device is opened directly. Each new frame is shrunk, evened out
//! and thresholded here ([`super::ink`]); Use does the same at full size.

// Rust guideline compliant 2026-02-21

use std::time::{Duration, Instant};

use otto_kit::components::label::Label;
use otto_kit::components::push_button::{self, Press, PushButton, Role};
use otto_kit::components::slider::{self, SliderDrag, SliderInteraction, SliderResponse};
use otto_kit::portal_camera::CameraAccess;
use otto_kit::prelude::*;
use otto_kit::skia::{Contains, FilterMode, Image, MipmapMode, Point, RRect, SamplingOptions};
use otto_kit::typography::styles;
use otto_media_kit::{Camera, Options, Player};

use super::ink::{self, Gray, InkImage};
use super::{CardAction, Ink, Picture, MARGIN, PHOTO_INK, TITLE_H};

/// The card's widest.
const CARD_W: f32 = 660.0;
/// The line under the title.
const HINT_H: f32 = 22.0;
/// The slider's row, and the room its name takes.
const SLIDER_ROW: f32 = 28.0;
const SLIDER_LABEL_W: f32 = 84.0;
/// The longer side a frame is worked on at for the live result.
const PREVIEW_SIDE: u32 = 720;
/// The longer side a signature is kept at.
const KEEP_SIDE: u32 = 1600;
/// The largest frame asked of the camera.
const CAMERA_MAX: (u32, u32) = (1280, 720);
/// How long a camera has to show a first frame before it is given up on.
const START_TIMEOUT: Duration = Duration::from_secs(10);

/// Where the picture comes from.
enum Source {
    /// Waiting for the portal to say whether the camera may be used.
    Asking,
    /// The camera, live.
    Camera(Player),
    /// A picture from a file.
    Picture,
    NoCamera,
    Refused,
    /// The camera never started, or stopped.
    Failed,
}

impl std::fmt::Debug for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Asking => "Asking",
            Self::Camera(_) => "Camera",
            Self::Picture => "Picture",
            Self::NoCamera => "NoCamera",
            Self::Refused => "Refused",
            Self::Failed => "Failed",
        })
    }
}

/// The card's buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Control {
    Choose,
    Cancel,
    Use,
}

impl Control {
    fn label(self) -> String {
        match self {
            Self::Choose => otto_kit::t_owned!("studio-photo-choose"),
            Self::Cancel => otto_kit::t_owned!("studio-signature-cancel"),
            Self::Use => otto_kit::t_owned!("studio-photo-use"),
        }
    }
}

/// The photo card's state.
#[derive(Debug)]
pub struct Photo {
    source: Source,
    /// When the camera was started, to give up on one that shows nothing.
    started: Instant,
    /// The newest camera frame worked on.
    seq: u64,
    /// What the left pane shows: the frame or the picture.
    shown: Option<Image>,
    /// A picture's pixels, grey at the size it is kept at.
    still: Option<Gray>,
    /// The shown frame, grey, evened out and shrunk for the live result.
    prepared: Option<Gray>,
    /// The ink found in it.
    result: Option<Image>,
    /// The slider: 0 keeps every grey, 1 only the darkest ink.
    contrast: f32,
    /// The slider follows each frame's own split until it is moved.
    auto: bool,
    /// A note under the panes: a picture that would not open.
    note: Option<String>,
    slider: SliderDrag,
    press: Press<Control>,
}

impl Default for Photo {
    fn default() -> Self {
        Self::new()
    }
}

/// Where the card's parts are for a window of `size`.
struct Layout {
    card: Rect,
    live: Rect,
    result: Rect,
    slider: Rect,
    slider_label: Rect,
    choose: Rect,
    cancel: Rect,
    use_: Rect,
}

fn layout((width, height): (f32, f32)) -> Layout {
    let card_w = CARD_W.min(width - 2.0 * MARGIN).max(360.0);
    let pane_w = (card_w - 3.0 * MARGIN) / 2.0;
    let pane_h = (pane_w * 0.66).round();
    let card_h = TITLE_H + HINT_H + pane_h + SLIDER_ROW + push_button::HEIGHT + 4.0 * MARGIN;
    let card = Rect::from_xywh(
        ((width - card_w) / 2.0).round(),
        ((height - card_h) / 2.0).max(MARGIN).round(),
        card_w,
        card_h,
    );
    let top = card.top + MARGIN + TITLE_H + HINT_H;
    let live = Rect::from_xywh(card.left + MARGIN, top, pane_w, pane_h);
    let result = Rect::from_xywh(live.right + MARGIN, top, pane_w, pane_h);
    let row = live.bottom + MARGIN;
    let slider_label = Rect::from_xywh(card.left + MARGIN, row, SLIDER_LABEL_W, SLIDER_ROW);
    let slider = Rect::from_ltrb(
        slider_label.right + slider::KNOB_RADIUS,
        row,
        card.right - MARGIN - slider::KNOB_RADIUS,
        row + SLIDER_ROW,
    );
    let (y, h) = (
        card.bottom - MARGIN - push_button::HEIGHT,
        push_button::HEIGHT,
    );
    let wide = |control: Control| push_button::width(&control.label());
    let use_ = Rect::from_xywh(
        card.right - MARGIN - wide(Control::Use),
        y,
        wide(Control::Use),
        h,
    );
    let cancel_w = wide(Control::Cancel);
    let cancel = Rect::from_xywh(use_.left - 8.0 - cancel_w, y, cancel_w, h);
    let choose = Rect::from_xywh(card.left + MARGIN, y, wide(Control::Choose), h);
    Layout {
        card,
        live,
        result,
        slider,
        slider_label,
        choose,
        cancel,
        use_,
    }
}

impl Layout {
    fn control_at(&self, at: Point) -> Option<Control> {
        [
            (Control::Choose, self.choose),
            (Control::Cancel, self.cancel),
            (Control::Use, self.use_),
        ]
        .into_iter()
        .find(|(_, rect)| rect.contains(at))
        .map(|(control, _)| control)
    }

    fn rect(&self, control: Control) -> Rect {
        match control {
            Control::Choose => self.choose,
            Control::Cancel => self.cancel,
            Control::Use => self.use_,
        }
    }
}

/// The slider's place for a threshold: darker ink only toward the right.
fn contrast_of(threshold: u8) -> f32 {
    1.0 - f32::from(threshold) / 255.0
}

fn threshold_of(contrast: f32) -> u8 {
    ((1.0 - contrast.clamp(0.0, 1.0)) * 255.0).round() as u8
}

impl Photo {
    /// A card waiting for the camera.
    pub fn new() -> Self {
        Self {
            source: Source::Asking,
            started: Instant::now(),
            seq: 0,
            shown: None,
            still: None,
            prepared: None,
            result: None,
            contrast: 0.5,
            auto: true,
            note: None,
            slider: SliderDrag::default(),
            press: Press::default(),
        }
    }

    /// The portal answered: show the camera it granted, or a capture device
    /// when it has none to offer, or say why there is no camera. A picture
    /// chosen meanwhile stays.
    pub fn start_camera(&mut self, access: CameraAccess) {
        if !matches!(self.source, Source::Asking) {
            return;
        }
        let camera = match access {
            CameraAccess::Granted(fd) => Some(Camera::PipeWire(fd)),
            CameraAccess::Refused => {
                self.source = Source::Refused;
                return;
            }
            CameraAccess::NoCamera | CameraAccess::Failed(_) => {
                if let CameraAccess::Failed(why) = &access {
                    tracing::info!(%why, "no camera through the portal; trying capture devices");
                }
                otto_media_kit::capture_devices()
                    .into_iter()
                    .next()
                    .map(Camera::Device)
            }
        };
        let Some(camera) = camera else {
            self.source = Source::NoCamera;
            return;
        };
        let options = Options {
            max_width: CAMERA_MAX.0,
            max_height: CAMERA_MAX.1,
            ..Options::default()
        };
        match Player::open_camera(camera, options, otto_kit::AppContext::request_wakeup) {
            Ok(player) => {
                self.source = Source::Camera(player);
                self.started = Instant::now();
            }
            Err(err) => {
                tracing::warn!(%err, "could not start the camera");
                self.source = Source::Failed;
            }
        }
    }

    /// Show `pixels`, a picture of a signature, in the camera's place.
    pub fn set_picture(&mut self, pixels: &InkImage) {
        let Some(gray) = Gray::from_rgb4(pixels.width, pixels.height, &pixels.rgba, true) else {
            self.picture_failed();
            return;
        };
        self.source = Source::Picture;
        self.note = None;
        self.shown = super::rgba_image(pixels.width, pixels.height, &pixels.rgba);
        let still = gray.shrunk(KEEP_SIDE);
        self.show(ink::prepare(&still.shrunk(PREVIEW_SIDE)));
        self.still = Some(still);
    }

    /// Set the slider, as a drag would.
    #[cfg(test)]
    pub fn set_contrast(&mut self, contrast: f32) {
        self.slide(SliderResponse::Changed(contrast));
    }

    /// The picture chosen would not open.
    pub fn picture_failed(&mut self) {
        self.note = Some(otto_kit::t_owned!("studio-photo-picture-failed"));
    }

    /// Work on `prepared` for the result, the slider set from it until it
    /// has been moved.
    fn show(&mut self, prepared: Gray) {
        if self.auto {
            self.contrast = contrast_of(ink::otsu(&prepared));
        }
        self.prepared = Some(prepared);
        self.refresh_result();
    }

    fn refresh_result(&mut self) {
        self.result = self
            .prepared
            .as_ref()
            .and_then(|prepared| ink::extract(prepared, threshold_of(self.contrast), PHOTO_INK))
            .and_then(|found| super::rgba_image(found.width, found.height, &found.rgba));
    }

    /// Take the camera's newest frame, and give up on a camera that shows
    /// none. Returns whether the card changed.
    pub fn tick(&mut self) -> bool {
        let Source::Camera(player) = &self.source else {
            return false;
        };
        let state = player.state();
        if state.playback == otto_media_kit::Playback::Failed
            || (state.frame_seq == 0 && self.started.elapsed() > START_TIMEOUT)
        {
            if let Some(why) = &state.error {
                tracing::warn!(%why, "the camera stopped");
            }
            self.source = Source::Failed;
            return true;
        }
        let Some(frame) = player.frame() else {
            return false;
        };
        if frame.seq == self.seq {
            return false;
        }
        self.seq = frame.seq;
        self.shown = frame.to_image();
        if let Some(gray) = Gray::from_rgb4(frame.width, frame.height, &frame.data, false) {
            self.show(ink::prepare(&gray.shrunk(PREVIEW_SIDE)));
        }
        true
    }

    /// Whether the camera is starting, which wants a clock to give up on it.
    pub fn waiting(&self) -> bool {
        matches!(self.source, Source::Camera(_)) && self.seq == 0
    }

    /// The signature as it would be kept now: the frame or the picture at
    /// full size, at the slider's threshold.
    fn keep(&self) -> Option<Ink> {
        let still = match &self.source {
            Source::Camera(player) => {
                let frame = player.frame()?;
                Gray::from_rgb4(frame.width, frame.height, &frame.data, false)?.shrunk(KEEP_SIDE)
            }
            _ => self.still.clone()?,
        };
        let found = ink::extract(
            &ink::prepare(&still),
            threshold_of(self.contrast),
            PHOTO_INK,
        )?;
        Picture::new(found).map(Ink::Picture)
    }

    /// A press anywhere in a window of `size`.
    pub fn press(&mut self, size: (f32, f32), at: Point) -> CardAction {
        let layout = layout(size);
        if self.prepared.is_some() {
            let response = self.slider.on_pointer_down(
                layout.slider,
                0.0,
                1.0,
                None,
                self.contrast,
                at.x,
                at.y,
            );
            if response != SliderResponse::Ignored {
                self.slide(response);
                return CardAction::None;
            }
        }
        if self.press.press(layout.control_at(at)) {
            return CardAction::None;
        }
        if !layout.card.contains(at) {
            return CardAction::Close;
        }
        CardAction::None
    }

    fn slide(&mut self, response: SliderResponse) {
        if let SliderResponse::Changed(value) = response {
            self.contrast = value;
            self.auto = false;
            self.refresh_result();
        }
    }

    /// The pointer moved. Returns whether the card changed.
    pub fn motion(&mut self, size: (f32, f32), at: Point) -> bool {
        let layout = layout(size);
        if self.slider.is_dragging() {
            let response =
                self.slider
                    .on_pointer_drag(layout.slider, 0.0, 1.0, None, self.contrast, at.x);
            let changed = response != SliderResponse::Ignored;
            self.slide(response);
            return changed;
        }
        self.press.motion(layout.control_at(at))
    }

    /// The button went up at `at`.
    pub fn release(&mut self, size: (f32, f32), at: Point) -> CardAction {
        if self.slider.on_pointer_up() != SliderResponse::Ignored {
            return CardAction::None;
        }
        match self.press.release(layout(size).control_at(at)) {
            Some(Control::Choose) => CardAction::ChoosePicture,
            Some(Control::Cancel) => CardAction::Close,
            Some(Control::Use) => match self.keep() {
                Some(ink) => CardAction::Keep(ink),
                None => CardAction::None,
            },
            None => CardAction::None,
        }
    }

    /// What the left pane says while it has nothing to show.
    fn status(&self) -> Option<String> {
        if self.shown.is_some() {
            return None;
        }
        Some(match self.source {
            Source::Asking => otto_kit::t_owned!("studio-photo-asking"),
            Source::Camera(_) => otto_kit::t_owned!("studio-photo-starting"),
            Source::NoCamera => otto_kit::t_owned!("studio-photo-no-camera"),
            Source::Refused => otto_kit::t_owned!("studio-photo-refused"),
            Source::Failed => otto_kit::t_owned!("studio-photo-failed"),
            Source::Picture => otto_kit::t_owned!("studio-photo-picture-failed"),
        })
    }

    /// Paint the card over a window of `size`.
    pub fn draw(&self, canvas: &Canvas, size: (f32, f32), theme: &Theme) {
        let layout = layout(size);
        super::draw_ground(canvas, size, layout.card, theme);
        super::draw_title(
            canvas,
            otto_kit::t_owned!("studio-photo-title"),
            layout.card,
            theme,
        );
        let hint = self
            .note
            .clone()
            .unwrap_or_else(|| otto_kit::t_owned!("studio-photo-hint"));
        Label::new(hint)
            .with_style(styles::FOOTNOTE)
            .with_color(if self.note.is_some() {
                theme.accent_red
            } else {
                theme.text_secondary
            })
            .with_width(layout.card.width() - 2.0 * MARGIN)
            .centered_on(
                layout.card.left + MARGIN,
                layout.card.top + MARGIN + TITLE_H + HINT_H / 2.0 - 8.0,
            )
            .render(canvas);

        // The camera, or the picture, on a dark ground.
        let pane = RRect::new_rect_xy(layout.live, 8.0, 8.0);
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_color(Color::from_rgb(0x1C, 0x1C, 0x1E));
        canvas.draw_rrect(pane, &paint);
        if let Some(shown) = &self.shown {
            canvas.save();
            canvas.clip_rrect(pane, None, true);
            draw_fitted(canvas, shown, layout.live);
            canvas.restore();
        }
        if let Some(status) = self.status() {
            Label::new(status)
                .with_style(styles::CALLOUT)
                .with_color(Color::from_argb(0xD0, 0xFF, 0xFF, 0xFF))
                .centered_at(layout.live.center_x(), layout.live.center_y())
                .render(canvas);
        }

        // The ink it finds, on paper.
        super::draw_paper(canvas, layout.result);
        match &self.result {
            Some(result) => draw_fitted(canvas, result, layout.result.with_inset((14.0, 14.0))),
            None => {
                Label::new(otto_kit::t_owned!("studio-photo-result-empty"))
                    .with_style(styles::FOOTNOTE)
                    .with_color(Color::from_argb(110, 0, 0, 0))
                    .centered_at(layout.result.center_x(), layout.result.center_y())
                    .render(canvas);
            }
        }

        let ready = self.prepared.is_some();
        Label::new(otto_kit::t_owned!("studio-photo-contrast"))
            .with_style(styles::BODY)
            .with_color(if ready {
                theme.text_primary
            } else {
                theme.text_tertiary
            })
            .centered_on(layout.slider_label.left, layout.slider_label.center_y())
            .render(canvas);
        let interaction = if !ready {
            SliderInteraction::Disabled
        } else if self.slider.is_dragging() {
            SliderInteraction::Pressed
        } else {
            SliderInteraction::Normal
        };
        slider::draw(
            canvas,
            layout.slider,
            self.contrast,
            0.0,
            1.0,
            None,
            interaction,
            theme,
        );

        let held = self.press.shown();
        for (control, role, enabled) in [
            (Control::Choose, Role::Normal, true),
            (Control::Cancel, Role::Normal, true),
            (Control::Use, Role::Default, self.result.is_some()),
        ] {
            push_button::draw(
                canvas,
                layout.rect(control),
                &control.label(),
                PushButton::new(role)
                    .pressed(held == Some(control))
                    .enabled(enabled),
                theme,
            );
        }
    }
}

/// `image` fitted into `rect`, keeping its shape, centred.
fn draw_fitted(canvas: &Canvas, image: &Image, rect: Rect) {
    let (w, h) = (image.width().max(1) as f32, image.height().max(1) as f32);
    let scale = (rect.width() / w).min(rect.height() / h);
    let dst = Rect::from_xywh(
        rect.center_x() - w * scale / 2.0,
        rect.center_y() - h * scale / 2.0,
        w * scale,
        h * scale,
    );
    canvas.draw_image_rect_with_sampling_options(
        image,
        None,
        dst,
        SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear),
        &Paint::default(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture of a dark stroke across light paper.
    fn picture() -> InkImage {
        let (width, height) = (200u32, 100u32);
        let mut rgba = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let ink = (40..160).contains(&x) && (45..52).contains(&y);
                let value = if ink { 30 } else { 235 };
                rgba.extend_from_slice(&[value, value, value, 255]);
            }
        }
        InkImage {
            width,
            height,
            rgba,
        }
    }

    #[test]
    fn a_picture_shows_its_ink_and_is_kept_as_a_picture() {
        let size = (900.0, 700.0);
        let mut photo = Photo::new();
        assert!(photo.result.is_none());
        photo.set_picture(&picture());
        assert!(photo.result.is_some());
        let use_ = layout(size).use_;
        let on_use = Point::new(use_.center_x(), use_.center_y());
        photo.press(size, on_use);
        let CardAction::Keep(Ink::Picture(kept)) = photo.release(size, on_use) else {
            panic!("the signature kept as a picture");
        };
        // Cut to the stroke with a little room.
        assert!(kept.pixels.width < 150 && kept.pixels.height < 40);
    }

    #[test]
    fn moving_the_slider_stops_it_following_the_picture() {
        let size = (900.0, 700.0);
        let mut photo = Photo::new();
        photo.set_picture(&picture());
        let slider = layout(size).slider;
        let at = Point::new(slider.left + slider.width() * 0.9, slider.center_y());
        photo.press(size, at);
        photo.release(size, at);
        assert!(!photo.auto);
        assert!((photo.contrast - 0.9).abs() < 0.02);
        // A refusal is said, and a picture still works after it.
        let mut refused = Photo::new();
        refused.start_camera(CameraAccess::Refused);
        assert_eq!(
            refused.status(),
            Some(otto_kit::t_owned!("studio-photo-refused"))
        );
        assert!(matches!(
            refused.press(size, Point::new(1.0, 1.0)),
            CardAction::Close
        ));
    }

    #[test]
    fn the_slider_and_the_threshold_agree() {
        for threshold in [0u8, 77, 128, 255] {
            assert_eq!(threshold_of(contrast_of(threshold)), threshold);
        }
    }
}
