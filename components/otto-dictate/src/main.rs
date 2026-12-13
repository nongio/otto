//! otto-dictate: dictation as a Wayland input method (proof of concept).
//!
//! Run it once; it binds `zwp_input_method_v2` and waits. `otto-dictate
//! toggle` starts listening in the focused text field, and stops it again;
//! with no field that takes text focused it listens for a request to Ask
//! instead. `otto-dictate ask` always listens for a request to Ask: the
//! island shows what was said and then starts an Ask session.
//!
//! While you speak, a balloon under the caret shows bars moving with your
//! voice and the words heard so far: the words otto-stt's model committed
//! bright, the rest dimmed. A field that doesn't say where its caret is, and
//! a request to Ask, have no balloon: the island shows the words instead.
//! otto-stt listens and recognises, and stops by itself after a pause. The
//! field is not touched until you stop: then otto-stt's final text goes in as
//! one commit.
//!
//! While listening the keyboard is grabbed:
//! - Escape throws the balloon away.
//! - Backspace drops the last committed phrase from the balloon.
//! - Any other key stops listening, like the toggle. The key itself is not
//!   passed on.
//!
//! The language comes from `~/.config/otto/dictation.toml`, which the
//! Settings app's Dictation pane writes, read again each time listening
//! starts; `OTTO_DICTATE_LANGUAGE` overrides it. The model is otto-stt's to
//! pick from the same file.

mod balloon;

// Rust guideline compliant 2026-02-21

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use smithay_client_toolkit::reexports::calloop::channel::{self, Sender};
use smithay_client_toolkit::reexports::calloop::generic::Generic;
use smithay_client_toolkit::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay_client_toolkit::reexports::calloop::EventLoop;
use smithay_client_toolkit::reexports::calloop::{Interest, Mode, PostAction};
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::shm::slot::{Buffer, SlotPool};
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{
    wl_compositor, wl_keyboard, wl_registry, wl_seat, wl_shm, wl_surface,
};
use wayland_client::{delegate_noop, Connection, Dispatch, QueueHandle, WEnum};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_keyboard_grab_v2::{self, ZwpInputMethodKeyboardGrabV2},
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
    zwp_input_method_v2::{self, ZwpInputMethodV2},
    zwp_input_popup_surface_v2::{self, ZwpInputPopupSurfaceV2},
};

use otto_kit::dictation::{App, Bars, Client, Heard};
use otto_kit::dictation_status::ASK_APP;
use otto_kit::protocols::otto_text_cursor_manager_v1::OttoTextCursorManagerV1;
use otto_kit::protocols::otto_text_cursor_v1::{self, OttoTextCursorV1};
use otto_kit::surfaces::scaling_protocols::{
    wp_fractional_scale_v1, WpFractionalScaleManagerV1, WpFractionalScaleV1, WpViewport,
    WpViewporter,
};
use otto_kit::surfaces::Scaling;

use crate::balloon::Balloon;

/// Initial size of the popup's buffer pool; it grows with the balloon.
const POOL_BYTES: usize = 512 * 256 * 4;
/// The popup's surface, drawn at the scale the compositor prefers for it and
/// shown pixel for pixel.
type SurfaceScale = otto_kit::surfaces::ScaledSurface<State>;
/// What the popup is drawn at until the compositor says, in 120ths: 2x, sharp
/// on a HiDPI display and only oversampled on any other, for the frame or so
/// before the preferred scale arrives.
const STAND_IN_SCALE_120: u32 = 240;
/// Frame interval while listening (~24 fps).
const FRAME: Duration = Duration::from_millis(42);
/// Timer interval while idle; only bounds how soon the first frame appears.
const IDLE_TICK: Duration = Duration::from_millis(100);
/// Input methods otto-dictate stays out of the way of, as their names show
/// in the session's input method variables.
const OTHER_INPUT_METHODS: [&str; 8] = [
    "fcitx", "ibus", "kime", "uim", "scim", "nimf", "hime", "gcin",
];

/// Linux evdev key codes the grab reacts to.
const KEY_ESC: u32 = 1;
const KEY_BACKSPACE: u32 = 14;
const KEY_ENTER: u32 = 28;
const KEY_KP_ENTER: u32 = 96;
/// Modifiers and lock keys, which never stop listening: the toggle shortcut
/// itself starts with them.
const MODIFIER_KEYS: [u32; 9] = [29, 97, 42, 54, 56, 100, 125, 126, 58];

/// Where a toggle's words go: into the focused field when otto-dictate holds
/// the seat's input method and a text field has it active (the app enabled
/// text input on it), else to Ask. A field that takes no text never
/// activates the input method, so it counts as no field.
fn route(holds_input_method: bool, field_active: bool) -> Target {
    if holds_input_method && field_active {
        Target::Field
    } else {
        Target::Ask
    }
}

/// What `otto-dictate` is asked over its socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Request {
    /// Start or stop dictating: into the focused field when there is one
    /// that takes text, else a request to Ask.
    Toggle,
    /// Start or stop dictating a request to Ask.
    Ask,
}

impl Request {
    fn parse(line: &str) -> Option<Self> {
        match line {
            "toggle" => Some(Self::Toggle),
            "ask" => Some(Self::Ask),
            _ => None,
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    otto_kit::logging::init("otto_dictate=info");

    if let Some(request) = std::env::args().nth(1) {
        if Request::parse(&request).is_none() {
            return Err(format!("usage: otto-dictate [toggle|ask]; not {request:?}").into());
        }
        let mut stream = UnixStream::connect(socket_path()?)?;
        stream.write_all(format!("{request}\n").as_bytes())?;
        return Ok(());
    }

    tracing::info!("otto-dictate starting");

    let conn = Connection::connect_to_env()?;
    let (globals, event_queue) = registry_queue_init::<State>(&conn)?;
    let qh = event_queue.handle();

    let shm = Shm::bind(&globals, &qh)?;
    let pool = SlotPool::new(POOL_BYTES, &shm)?;
    let compositor: wl_compositor::WlCompositor = globals.bind(&qh, 1..=4, ())?;
    let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=7, ())?;
    let manager: ZwpInputMethodManagerV2 = globals.bind(&qh, 1..=1, ())?;
    // Optional: without them the popup is drawn at the stand-in scale, or at
    // the next whole one, for the compositor to shrink.
    let scaling = Scaling {
        fractional: globals.bind(&qh, 1..=1, ()).ok(),
        viewporter: globals.bind(&qh, 1..=1, ()).ok(),
    };
    // The seat has one input method. One the session set up for typing
    // (IBus, fcitx5) keeps it: dictation in apps is then off, Ask still works.
    let input_method = match other_input_method() {
        Some(other) => {
            tracing::warn!(%other, "another input method is set up; dictation in apps is off");
            None
        }
        None => Some(manager.get_input_method(&seat, &qh, ())),
    };
    // Otto says whether the focused field has a caret to point the balloon
    // at; elsewhere it is taken to have one.
    let text_cursor = globals
        .bind::<OttoTextCursorManagerV1, _, _>(&qh, 1..=1, ())
        .ok()
        .map(|manager| manager.get_text_cursor(&seat, &qh, ()));

    let mut event_loop: EventLoop<State> = EventLoop::try_new()?;
    let handle = event_loop.handle();
    WaylandSource::new(conn.clone(), event_queue).insert(handle.clone())?;

    let (request_tx, request_rx) = channel::channel::<Request>();
    listen_for_requests(request_tx)?;
    handle.insert_source(request_rx, |event, _, state| match event {
        channel::Event::Msg(Request::Toggle) => state.toggle(),
        channel::Event::Msg(Request::Ask) => state.ask(),
        channel::Event::Closed => {}
    })?;

    // otto-stt's client writes a byte here whenever it has news.
    let (wake, wake_tx) = UnixStream::pair()?;
    wake.set_nonblocking(true)?;
    wake_tx.set_nonblocking(true)?;
    handle.insert_source(
        Generic::new(wake.try_clone()?, Interest::READ, Mode::Level),
        |_, _, state| {
            state.on_heard();
            Ok(PostAction::Continue)
        },
    )?;

    handle.insert_source(Timer::from_duration(IDLE_TICK), |_, _, state| {
        TimeoutAction::ToDuration(state.tick())
    })?;

    let mut state = State {
        qh,
        shm,
        pool,
        buffer: None,
        input_method,
        compositor,
        scaling,
        popup: None,
        grab: None,
        pending: Field::default(),
        field: Field::default(),
        serial: 0,
        wake,
        wake_tx: Arc::new(wake_tx),
        listening: None,
        bars: Bars::default(),
        balloon: Balloon::default(),
        _text_cursor: text_cursor,
        caret: true,
    };

    loop {
        event_loop.dispatch(None, &mut state)?;
    }
}

/// The toggle socket, in the user's runtime directory.
///
/// There is no shared fallback such as `/tmp`: a socket there could be bound
/// or connected to by any local user.
fn socket_path() -> Result<PathBuf, String> {
    otto_kit::xdg::runtime_dir()
        .map(|dir| dir.join("otto-dictate.sock"))
        .ok_or_else(|| {
            "XDG_RUNTIME_DIR is not set (and /run/user/<uid> does not exist); \
             otto-dictate needs a private runtime directory for its socket"
                .to_string()
        })
}

/// How long a connection gets to send its request line.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(1);
/// Longest request line read; `toggle\n` is the longest there is.
const REQUEST_BYTES: u64 = 64;

/// Accept requests on a Unix socket, each one a message on `tx`.
fn listen_for_requests(tx: Sender<Request>) -> Result<(), Box<dyn std::error::Error>> {
    let path = socket_path()?;
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let request = read_request(&stream).as_deref().and_then(Request::parse);
            if let Some(request) = request {
                if tx.send(request).is_err() {
                    break;
                }
            }
        }
    });
    Ok(())
}

/// The first line a client sends, trimmed. A client that sends nothing, or
/// never ends its line, is dropped after [`REQUEST_TIMEOUT`] rather than
/// holding up the next one.
fn read_request(stream: &UnixStream) -> Option<String> {
    stream.set_read_timeout(Some(REQUEST_TIMEOUT)).ok()?;
    let mut line = String::new();
    BufReader::new(stream.take(REQUEST_BYTES))
        .read_line(&mut line)
        .ok()?;
    Some(line.trim().to_string())
}

/// The focused text field, as the text-input client describes it.
#[derive(Debug, Default, Clone)]
struct Field {
    active: bool,
    /// The text around the caret, and the caret's byte offset in it.
    surrounding: Option<(String, u32)>,
}

impl Field {
    /// Whether the character before the caret is not a space, so dictated
    /// text needs one in front.
    fn needs_space(&self) -> bool {
        self.surrounding.as_ref().is_some_and(|(text, cursor)| {
            text.get(..*cursor as usize)
                .and_then(|before| before.chars().next_back())
                .is_some_and(|c| !c.is_whitespace())
        })
    }
}

/// One dictation, from toggle on to its final text.
struct Listening {
    service: Client,
    text: Text,
    /// Where the final text goes.
    target: Target,
}

/// Where a dictation's final text goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    /// The focused field, as one commit.
    Field,
    /// A new Ask session.
    Ask,
}

/// What the balloon shows of a dictation, and what goes into the field.
#[derive(Debug, Default)]
struct Text {
    /// otto-stt's settled text as far as it has been heard.
    heard: String,
    /// Whether Backspace took back part of the settled text, so otto-stt's
    /// final text no longer fits the balloon.
    took_back: bool,
    /// Settled text, one entry per piece otto-stt added, so Backspace can
    /// drop the latest.
    chunks: Vec<String>,
    /// Words heard but not settled yet.
    tentative: String,
}

impl Text {
    fn text(&self) -> String {
        self.chunks.concat()
    }

    /// Take in otto-stt's settled text, which only grows: what it adds is a
    /// chunk of its own, so Backspace can take it back.
    fn settle(&mut self, settled: &str) {
        let Some(added) = settled.strip_prefix(self.heard.as_str()) else {
            tracing::debug!(%settled, heard = %self.heard, "settled text changed");
            return;
        };
        let added = if self.chunks.is_empty() {
            added.trim_start()
        } else {
            added
        };
        if !added.is_empty() {
            self.chunks.push(added.to_owned());
        }
        self.heard = settled.to_owned();
    }

    /// otto-stt's tentative text, spaced after what is settled.
    fn set_tentative(&mut self, tentative: &str) {
        let tentative = tentative.trim();
        let glued = tentative.starts_with(|c: char| c.is_ascii_punctuation());
        self.tentative = if tentative.is_empty() || glued || self.chunks.is_empty() {
            tentative.to_owned()
        } else {
            format!(" {tentative}")
        };
    }

    /// Backspace: drop the last settled chunk and what isn't settled yet.
    fn take_back(&mut self) {
        self.tentative.clear();
        self.took_back = true;
        if let Some(chunk) = self.chunks.pop() {
            tracing::debug!(chars = chunk.chars().count(), "take back");
        }
    }

    /// What to commit for otto-stt's final `text`: the text itself, unless
    /// Backspace took some of it back; then what is left in the balloon and
    /// whatever the final text adds after the settled text.
    fn final_text(&self, text: &str) -> String {
        if !self.took_back {
            return text.trim().to_owned();
        }
        let rest = text
            .strip_prefix(self.heard.as_str())
            .map_or_else(|| self.tentative.clone(), str::to_owned);
        format!("{}{rest}", self.text()).trim().to_owned()
    }
}

struct State {
    qh: QueueHandle<State>,
    shm: Shm,
    pool: SlotPool,
    buffer: Option<Buffer>,
    /// `None` when another input method holds the seat.
    input_method: Option<ZwpInputMethodV2>,
    compositor: wl_compositor::WlCompositor,
    /// What scales the popup's buffer to its display.
    scaling: Scaling,
    /// The equaliser's surface, while listening. It is destroyed when the
    /// dictation ends rather than hidden, because Otto keeps showing an
    /// input popup whose buffer is removed.
    popup: Option<(wl_surface::WlSurface, ZwpInputPopupSurfaceV2, SurfaceScale)>,
    /// The keyboard, while listening.
    grab: Option<ZwpInputMethodKeyboardGrabV2>,
    /// The field as announced, applied on the next `done`.
    pending: Field,
    field: Field,
    /// Number of `done` events so far, which every commit must quote.
    serial: u32,
    /// Readable when otto-stt's client has news; `wake_tx` is its other end.
    wake: UnixStream,
    wake_tx: Arc<UnixStream>,
    listening: Option<Listening>,
    bars: Bars,
    balloon: Balloon,
    /// Otto's word on where the caret is, kept alive for its events.
    _text_cursor: Option<OttoTextCursorV1>,
    /// Whether the focused field has a caret to point the balloon at.
    caret: bool,
}

impl State {
    /// Start or stop dictating, wherever the words can go: see [`route`].
    fn toggle(&mut self) {
        if self.listening.is_some() {
            self.stop();
            return;
        }
        match route(self.input_method.is_some(), self.field.active) {
            Target::Field => self.start(),
            Target::Ask => {
                tracing::info!("no text field takes the words; dictating a request to Ask");
                self.listen_for_ask();
            }
        }
    }

    /// Start or stop a request to Ask. It needs no field, and the island
    /// shows the words.
    fn ask(&mut self) {
        if self.listening.is_some() {
            self.stop();
            return;
        }
        self.listen_for_ask();
    }

    fn listen_for_ask(&mut self) {
        self.listen(App::Id(ASK_APP.to_owned()), true, Target::Ask);
    }

    fn start(&mut self) {
        // Without a caret the balloon would point at nothing: the island
        // shows the words.
        let island = !self.caret;
        let Some(input_method) = self.input_method.clone() else {
            return;
        };
        self.listen(App::Focused, island, Target::Field);
        self.grab = Some(input_method.grab_keyboard(&self.qh, ()));
        if island {
            return;
        }
        let surface = self.compositor.create_surface(&self.qh, ());
        let scale = SurfaceScale::new(&surface, &self.scaling, STAND_IN_SCALE_120, &self.qh);
        let popup = input_method.get_input_popup_surface(&surface, &self.qh, ());
        self.popup = Some((surface, popup, scale));
    }

    fn listen(&mut self, app: App, island: bool, target: Target) {
        // Read again for every dictation, so a change in Settings applies
        // without restarting the input method.
        let language = otto_kit::dictation::language();
        tracing::info!(%language, island, ?target, "start listening");
        let service = Client::start(language, Vec::new(), app, island, self.wake_tx.clone());
        self.bars = Bars::default();
        self.listening = Some(Listening {
            service,
            text: Text::default(),
            target,
        });
    }

    /// Stop listening; otto-stt's final text follows.
    fn stop(&mut self) {
        if let Some(listening) = self.listening.as_ref() {
            listening.service.stop();
            self.release_grab();
        }
    }

    /// Escape: throw the balloon away; the field was never touched.
    fn cancel(&mut self) {
        if self.listening.is_some() {
            // Dropping the client cancels the dictation.
            tracing::info!("cancel");
            self.end();
        }
    }

    /// Backspace: drop the last settled phrase and what is not settled yet,
    /// and keep listening from here.
    fn take_back(&mut self) {
        if let Some(listening) = self.listening.as_mut() {
            listening.text.take_back();
        }
    }

    /// Everything otto-stt said since the last look.
    fn on_heard(&mut self) {
        let mut buf = [0u8; 64];
        while matches!((&self.wake).read(&mut buf), Ok(n) if n > 0) {}
        loop {
            let next = self
                .listening
                .as_ref()
                .map(|listening| listening.service.heard.try_recv());
            let Some(Ok(heard)) = next else {
                return;
            };
            match heard {
                Heard::Words { settled, tentative } => {
                    if let Some(listening) = self.listening.as_mut() {
                        let text = &mut listening.text;
                        text.settle(&settled);
                        text.set_tentative(&tentative);
                        tracing::debug!(settled = %text.text(), tentative = %text.tentative, "heard");
                    }
                }
                Heard::Levels(db) => self.bars.step_levels(&db),
                Heard::Finished(text) => {
                    let text = self
                        .listening
                        .as_ref()
                        .map(|listening| listening.text.final_text(&text))
                        .unwrap_or_default();
                    self.commit(text);
                    self.end();
                }
                Heard::Failed(error) => {
                    // Keep what was settled rather than lose it.
                    tracing::error!(%error, "dictation failed");
                    let text = self
                        .listening
                        .as_ref()
                        .map(|listening| listening.text.text().trim().to_owned())
                        .unwrap_or_default();
                    self.commit(text);
                    self.end();
                }
            }
        }
    }

    /// Put `text` into the field as one commit, with a space in front when
    /// the caret follows a word. A request to Ask is the island's to send.
    fn commit(&mut self, text: String) {
        tracing::info!(chars = text.chars().count(), "final");
        tracing::trace!(%text, "final text");
        if text.is_empty() {
            return;
        }
        if self.listening.as_ref().map(|l| l.target) == Some(Target::Ask) {
            // The island holds it up for a moment, then starts Ask on it.
            return;
        }
        let text =
            if self.field.needs_space() && !text.starts_with(|c: char| c.is_ascii_punctuation()) {
                format!(" {text}")
            } else {
                text
            };
        if let Some(input_method) = &self.input_method {
            input_method.commit_string(text);
            input_method.commit(self.serial);
        }
    }

    /// The dictation is over, one way or another.
    fn end(&mut self) {
        self.listening = None;
        self.release_grab();
        self.close_popup();
    }

    fn release_grab(&mut self) {
        if let Some(grab) = self.grab.take() {
            grab.release();
        }
    }

    fn on_key(&mut self, key: u32) {
        match key {
            KEY_ESC => self.cancel(),
            KEY_BACKSPACE => self.take_back(),
            KEY_ENTER | KEY_KP_ENTER => self.stop(),
            key if MODIFIER_KEYS.contains(&key) => {}
            _ => self.stop(),
        }
    }

    /// One timer tick; returns when the next one is due.
    fn tick(&mut self) -> Duration {
        if self.listening.is_none() {
            return IDLE_TICK;
        }
        self.draw_popup();
        FRAME
    }

    fn draw_popup(&mut self) {
        let Some(listening) = self.listening.as_ref() else {
            return;
        };
        let layout = self
            .balloon
            .layout(&listening.text.text(), &listening.text.tentative);
        let Some((_, _, surface_scale)) = self.popup.as_mut() else {
            return;
        };
        let frame = surface_scale.frame((layout.width.ceil() as i32, layout.height.ceil() as i32));
        let scale = frame.factor;
        let (w, h) = frame.size;
        // Reuse the buffer when it is the right size and the compositor has
        // released it; otherwise take a fresh one from the pool.
        let reusable = self.buffer.as_mut().is_some_and(|b| {
            b.height() == h && b.stride() == w * 4 && b.canvas(&mut self.pool).is_some()
        });
        if !reusable {
            match self
                .pool
                .create_buffer(w, h, w * 4, wl_shm::Format::Argb8888)
            {
                Ok((buffer, _)) => self.buffer = Some(buffer),
                Err(error) => {
                    tracing::warn!(%error, "no buffer for the popup");
                    return;
                }
            }
        }
        let (Some(buffer), Some((surface, _, _))) = (self.buffer.as_mut(), self.popup.as_ref())
        else {
            return;
        };
        let Some(canvas) = buffer.canvas(&mut self.pool) else {
            return;
        };
        self.balloon
            .draw(&layout, self.bars.levels(), canvas, w, h, scale);
        if buffer.attach_to(surface).is_ok() {
            surface.damage_buffer(0, 0, w, h);
            surface.commit();
        }
    }

    fn close_popup(&mut self) {
        if let Some((surface, popup, scale)) = self.popup.take() {
            popup.destroy();
            scale.destroy();
            surface.destroy();
        }
    }

    /// The focused field went away: drop the dictation into it.
    fn deactivated(&mut self) {
        if self.listening.as_ref().map(|l| l.target) == Some(Target::Field) {
            tracing::info!("text field lost focus; dictation dropped");
            self.end();
        }
    }
}

impl Dispatch<ZwpInputMethodV2, ()> for State {
    fn event(
        state: &mut Self,
        _: &ZwpInputMethodV2,
        event: zwp_input_method_v2::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwp_input_method_v2::Event::Activate => {
                // Activation resets the field's state.
                state.pending = Field {
                    active: true,
                    surrounding: None,
                };
            }
            zwp_input_method_v2::Event::Deactivate => state.pending.active = false,
            zwp_input_method_v2::Event::SurroundingText { text, cursor, .. } => {
                state.pending.surrounding = Some((text, cursor));
            }
            zwp_input_method_v2::Event::Done => {
                state.serial += 1;
                let was_active = state.field.active;
                state.field = state.pending.clone();
                tracing::debug!(active = state.field.active, serial = state.serial, "done");
                if was_active && !state.field.active {
                    state.deactivated();
                }
            }
            zwp_input_method_v2::Event::Unavailable => {
                // Another input method wants the seat: let it have it, so
                // otto-dictate never takes typing away from IBus or fcitx5.
                tracing::warn!("another input method took the seat; dictation in apps is off");
                state.end();
                state.field = Field::default();
                if let Some(input_method) = state.input_method.take() {
                    input_method.destroy();
                }
            }
            _ => {}
        }
    }
}

/// Otto saying whether the focused field has a caret it knows the place of.
impl Dispatch<OttoTextCursorV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &OttoTextCursorV1,
        event: otto_text_cursor_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            otto_text_cursor_v1::Event::Position { .. } => state.caret = true,
            otto_text_cursor_v1::Event::Unavailable => state.caret = false,
            _ => {}
        }
    }
}

impl Dispatch<ZwpInputMethodKeyboardGrabV2, ()> for State {
    fn event(
        state: &mut Self,
        _: &ZwpInputMethodKeyboardGrabV2,
        event: zwp_input_method_keyboard_grab_v2::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwp_input_method_keyboard_grab_v2::Event::Key {
            key,
            state: WEnum::Value(wl_keyboard::KeyState::Pressed),
            ..
        } = event
        {
            state.on_key(key);
        }
    }
}

impl Dispatch<ZwpInputPopupSurfaceV2, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwpInputPopupSurfaceV2,
        event: zwp_input_popup_surface_v2::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwp_input_popup_surface_v2::Event::TextInputRectangle {
            x,
            y,
            width,
            height,
        } = event
        {
            tracing::trace!(x, y, width, height, "caret rectangle");
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl ShmHandler for State {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

smithay_client_toolkit::delegate_dispatch2!(State);
/// The popup's preferred scale. It is redrawn every frame while it is up, so
/// a new scale needs nothing more than keeping.
impl Dispatch<WpFractionalScaleV1, wl_surface::WlSurface> for State {
    fn event(
        state: &mut Self,
        _: &WpFractionalScaleV1,
        event: wp_fractional_scale_v1::Event,
        surface: &wl_surface::WlSurface,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let wp_fractional_scale_v1::Event::PreferredScale { scale } = event else {
            return;
        };
        if let Some((_, _, surface_scale)) = state.popup.as_mut().filter(|(s, _, _)| s == surface) {
            surface_scale.set_preferred(scale);
        }
    }
}

delegate_noop!(State: ignore WpFractionalScaleManagerV1);
delegate_noop!(State: ignore WpViewporter);
delegate_noop!(State: ignore WpViewport);
delegate_noop!(State: ignore wl_compositor::WlCompositor);
delegate_noop!(State: ignore wl_surface::WlSurface);
delegate_noop!(State: ignore wl_seat::WlSeat);
delegate_noop!(State: ignore ZwpInputMethodManagerV2);
delegate_noop!(State: ignore OttoTextCursorManagerV1);

/// The input method the session set up for typing, if one: a name from
/// [`OTHER_INPUT_METHODS`] in the variables toolkits read to pick one.
fn other_input_method() -> Option<String> {
    [
        "GTK_IM_MODULE",
        "QT_IM_MODULE",
        "XMODIFIERS",
        "SDL_IM_MODULE",
        "INPUT_METHOD",
    ]
    .iter()
    .filter_map(|name| std::env::var(name).ok())
    .find_map(|value| input_method_in(&value))
}

fn input_method_in(value: &str) -> Option<String> {
    let value = value.to_ascii_lowercase();
    OTHER_INPUT_METHODS
        .iter()
        .find(|name| value.contains(*name))
        .map(|name| (*name).to_owned())
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    #[test]
    fn ibus_and_fcitx_are_seen_in_the_input_method_variables() {
        assert_eq!(input_method_in("@im=fcitx").as_deref(), Some("fcitx"));
        assert_eq!(input_method_in("IBus").as_deref(), Some("ibus"));
        assert_eq!(input_method_in("wayland"), None);
    }

    #[test]
    fn settled_text_grows_in_chunks_and_the_final_text_is_committed() {
        let mut text = Text::default();
        text.settle("Remind me");
        text.set_tentative("to go");
        assert_eq!(text.text(), "Remind me");
        assert_eq!(text.tentative, " to go");
        text.settle("Remind me to go shopping.");
        assert_eq!(text.chunks, ["Remind me", " to go shopping."]);
        assert_eq!(
            text.final_text("Remind me to go shopping. Today."),
            "Remind me to go shopping. Today."
        );
    }

    #[test]
    fn after_a_take_back_the_balloon_and_what_follows_are_committed() {
        let mut text = Text::default();
        text.settle("Buy milk.");
        text.settle("Buy milk. And eggs.");
        text.take_back();
        text.settle("Buy milk. And eggs. And bread.");
        assert_eq!(
            text.final_text("Buy milk. And eggs. And bread. Thanks."),
            "Buy milk. And bread. Thanks."
        );
    }

    #[test]
    fn a_request_is_read_without_waiting_for_the_client_to_close() {
        let (mut client, server) = UnixStream::pair().unwrap();
        client.write_all(b"toggle\n").unwrap();
        // `client` stays open: one line is enough.
        assert_eq!(read_request(&server).as_deref(), Some("toggle"));
    }

    #[test]
    fn requests_are_toggle_and_ask() {
        assert_eq!(Request::parse("toggle"), Some(Request::Toggle));
        assert_eq!(Request::parse("ask"), Some(Request::Ask));
        assert_eq!(Request::parse("stop"), None);
    }

    #[test]
    fn a_toggle_types_into_a_focused_field_and_asks_otherwise() {
        assert_eq!(route(true, true), Target::Field);
        assert_eq!(route(true, false), Target::Ask, "no field focused");
        assert_eq!(
            route(false, true),
            Target::Ask,
            "another input method holds the seat"
        );
        assert_eq!(route(false, false), Target::Ask);
    }

    #[test]
    fn a_silent_client_times_out() {
        let (_client, server) = UnixStream::pair().unwrap();
        let started = Instant::now();
        assert_eq!(read_request(&server), None);
        assert!(started.elapsed() < REQUEST_TIMEOUT * 3);
    }
}
