//! The window: its setup, its input, and the work it sends off the UI thread.
//!
//! The decode, the page rasteriser, the text layer and the recogniser all
//! block, so each runs on a blocking task and lands in the shared [`Viewer`]
//! under its lock, then wakes the loop. A window showing a still picture is
//! not committing frames, so without the wake nothing would notice.

// Rust guideline compliant 2026-02-21

use std::cell::RefCell;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use otto_kit::components::titlebar::WindowControl;
use otto_kit::components::tooltip::Tooltip;
use otto_kit::components::window::resize;
use otto_kit::prelude::*;
use otto_kit::preview::Preview;
use otto_kit::skia::{Contains, Point};
use otto_kit::watch::{Change, DirWatch};
use otto_kit::CursorShape;
use otto_peek::session::{self as peek, Session, VideoPointer};
use smithay_client_toolkit::seat::keyboard::{KeyEvent, Keysym};
use smithay_client_toolkit::seat::pointer::{PointerEvent, PointerEventKind};
use smithay_client_toolkit::shell::xdg::window::WindowConfigure;
use smithay_client_toolkit::shell::xdg::XdgSurface;
use smithay_client_toolkit::shell::WaylandSurface;
use wayland_client::protocol::wl_keyboard;

use crate::chat::Chat;
use crate::chrome::{self, Tool};
use crate::commands;
use crate::instance::{Documents, Inbox, Request};
use crate::viewer::{KeyOutcome, Stamp, Viewer};
use crate::Shape;
use otto_kit::app_menu::AppMenu;

/// The desktop entry this binary is installed under, and the window's app id.
pub const APP_ID: &str = "otto-preview";
/// The smallest the window may be made, in points.
pub const MIN_W: f32 = 480.0;
pub const MIN_H: f32 = 360.0;
/// The evdev code of the primary button.
const BTN_LEFT: u32 = 0x110;
/// How often the loop turns while something moves on its own.
const FRAME: Duration = Duration::from_millis(16);
/// How often the loop turns while the chat's caret blinks.
const BLINK: Duration = Duration::from_millis(100);

/// The application: a window for each open file.
pub struct PreviewApp {
    docs: Vec<Doc>,
    /// The file this start was asked for, opened once the app is ready.
    first: Option<Request>,
    /// Started with no file: the empty window under the open dialog, until
    /// it is answered. See [`crate::picking`].
    picking: Option<crate::picking::Picking>,
    /// Whether to ask for a file once the app is ready, and what the start
    /// asked for besides.
    pick_first: Option<(bool, Option<String>)>,
    /// The bus connection the pick claimed; held for the life of the
    /// process, as the name goes with it.
    service: Option<zbus::Connection>,
    /// Files asked for by later starts, handed over the bus.
    inbox: Inbox,
    /// The windows' viewers, for the document tools on the bus.
    documents: Documents,
    /// When the loop last turned, for the caret's blink.
    last_update: Instant,
}

/// One file in its window.
/// How often the menus are brought up to date, when nothing was picked.
const MENU_EVERY: Duration = Duration::from_millis(250);

struct Doc {
    viewer: Arc<Mutex<Viewer>>,
    /// The chat beside the document. It stays on the UI thread: its log
    /// holds fonts that may not cross to another, so it is painted into the
    /// viewer's [`Viewer::chat_picture`] for the draw to show.
    chat: Rc<RefCell<Chat>>,
    window: Window,
    /// The file with its links resolved, to tell a second request for it.
    key: PathBuf,
    /// What the opening size is fitted to.
    shape: Shape,
    /// The menu a form field's choices drop down in; built with the window,
    /// as a menu must be (see `DropdownMenu`).
    choices: otto_kit::components::dropdown::DropdownMenu,
    /// The choice made from that menu, waiting for the loop.
    chosen: Rc<std::cell::Cell<Option<(otto_pdf::AnnotId, usize)>>>,
    /// The menu under the markup strip's signature button: the kept
    /// signatures, and new ones. Built with the window, as a menu must be.
    signature_menu: otto_kit::components::dropdown::DropdownMenu,
    /// The row picked from it, waiting for the loop.
    signature_picked: Rc<RefCell<Option<String>>>,
    chat_menu: Rc<otto_agents_kit::log::menu::ChatMenu>,
    /// "Save changes?", built with the window for the same reason.
    confirm: crate::confirm::ConfirmPopup,
    /// The tips of the header's buttons and the markup strip's tools.
    tooltip: Rc<Tooltip>,
    /// The answer to it, waiting for the loop.
    answered: Rc<std::cell::Cell<Option<crate::confirm::Answer>>>,
    /// Whether the first configure has been answered, which is when the
    /// window takes its opening size.
    sized: bool,
    /// Show the chat once the window knows its room: asked for on opening.
    chat_on_configure: bool,
    /// The window's menus in the top bar.
    menu: Option<AppMenu>,
    /// When the menus were last brought up to date.
    menu_at: std::cell::Cell<Instant>,
    /// The file's folder, watched so the file is shown again when something
    /// changes it: an agent, an editor, a script. A folder rather than the
    /// file, because most tools save by writing a new file over the old.
    watch: Option<DirWatch>,
}

impl PreviewApp {
    /// An application that opens `first` when it is ready, and then whatever
    /// arrives in `inbox`.
    pub fn new(first: Request, inbox: Inbox, documents: Documents) -> Self {
        Self {
            docs: Vec::new(),
            first: Some(first),
            picking: None,
            pick_first: None,
            service: None,
            inbox,
            documents,
            last_update: Instant::now(),
        }
    }

    /// An application that asks which file to open when it is ready, with
    /// the chat beside it when `chat`, carrying on `session`.
    pub fn picking(
        chat: bool,
        session: Option<String>,
        inbox: Inbox,
        documents: Documents,
    ) -> Self {
        Self {
            docs: Vec::new(),
            first: None,
            picking: None,
            pick_first: Some((chat, session)),
            service: None,
            inbox,
            documents,
            last_update: Instant::now(),
        }
    }

    /// Move the pick along: open what it chose, or leave when there is
    /// nothing to show.
    fn follow_pick(&mut self) {
        let Some(picking) = self.picking.as_mut() else {
            return;
        };
        let Some(picked) = picking.poll() else {
            return;
        };
        self.picking = None;
        match picked {
            crate::picking::Picked::Open(request, service) => {
                self.service = service;
                if let Err(err) = self.open(request) {
                    tracing::warn!(%err, "could not open the chosen file");
                }
            }
            crate::picking::Picked::Forwarded | crate::picking::Picked::Nothing => {}
        }
    }

    /// Open the file `request` names in a window of its own, or bring
    /// forward the window already showing it.
    fn open(&mut self, request: Request) -> Result<(), Box<dyn std::error::Error>> {
        let key = resolved(&request.path);
        if let Some(doc) = self.docs.iter().find(|doc| doc.key == key) {
            if let Some(session) = request.session {
                doc.chat.borrow_mut().carry_on(session);
            }
            if request.chat {
                doc.show_chat();
            }
            if let Some(surface) = doc.window.surface() {
                AppContext::activate(surface.xdg_window().wl_surface(), request.token);
            }
            return Ok(());
        }
        let shape = Shape::of(&request.path);
        let mut doc = Doc::open(request.path, key, shape)?;
        doc.chat_on_configure = request.chat;
        if let Some(session) = request.session {
            doc.chat.borrow_mut().carry_on(session);
        }
        self.documents
            .lock()
            .unwrap()
            .insert(doc.key.clone(), Arc::clone(&doc.viewer));
        self.docs.push(doc);
        Ok(())
    }

    /// The window holding the keyboard.
    fn focused(&self) -> Option<&Doc> {
        let focus = AppContext::keyboard_focus()?;
        self.docs.iter().find(|doc| {
            doc.window.surface_id().as_ref() == Some(&focus)
                || doc.confirm.surface_id().as_ref() == Some(&focus)
        })
    }

    /// The window under the pointer.
    fn hovered(&self) -> Option<&Doc> {
        self.docs
            .iter()
            .find(|doc| doc.viewer.lock().unwrap().pointer.is_some())
    }
}

/// `path` with its links resolved, or as given when it cannot be.
fn resolved(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

impl Doc {
    /// A window on `path`, sized for `shape`.
    fn open(path: PathBuf, key: PathBuf, shape: Shape) -> Result<Self, Box<dyn std::error::Error>> {
        let chat = Rc::new(RefCell::new(Chat::new(path.clone(), dark())));
        let mut viewer = Viewer::new(path, shape.opening_size(None));
        viewer.signatures = crate::signature::Store::load();
        let (name, (width, height)) = (viewer.name.clone(), viewer.size);
        let viewer = Arc::new(Mutex::new(viewer));
        let mut window = Window::new(&name, width as i32, height as i32)?;
        window.set_min_size(MIN_W as u32, MIN_H as u32);
        // Opaque, and the same ground the preview is drawn on, so a resize
        // that outruns the repaint shows paper rather than the desktop.
        window.set_background(ground(&AppContext::current_theme()));
        // Named after the desktop entry, so the dock and the switcher find
        // `otto-preview.desktop` directly.
        if let Some(surface) = window.surface() {
            surface.xdg_window().set_app_id(APP_ID.to_string());
        }

        let drawn = Arc::clone(&viewer);
        window.on_draw(move |canvas| {
            let theme = AppContext::current_theme();
            let viewer = drawn.lock().unwrap();
            canvas.clear(ground(&theme));
            crate::content::draw(canvas, &viewer, &theme);
            if viewer.chat_open {
                if let Some(picture) = &viewer.chat_picture {
                    if let Some(panel) = viewer.chat_rect() {
                        crate::chat::draw_ground(canvas, panel, &theme);
                    }
                    canvas.draw_picture(picture, None, None);
                }
            }
            chrome::draw(canvas, &viewer, &theme);
            crate::shortcuts::draw(canvas, &viewer, &theme);
            if let Some(card) = &viewer.signature_card {
                card.draw(canvas, viewer.size, &theme, &viewer.signatures);
            }
        });

        let tooltip = Rc::new(Tooltip::new());
        let pointed = Arc::clone(&viewer);
        let pointed_chat = Rc::clone(&chat);
        let pointed_tip = Rc::clone(&tooltip);
        let handle = window.clone();
        let chat_menu = Rc::new(otto_agents_kit::log::menu::ChatMenu::new());
        let pointed_menu = Rc::clone(&chat_menu);
        window.on_pointer_event(move |events| {
            handle_pointer(
                &pointed,
                &pointed_chat,
                &pointed_tip,
                &handle,
                &pointed_menu,
                events,
            )
        });

        // The compositor's close (the dock's, a shortcut's) closes this
        // window, not the application with every other file in it.
        let closed = Arc::clone(&viewer);
        window.on_close_request(move || {
            closed.lock().unwrap().request_close();
            AppContext::request_wakeup();
        });

        AppContext::register_window(window.clone());
        let menu = AppMenu::serve(commands::menus(&viewer.lock().unwrap()));
        if let (Some(menu), Some(surface)) = (menu.as_ref(), window.surface()) {
            menu.attach(surface.wl_surface());
        }
        let watch = key.parent().map(DirWatch::new);
        Ok(Self {
            viewer,
            chat,
            window,
            key,
            shape,
            choices: otto_kit::components::dropdown::DropdownMenu::new(),
            chosen: Rc::new(std::cell::Cell::new(None)),
            signature_menu: otto_kit::components::dropdown::DropdownMenu::new(),
            signature_picked: Rc::new(RefCell::new(None)),
            chat_menu,
            confirm: crate::confirm::ConfirmPopup::new(),
            tooltip,
            answered: Rc::new(std::cell::Cell::new(None)),
            sized: false,
            chat_on_configure: false,
            menu,
            menu_at: std::cell::Cell::new(Instant::now()),
            watch,
        })
    }

    /// Run `command`, from a menu or a key; `serial` is the input that asked.
    fn run(&self, command: commands::Command, serial: u32) {
        let mut viewer = self.viewer.lock().unwrap();
        match command {
            commands::Command::Chat => {
                let resized = viewer.toggle_chat();
                chat_toggled(&viewer, &self.chat, &self.window, resized);
            }
            commands::Command::Shortcuts => viewer.shortcuts_open = !viewer.shortcuts_open,
            commands::Command::Close => viewer.request_close(),
            commands::Command::SaveAs => {
                viewer.commit_editor();
                if viewer.editable() {
                    ask_save_as(Arc::clone(&self.viewer), viewer.path.clone());
                }
            }
            commands::Command::Copy => {
                let chat_text = viewer
                    .chat_open
                    .then(|| self.chat.borrow().selected_text())
                    .flatten();
                if let Some(text) = chat_text.or_else(|| viewer.selected_text()) {
                    otto_kit::clipboard::set_text(&text, serial);
                }
            }
            commands::Command::SelectAll => viewer.select_all(),
            commands::Command::DeleteMark => viewer.dirty |= viewer.marks.undo(),
            commands::Command::DeleteSelection => viewer.delete_selected(),
            commands::Command::NewSignature => viewer.new_signature(),
            commands::Command::SignatureFromPhoto => viewer.signature_from_photo(),
            commands::Command::ManageSignatures => viewer.manage_signatures(),
            command => {
                if let Some(tool) = command.markup_tool() {
                    if viewer.tool_enabled(Tool::Markup) {
                        viewer.pick_tool(tool);
                    }
                } else if let Some(tool) = command.tool() {
                    // A key runs only what the menu and the header offer.
                    if viewer.tool_enabled(tool) {
                        viewer.run_tool(tool);
                    }
                }
            }
        }
        viewer.dirty = false;
        drop(viewer);
        self.redraw();
    }

    /// Run what was picked from the chat's right-click menu.
    fn follow_chat_menu(&self) {
        use otto_agents_kit::log::menu::ChatMenuPick;
        let Some((pick, serial)) = self.chat_menu.take_picked() else {
            return;
        };
        match pick {
            ChatMenuPick::Copy => self.run(commands::Command::Copy, serial),
            ChatMenuPick::SelectAll => {
                self.chat.borrow_mut().select_all();
                self.redraw();
            }
        }
    }

    /// Keep the menus saying what the window can do now, and run what was
    /// picked from them.
    fn follow_menu(&self) {
        let Some(menu) = &self.menu else {
            return;
        };
        let picked = menu.take_picked();
        // A few times a second is soon enough for a menu nobody is looking
        // at; the bar fetches it afresh when it opens.
        if picked.is_empty() && self.menu_at.get().elapsed() < MENU_EVERY {
            return;
        }
        for id in picked {
            if let Some(command) = commands::Command::from_id(&id) {
                self.run(command, AppContext::last_input_serial());
            }
        }
        let chat_selection = self.chat.borrow().selected_text().is_some();
        let mut viewer = self.viewer.lock().unwrap();
        viewer.chat_selection = viewer.chat_open && chat_selection;
        menu.set(commands::menus(&viewer));
        drop(viewer);
        self.menu_at.set(Instant::now());
    }

    /// Repaint the window, with the chat painted afresh.
    fn redraw(&self) {
        paint_chat(
            &mut self.viewer.lock().unwrap(),
            &mut self.chat.borrow_mut(),
        );
        self.window.request_frame();
    }

    /// Decode the file off the UI thread, then recognise its text if it is a
    /// picture with none remembered.
    fn start_decode(&self, path: PathBuf, panel: Rect, scale: f32) {
        let viewer = Arc::clone(&self.viewer);
        tokio::task::spawn_blocking(move || {
            let (name, generation) = {
                let mut viewer = viewer.lock().unwrap();
                viewer.stamp = Stamp::of(&path);
                (viewer.name.clone(), viewer.generation)
            };
            let mut preview = peek::decode_document(&path, panel, scale, 1);
            let video = (path.is_file() && otto_media_kit::player::available())
                .then(|| peek::video_options(panel, scale, true));

            // Words already remembered ride in with the picture; otherwise
            // the picture goes up now and the recogniser follows.
            let recogniser = recogniser();
            let picture = recogniser.is_some()
                && otto_kit::filetype::is_picture_name(&name)
                && matches!(&preview, Preview::Pixels { pixels, .. } if pixels.words.is_empty());
            let mut needs_recognising = false;
            if picture {
                match peek::remembered_words(&path, panel, scale, 1) {
                    Some(words) => {
                        if let Preview::Pixels { pixels, .. } = &mut preview {
                            pixels.words = words;
                        }
                    }
                    None => {
                        needs_recognising =
                            recogniser.as_deref().is_some_and(otto_peek::ocr::available);
                    }
                }
            }

            {
                let mut viewer = viewer.lock().unwrap();
                let mut session = Session::new(preview, name, Rect::new_empty(), Instant::now());
                session.dir = path.parent().map(Path::to_path_buf);
                // Only once the decoder has said what the file is: the player
                // is started on the sniffed type, never on the name.
                if let Some(options) = video {
                    session.attach_video(&path, options, AppContext::request_wakeup);
                }
                if needs_recognising {
                    session.start_recognising(Instant::now());
                }
                if !viewer.land(generation, session) {
                    return;
                }
            }
            AppContext::request_wakeup();
            open_for_editing(&viewer, &path, generation);

            let Some(command) = recogniser.filter(|_| needs_recognising) else {
                return;
            };
            let words = peek::recognise(
                &path,
                panel,
                scale,
                1,
                &command,
                peek::Priority::Interactive,
            );
            {
                let mut viewer = viewer.lock().unwrap();
                if viewer.generation != generation {
                    return;
                }
                match words {
                    Some(words) => viewer.session.attach_words(words),
                    None => viewer.session.stop_recognising(),
                }
                viewer.dirty = true;
            }
            AppContext::request_wakeup();
        });
    }

    /// Fill in an open document: the pages scrolled into view and its text
    /// layer, both off the UI thread.
    fn follow_document(&self) {
        let scale = AppContext::scale_factor().max(1) as f32;
        // The sidebar's thumbnails, small decodes of their own pages.
        // A PDF open for editing is drawn from the document in memory, so
        // its unsaved changes show on every page drawn, not only the ones
        // an edit touched; anything else is rasterised from the file.
        let (thumbs, generation, editing) = {
            let mut viewer = self.viewer.lock().unwrap();
            (
                viewer.thumb_work(scale),
                viewer.generation,
                viewer.editing_doc(),
            )
        };
        let draw = move |path: &Path, page: u32, width: u32| match &editing {
            Some(doc) => crate::editing::draw_page(doc, page as usize - 1, width),
            None => match peek::decode_page(path, page, width) {
                Preview::Pixels { pixels, .. } => Some(pixels),
                _ => None,
            },
        };
        if let Some((requests, path)) = thumbs {
            for request in requests {
                let viewer = Arc::clone(&self.viewer);
                let path = path.clone();
                let draw = draw.clone();
                tokio::task::spawn_blocking(move || {
                    let image = draw(&path, request.page, request.width)
                        .and_then(|pixels| pixels.to_image());
                    viewer
                        .lock()
                        .unwrap()
                        .finish_thumb(generation, request.page, image);
                    AppContext::request_wakeup();
                });
            }
        }
        let work = {
            let mut viewer = self.viewer.lock().unwrap();
            viewer
                .document_work(scale)
                .map(|work| (work, viewer.path.clone(), viewer.decode_panel))
        };
        let Some(((pages, text), path, panel)) = work else {
            return;
        };
        for request in pages {
            let viewer = Arc::clone(&self.viewer);
            let path = path.clone();
            let draw = draw.clone();
            tokio::task::spawn_blocking(move || {
                let pixels = draw(&path, request.page, request.width);
                viewer
                    .lock()
                    .unwrap()
                    .finish_page(generation, request.page, pixels);
                AppContext::request_wakeup();
            });
        }
        if text {
            let viewer = Arc::clone(&self.viewer);
            tokio::task::spawn_blocking(move || {
                let Some((measured, words)) = peek::text_layer(&path, panel, scale) else {
                    return;
                };
                let mut viewer = viewer.lock().unwrap();
                if viewer.generation != generation {
                    return;
                }
                if viewer.session.attach_text_layer(measured, words) {
                    viewer.dirty = true;
                }
                drop(viewer);
                AppContext::request_wakeup();
            });
        }
    }
}

/// Open the PDF the window shows for editing, once its decode has landed:
/// its form and annotations, through PDFium. The document opened before is
/// kept when the file on disk is the one this window saved last, and while
/// it holds changes not yet saved, which reading the file again would lose.
fn open_for_editing(viewer: &Arc<Mutex<Viewer>>, path: &Path, generation: u64) {
    if !is_pdf(path) || !otto_pdf::available() {
        return;
    }
    {
        let mut viewer = viewer.lock().unwrap();
        let keep = viewer.edits_pending();
        if let Some(editing) = &mut viewer.editing {
            if keep || (editing.saved.is_some() && editing.saved == Stamp::of(path)) {
                editing.generation = generation;
                return;
            }
        }
    }
    // Stamped before it is read: a change in between shows as one when it
    // is saved over.
    let stamp = Stamp::of(path);
    let opened = std::fs::read(path)
        .map_err(|err| otto_pdf::Error::Unreadable(err.to_string()))
        .and_then(|bytes| {
            let doc = otto_pdf::Document::open_bytes(path.to_path_buf(), bytes.clone(), None)?;
            Ok((doc, bytes))
        });
    let (doc, bytes) = match opened {
        Ok(opened) => opened,
        Err(err) => {
            tracing::info!(path = %path.display(), %err, "the PDF can't be edited here");
            viewer.lock().unwrap().editing = None;
            return;
        }
    };
    let editing =
        crate::editing::Editing::new(doc, bytes, stamp, generation, Arc::downgrade(viewer));
    let editing = match editing {
        Ok(editing) => editing,
        Err(err) => {
            tracing::warn!(path = %path.display(), %err, "no thread for the PDF's edits");
            return;
        }
    };
    let mut viewer = viewer.lock().unwrap();
    if viewer.generation != generation {
        return;
    }
    viewer.editing = Some(editing);
    viewer.dirty = true;
    drop(viewer);
    AppContext::request_wakeup();
}

/// Ask where to save a copy of `file` on a thread of its own (the dialog
/// blocks), then save there and carry on with that file. The kit wakes the
/// run loop once the answer is in, whatever it is.
fn ask_save_as(viewer: Arc<Mutex<Viewer>>, file: PathBuf) {
    use otto_kit::portal_file_chooser::Outcome;

    let title = otto_kit::t_owned!("studio-save-as-title");
    let answered = Arc::clone(&viewer);
    let spawned = crate::file_dialog::save_as(&file, &title).spawn(move |outcome| {
        let chosen = match outcome {
            Outcome::Chosen(paths) => paths.into_iter().next(),
            Outcome::Dismissed => None,
            Outcome::Failed(why) => {
                tracing::warn!(%why, "no save dialog");
                None
            }
        };
        let mut viewer = answered.lock().unwrap();
        match chosen {
            Some(path) => viewer.save_as(crate::file_dialog::saved_path(path)),
            None => viewer.save_as_dismissed(),
        }
    });
    if let Err(err) = spawned {
        tracing::warn!(%err, "no thread for the save dialog");
        viewer.lock().unwrap().save_as_dismissed();
    }
}

/// The action id of a kept signature's row in the signature menu, before
/// its id.
const SIGNATURE_ROW: &str = "signature:";
/// A kept signature's picture in that menu, in points.
const SIGNATURE_THUMB: (f32, f32) = (132.0, 36.0);

/// The signature button's menu: every kept signature drawn small (at the
/// output's `scale`), the one placed next ticked, then the commands that
/// make and manage them.
pub fn signature_menu_items(
    viewer: &Viewer,
    scale: f32,
) -> Vec<otto_kit::components::menu_item::MenuItem> {
    use otto_kit::components::menu_item::{MenuItem, MenuPicture};
    let current = viewer.signatures.current().map(|saved| saved.id.clone());
    let mut items: Vec<MenuItem> = viewer
        .signatures
        .list()
        .iter()
        .enumerate()
        .map(|(index, saved)| {
            let name = otto_kit::t_owned!("studio-signature-row", number = index + 1);
            let mut row = MenuItem::action(name)
                .with_action_id(format!("{SIGNATURE_ROW}{}", saved.id))
                .with_checked(current.as_deref() == Some(saved.id.as_str()));
            if let Some(image) = saved.ink.thumbnail(SIGNATURE_THUMB, scale) {
                row = row.with_picture(MenuPicture::new(image, SIGNATURE_THUMB).template());
            }
            row
        })
        .collect();
    items.push(MenuItem::separator());
    for command in [
        commands::Command::NewSignature,
        commands::Command::SignatureFromPhoto,
        commands::Command::ManageSignatures,
    ] {
        items.push(
            MenuItem::action(command.label())
                .with_action_id(command.id())
                .with_check_gutter(),
        );
    }
    items
}

/// Ask the portal for the camera, and hand the answer to the photo card.
fn ask_camera(viewer: Arc<Mutex<Viewer>>) {
    let answered = Arc::clone(&viewer);
    let spawned = otto_kit::portal_camera::spawn(move |access| {
        let mut viewer = answered.lock().unwrap();
        if let Some(crate::signature::Card::Photo(photo)) = &mut viewer.signature_card {
            photo.start_camera(access);
        }
        viewer.dirty = true;
    });
    if let Err(err) = spawned {
        tracing::warn!(%err, "no thread to ask for the camera");
        let mut viewer = viewer.lock().unwrap();
        if let Some(crate::signature::Card::Photo(photo)) = &mut viewer.signature_card {
            photo.start_camera(otto_kit::portal_camera::CameraAccess::Failed(
                err.to_string(),
            ));
        }
    }
}

/// The largest picture of a signature read, in bytes.
const PICTURE_LIMIT: u64 = 64 * 1024 * 1024;
/// The longer side a picture of a signature is read at.
const PICTURE_SIDE: u32 = 2400;

/// Ask which picture to take a signature from, and show it on the photo
/// card.
fn ask_picture(viewer: Arc<Mutex<Viewer>>) {
    use otto_kit::portal_file_chooser::Outcome;
    use std::io::Read;

    let title = otto_kit::t_owned!("studio-photo-open-title");
    let answered = Arc::clone(&viewer);
    let spawned = crate::file_dialog::picture(&title).spawn(move |outcome| {
        let path = match outcome {
            Outcome::Chosen(paths) => paths.into_iter().next(),
            Outcome::Dismissed => None,
            Outcome::Failed(why) => {
                tracing::warn!(%why, "no picture dialog");
                None
            }
        };
        let Some(path) = path else {
            return;
        };
        let mut bytes = Vec::new();
        let read = std::fs::File::open(&path)
            .and_then(|file| file.take(PICTURE_LIMIT).read_to_end(&mut bytes));
        let pixels = read
            .ok()
            .and_then(|_| crate::signature::decode_rgba(&bytes, Some(PICTURE_SIDE)));
        let mut viewer = answered.lock().unwrap();
        if let Some(crate::signature::Card::Photo(photo)) = &mut viewer.signature_card {
            match pixels {
                Some(pixels) => photo.set_picture(&pixels),
                None => photo.picture_failed(),
            }
        }
        viewer.dirty = true;
    });
    if let Err(err) = spawned {
        tracing::warn!(%err, "no thread for the picture dialog");
    }
}

/// Whether the file at `path` is a PDF, by its first bytes.
fn is_pdf(path: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 1024];
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let read = file.read(&mut head).unwrap_or(0);
    head[..read].windows(5).any(|window| window == b"%PDF-")
}

/// The recogniser's command line, when recognition is on: the one configured
/// in `files.toml`'s `[peek]` section, else the default.
fn recogniser() -> Option<String> {
    let config = otto_peek::config::load();
    if !config.recognise_text {
        return None;
    }
    let configured = config.recogniser.trim();
    Some(if configured.is_empty() {
        otto_peek::ocr::DEFAULT_COMMAND.to_string()
    } else {
        configured.to_string()
    })
}

/// Hand `target` to the desktop's opener, detached, so whatever it starts
/// outlives this window.
fn xdg_open(target: &OsStr) {
    let spawned = Command::new("xdg-open")
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match spawned {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(err) => tracing::warn!(%err, "could not run xdg-open"),
    }
}

/// The ground under the chrome and the content: Peek's, solid.
///
/// [`otto_kit::preview::background`] is the card material, which is
/// translucent wherever the compositor frosts what lies under a card. Peek
/// floats over a blurred window and wants that; this window is opaque, and a
/// translucent ground lets whatever is behind it show through the margins
/// around a picture.
pub fn ground(theme: &Theme) -> Color {
    let mut solid = theme.clone();
    solid.with_solid_materials(theme.is_dark());
    let color = otto_kit::preview::background(&solid);
    Color::from_rgb(color.r(), color.g(), color.b())
}

/// Tell the compositor the window is opaque everywhere but its rounded
/// corners.
fn apply_opaque_region(window: &Window, (width, height): (f32, f32)) {
    let radius = window.frame_corner_radius();
    window.set_opaque_region(&[
        Rect::from_ltrb(0.0, radius, width, height - radius),
        Rect::from_ltrb(radius, 0.0, width - radius, height),
    ]);
}

/// The first seat, which every press this window acts on came from.
fn seat() -> Option<wayland_client::protocol::wl_seat::WlSeat> {
    AppContext::seat_state().seats().next()
}

/// Whether the colour scheme is dark.
fn dark() -> bool {
    otto_kit::color_scheme::current_color_scheme() == otto_kit::theme::ColorScheme::Dark
}

/// The evdev code of the secondary button.
const BTN_RIGHT: u32 = 0x111;

/// Everything the pointer does over the window.
fn handle_pointer(
    viewer: &Mutex<Viewer>,
    chat: &RefCell<Chat>,
    tooltip: &Tooltip,
    window: &Window,
    chat_menu: &otto_agents_kit::log::menu::ChatMenu,
    events: &[PointerEvent],
) {
    let mut redraw = false;
    for event in events {
        let at = Point::new(event.position.0 as f32, event.position.1 as f32);
        let mut v = viewer.lock().unwrap();
        let panel = v.chat_rect();
        let in_chat = panel.is_some_and(|panel| panel.contains(at));
        let (width, height) = v.size;
        let content = v.content();
        let edge = (!window.is_maximized())
            .then(|| resize::edge_at(Rect::from_wh(width, height), at.x, at.y))
            .flatten();
        match &event.kind {
            PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                v.pointer = Some(at);
                tooltip.hover(window, chrome::tip_at(&v, at));
                let size = v.size;
                if let Some(mut card) = v.signature_card.take() {
                    v.dirty |= card.motion(size, at, &v.signatures);
                    v.signature_card = Some(card);
                    redraw |= std::mem::take(&mut v.dirty);
                    continue;
                }
                if v.strip().is_some() {
                    // The strip's hover is drawn from the pointer.
                    v.dirty = true;
                }
                if v.edit_busy() {
                    v.edit_motion(at);
                    redraw |= std::mem::take(&mut v.dirty);
                    continue;
                }
                if v.chat_resizing {
                    v.resize_chat_to(at.x);
                    redraw |= std::mem::take(&mut v.dirty);
                    continue;
                }
                let control = chrome::control_at(&v, at.x, at.y);
                v.dirty |= v.controls.on_motion(control);
                let tool = v
                    .toolbar()
                    .tool_at(at.x, at.y)
                    .filter(|tool| v.tool_enabled(*tool));
                if tool != v.hovered_tool {
                    v.hovered_tool = tool;
                    v.dirty = true;
                }
                // Always forwarded: a selection or a bar dragged past the
                // content's edge keeps going.
                if v.mark_busy() {
                    v.mark_motion(at);
                } else {
                    v.mark_hover(content.contains(at).then_some(at));
                    v.edit_hover(content.contains(at).then_some(at));
                }
                v.content_pointer(VideoPointer::Motion, at);
                v.sidebar_motion(at);
                let mut chat_cursor = None;
                if let Some(panel) = panel {
                    let (repaint, cursor) = chat.borrow_mut().motion(panel, in_chat.then_some(at));
                    v.dirty |= repaint;
                    chat_cursor = in_chat.then_some(cursor);
                }
                let shape = match edge {
                    Some(edge) if v.drag.is_none() => edge.cursor(),
                    _ if v.drag.is_none() && v.on_chat_edge(at) => CursorShape::ColResize,
                    _ if content.contains(at)
                        && v.drag.is_none()
                        && v.edit_cursor(at).is_some() =>
                    {
                        v.edit_cursor(at).unwrap_or(CursorShape::Default)
                    }
                    _ if content.contains(at) || v.drag.is_some() => v.content_cursor(at),
                    _ => chat_cursor.unwrap_or(CursorShape::Default),
                };
                if shape != v.cursor {
                    v.cursor = shape;
                    crate::cursors::show(shape);
                }
            }
            PointerEventKind::Press {
                button,
                serial,
                time,
            } => {
                tooltip.dismiss();
                // A click anywhere puts the shortcuts sheet away.
                if v.shortcuts_open {
                    v.shortcuts_open = false;
                    redraw = true;
                    continue;
                }
                if *button == BTN_RIGHT
                    && panel.is_some_and(|panel| chat.borrow().over_log(panel, at))
                {
                    let text = chat.borrow().selected_text();
                    if let Some(parent) = window
                        .surface()
                        .map(|surface| surface.xdg_window().xdg_surface().clone())
                    {
                        chat_menu.open(
                            otto_agents_kit::log::menu::MenuParent::Window(&parent),
                            (at.x, at.y),
                            *serial,
                            text.is_some(),
                        );
                    }
                    continue;
                }
                if *button != BTN_LEFT {
                    continue;
                }
                // A press in the window while a question is up, outside its
                // card, is a cancel.
                if v.question.is_some() {
                    v.answer(crate::confirm::Answer::Cancel);
                    redraw = true;
                    continue;
                }
                let size = v.size;
                if let Some(mut card) = v.signature_card.take() {
                    let action = card.press(size, at, &v.signatures);
                    v.signature_card = Some(card);
                    v.card_action(action);
                    redraw = true;
                    continue;
                }
                let clicks = v.count_click(*time, at);
                if let Some(edge) = edge {
                    if let Some(seat) = seat() {
                        window.start_resize(&seat, *serial, edge);
                    }
                    continue;
                }
                if v.on_chat_edge(at) {
                    v.chat_resizing = true;
                    continue;
                }
                let control = chrome::control_at(&v, at.x, at.y);
                if v.controls.on_press(control) {
                    v.dirty = true;
                    continue;
                }
                if v.strip_press(at) {
                    continue;
                }
                if at.y < content.top {
                    // A toolbar button arms on the press and fires on the
                    // release; a disabled one takes the press and does
                    // nothing. Anywhere else in the chrome moves the window.
                    match v.toolbar().tool_at(at.x, at.y) {
                        Some(tool) if v.tool_enabled(tool) => {
                            v.pressed_tool = Some(tool);
                            v.dirty = true;
                        }
                        Some(_) => {}
                        None => {
                            drop(v);
                            if let Some(seat) = seat() {
                                window.titlebar_press(&seat, *serial, at.x, at.y);
                            }
                        }
                    }
                    continue;
                }
                if let Some(panel) = panel.filter(|_| in_chat) {
                    v.dirty |= chat.borrow_mut().press(panel, at, *time, *serial);
                    continue;
                }
                // A press on the document gives it the keyboard back.
                {
                    let mut chat = chat.borrow_mut();
                    v.dirty |= std::mem::replace(&mut chat.focused, false);
                    // What it had selected is no longer what a copy means.
                    v.dirty |= chat.clear_selection();
                }
                if v.sidebar().is_some_and(|sidebar| sidebar.rect.contains(at)) {
                    v.sidebar_press(at);
                    continue;
                }
                // A click on a mark's badge deletes the mark.
                if content.contains(at)
                    && (v.mark_delete_at(at) || v.mark_grab(at) || v.mark_press(at))
                {
                    continue;
                }
                // The form, and the markup tools.
                if content.contains(at) && v.edit_press(at, clicks) {
                    continue;
                }
                v.content_pointer(VideoPointer::Press, at);
                if v.drag.is_some() && v.cursor != CursorShape::Grabbing {
                    v.cursor = CursorShape::Grabbing;
                    AppContext::set_cursor_shape(CursorShape::Grabbing);
                }
            }
            PointerEventKind::Release { button, .. } => {
                if *button != BTN_LEFT {
                    continue;
                }
                if std::mem::take(&mut v.chat_resizing) {
                    // New windows open their panel at this width.
                    crate::chat::remember_width(v.chat_w);
                    continue;
                }
                let control = chrome::control_at(&v, at.x, at.y);
                let armed = v.controls.pressed().is_some();
                let fired = v.controls.on_release(control);
                v.dirty |= armed;
                match fired {
                    Some(WindowControl::Close) => v.request_close(),
                    Some(WindowControl::Minimize) => window.minimize(),
                    Some(WindowControl::Zoom) => window.toggle_maximized(),
                    None => {}
                }
                if let Some(tool) = v.pressed_tool.take() {
                    v.dirty = true;
                    if v.toolbar().tool_at(at.x, at.y) == Some(tool) {
                        if tool == Tool::Chat {
                            let resized = v.toggle_chat();
                            chat_toggled(&v, chat, window, resized);
                        } else {
                            v.run_tool(tool);
                        }
                    }
                }
                if let Some(panel) = panel {
                    v.dirty |= chat.borrow_mut().release(panel, at);
                }
                v.sidebar_release();
                let size = v.size;
                if let Some(mut card) = v.signature_card.take() {
                    let action = card.release(size, at, &v.signatures);
                    v.signature_card = Some(card);
                    v.card_action(action);
                    redraw = true;
                    continue;
                }
                if v.mark_busy() {
                    v.mark_release();
                }
                let link = v.content_pointer(VideoPointer::Release, at);
                v.edit_release();
                if v.cursor == CursorShape::Grabbing {
                    v.cursor = v.content_cursor(at);
                    crate::cursors::show(v.cursor);
                }
                if let Some(link) = link {
                    xdg_open(&link);
                }
            }
            PointerEventKind::Leave { .. } => {
                v.pointer = None;
                tooltip.hover(window, None);
                v.dirty |= v.controls.on_leave();
                if v.hovered_tool.take().is_some() | v.pressed_tool.take().is_some() {
                    v.dirty = true;
                }
                v.content_pointer(VideoPointer::Leave, at);
                v.mark_hover(None);
                v.sidebar_scroll.on_pointer_leave();
                v.dirty |= chat.borrow_mut().leave();
                v.cursor = CursorShape::Default;
            }
            PointerEventKind::Axis {
                horizontal,
                vertical,
                ..
            } => {
                let stop = vertical.stop || horizontal.stop;
                let discrete = vertical.discrete != 0 || horizontal.discrete != 0;
                if in_chat {
                    v.dirty |= chat
                        .borrow_mut()
                        .wheel(vertical.absolute as f32, discrete, stop);
                    redraw |= std::mem::take(&mut v.dirty);
                    continue;
                }
                if v.wheel_goes_to_sidebar(at, stop, discrete) {
                    v.sidebar_wheel(vertical.absolute as f32, stop, discrete);
                    redraw |= std::mem::take(&mut v.dirty);
                    continue;
                }
                v.wheel(
                    horizontal.absolute as f32,
                    vertical.absolute as f32,
                    vertical.stop || horizontal.stop,
                    vertical.discrete != 0 || horizontal.discrete != 0,
                    at,
                );
            }
        }
        redraw |= std::mem::take(&mut v.dirty);
    }
    if redraw {
        paint_chat(&mut viewer.lock().unwrap(), &mut chat.borrow_mut());
        window.request_frame();
    }
}

/// Attach the marks not yet sent to the message about to go, as files the
/// agent reads and the chat doesn't list.
fn attach_marks(viewer: &mut Viewer, chat: &mut Chat) {
    // The file as it is before the agent hears of it, so there is always a
    // version to come back to.
    viewer.keep_version(None);
    let dir = crate::marks::dir();
    let files = viewer
        .marks
        .export(&viewer.path, &viewer.session.preview, &dir);
    if !files.is_empty() {
        tracing::debug!(path = %viewer.path.display(), count = files.len(), "marks go with the message");
        viewer.dirty = true;
    }
    chat.attach_unlisted(files);
}

/// Paint the chat, when it shows, into the picture the draw puts beside the
/// document. Called before every repaint the chat may have changed for.
fn paint_chat(viewer: &mut Viewer, chat: &mut Chat) {
    chat.pending_marks = viewer.marks.pending();
    viewer.chat_picture = viewer.chat_rect().and_then(|panel| {
        let mut recorder = otto_kit::skia::PictureRecorder::new();
        let canvas = recorder.begin_recording(panel, false);
        chat.draw(canvas, panel, &AppContext::current_theme());
        recorder.finish_recording_as_picture(None)
    });
}

/// The chat was just shown or hidden: a panel shown takes the keyboard, and
/// connects the first time.
fn chat_toggled(
    viewer: &Viewer,
    chat: &RefCell<Chat>,
    window: &Window,
    resized: Option<(f32, f32)>,
) {
    if let Some((width, height)) = resized {
        window.resize(width as i32, height as i32);
        apply_opaque_region(window, (width, height));
    }
    let mut chat = chat.borrow_mut();
    if viewer.chat_open {
        chat.opened();
    } else {
        chat.focused = false;
    }
}

impl Doc {
    /// Answer a configure for this window.
    fn configure(&mut self, configure: WindowConfigure) {
        // The first configure leaves the size to the window unless the window
        // is tiled or maximized, and carries the room a new window has. The
        // opening size is fitted to that room: the size the window was
        // created at only knew the fixed limit.
        let first = !std::mem::replace(&mut self.sized, true);
        let fitted = match (first, configure.new_size, configure.suggested_bounds) {
            (true, (None, None), Some((width, height))) => {
                let (width, height) = self.shape.opening_size(Some((width as f32, height as f32)));
                self.window.resize(width as i32, height as i32);
                Some((width, height))
            }
            _ => None,
        };
        let size = {
            let mut viewer = self.viewer.lock().unwrap();
            if let (Some(width), Some(height)) = configure.new_size {
                viewer.size = (width.get() as f32, height.get() as f32);
            } else if let Some(size) = fitted {
                viewer.size = size;
            }
            viewer.variant = self.window.decoration_variant();
            viewer.active = self.window.is_activated();
            viewer.floating = !self.window.is_maximized()
                && viewer.variant == otto_kit::components::titlebar::DecorationVariant::Floating;
            if let Some((width, height)) = configure.suggested_bounds {
                if width > 0 && height > 0 {
                    viewer.room = Some((width as f32, height as f32));
                }
            }
            viewer.dirty = true;
            viewer.size
        };
        self.window.sync_frame_corners();
        apply_opaque_region(&self.window, size);
        if std::mem::take(&mut self.chat_on_configure) {
            self.show_chat();
        }
        self.redraw();
    }

    /// Show the chat, if it isn't showing.
    fn show_chat(&self) {
        let mut viewer = self.viewer.lock().unwrap();
        if viewer.chat_open {
            return;
        }
        let resized = viewer.toggle_chat();
        chat_toggled(&viewer, &self.chat, &self.window, resized);
        drop(viewer);
        self.redraw();
    }

    /// One turn of the loop: start the decode once the window is
    /// configured, follow the document, and step whatever moves.
    fn update(&self) {
        self.follow_file();
        // The decode waits for the first configure, by which time the window
        // knows its real size and the output's scale.
        let start = {
            let mut viewer = self.viewer.lock().unwrap();
            (!viewer.started && self.window.is_configured()).then(|| {
                viewer.started = true;
                viewer.decode_panel = viewer.content();
                (viewer.path.clone(), viewer.decode_panel)
            })
        };
        if let Some((path, panel)) = start {
            let scale = AppContext::scale_factor().max(1) as f32;
            self.start_decode(path, panel, scale);
        }
        self.follow_document();
        self.follow_edits();
        self.follow_signatures();
        if self.viewer.lock().unwrap().tick() {
            self.window.request_frame();
        }
    }
}

impl Doc {
    /// Follow the edits: show a field's choices when one was pressed, and
    /// take the one picked; ask what a question over the window asks, and
    /// where to save a copy when its answer says to. The edits themselves
    /// run on the document's own queue.
    fn follow_edits(&self) {
        if let Some((field, index)) = self.chosen.take() {
            self.viewer.lock().unwrap().choose(field, index);
        }
        self.follow_confirm();
        let (choices, save_as) = {
            let mut viewer = self.viewer.lock().unwrap();
            let save_as = std::mem::take(&mut viewer.wants_save_as).then(|| viewer.path.clone());
            (viewer.choices.take(), save_as)
        };
        if let Some(file) = save_as {
            ask_save_as(Arc::clone(&self.viewer), file);
        }
        let Some(choices) = choices else {
            return;
        };
        let Some(parent) = self
            .window
            .surface()
            .map(|surface| surface.xdg_window().xdg_surface().clone())
        else {
            return;
        };
        let chosen = Rc::clone(&self.chosen);
        let field = choices.field;
        self.choices.close_now();
        self.choices.open(
            &parent,
            choices.rect,
            AppContext::last_input_serial(),
            &choices.options,
            choices.selected,
            move |index| {
                chosen.set(Some((field, index)));
                AppContext::request_wakeup();
            },
            AppContext::request_wakeup,
        );
    }

    /// Follow the signatures: open the signature button's menu when it was
    /// pressed and run what was picked from it; ask for the camera and for
    /// a picture when the photo card wants them.
    fn follow_signatures(&self) {
        if let Some(picked) = self.signature_picked.borrow_mut().take() {
            match picked.strip_prefix(SIGNATURE_ROW) {
                Some(id) => self.viewer.lock().unwrap().choose_signature(id),
                None => {
                    if let Some(command) = commands::Command::from_id(&picked) {
                        self.run(command, AppContext::last_input_serial());
                    }
                }
            }
            self.redraw();
        }
        let (menu, camera, picture) = {
            let mut viewer = self.viewer.lock().unwrap();
            (
                viewer.signature_menu.take(),
                std::mem::take(&mut viewer.wants_camera),
                std::mem::take(&mut viewer.wants_picture),
            )
        };
        if camera {
            ask_camera(Arc::clone(&self.viewer));
        }
        if picture {
            ask_picture(Arc::clone(&self.viewer));
        }
        let Some(button) = menu else {
            return;
        };
        let Some(parent) = self
            .window
            .surface()
            .map(|surface| surface.xdg_window().xdg_surface().clone())
        else {
            return;
        };
        let scale = AppContext::scale_factor().max(1) as f32;
        let items = signature_menu_items(&self.viewer.lock().unwrap(), scale);
        let picked = Rc::clone(&self.signature_picked);
        self.signature_menu.open_items(
            &parent,
            button,
            AppContext::last_input_serial(),
            items,
            move |id| {
                *picked.borrow_mut() = Some(id.to_owned());
                AppContext::request_wakeup();
            },
            AppContext::request_wakeup,
        );
    }

    /// Follow the file the window was saved as: listed under its new path,
    /// its folder watched, its name on the window.
    fn follow_rename(&mut self, documents: &Documents) {
        let Some(path) = self.viewer.lock().unwrap().renamed.take() else {
            return;
        };
        let mut documents = documents.lock().unwrap();
        documents.remove(&self.key);
        self.key = resolved(&path);
        documents.insert(self.key.clone(), Arc::clone(&self.viewer));
        self.watch = path.parent().map(DirWatch::new);
        let name = self.viewer.lock().unwrap().name.clone();
        self.window.set_title(&name);
        self.redraw();
    }

    /// Show the question the viewer asks while it asks it, and hand its
    /// answer back.
    fn follow_confirm(&self) {
        if let Some(answer) = self.answered.take() {
            self.viewer.lock().unwrap().answer(answer);
            self.redraw();
        }
        let (question, size, name) = {
            let viewer = self.viewer.lock().unwrap();
            (viewer.question.clone(), viewer.size, viewer.name.clone())
        };
        let Some(question) = question else {
            if self.confirm.is_open() {
                self.confirm.close();
            }
            return;
        };
        match self.confirm.question() {
            Some(open) if open == question => return,
            Some(_) => self.confirm.close(),
            None => {}
        }
        let Some(parent) = self
            .window
            .surface()
            .map(|surface| surface.xdg_window().xdg_surface().clone())
        else {
            return;
        };
        let answered = Rc::clone(&self.answered);
        self.confirm.open(
            &parent,
            size,
            question,
            &name,
            AppContext::current_theme(),
            move |answer| {
                answered.set(Some(answer));
                AppContext::request_wakeup();
            },
        );
    }

    /// The marks and the agent session agree: a session carried on here
    /// brings back the marks it kept, and marks changed since are kept with
    /// it, once a stroke or a drag is over.
    fn sync_marks(&self, chat: &mut Chat) {
        let mut viewer = self.viewer.lock().unwrap();
        if let Some(kept) = chat.restored_marks() {
            viewer.marks.restore(&kept);
            chat.marks_restored(&viewer.marks);
            viewer.dirty = true;
            drop(viewer);
            self.window.request_frame();
            return;
        }
        if !viewer.mark_busy() {
            chat.keep_marks(&viewer.marks);
        }
    }

    /// Show the file again when its folder has changed and the file with
    /// it. A file that has gone keeps showing what it was.
    fn follow_file(&self) {
        let Some(watch) = &self.watch else {
            return;
        };
        if watch.take() != Some(Change::Modified) {
            return;
        }
        let mut viewer = self.viewer.lock().unwrap();
        // The window's own save, seen before it has finished saying so, or
        // changes not yet saved, which reading the file again would lose: a
        // save asks first before it replaces a file changed on disk.
        if viewer.edits_pending() {
            return;
        }
        let now = Stamp::of(&viewer.path);
        if now.is_none() || now == viewer.stamp {
            return;
        }
        tracing::debug!(path = %viewer.path.display(), "the file changed; reloading");
        viewer.reload();
        viewer.track_version();
        drop(viewer);
        self.window.request_frame();
    }
}

impl App for PreviewApp {
    fn on_app_ready(&mut self, _ctx: &AppContext) -> Result<(), Box<dyn std::error::Error>> {
        if let Some((chat, session)) = self.pick_first.take() {
            self.picking = Some(crate::picking::Picking::open(
                chat,
                session,
                self.inbox.clone(),
                self.documents.clone(),
            )?);
        }
        match self.first.take() {
            Some(first) => self.open(first),
            None => Ok(()),
        }
    }

    fn on_configure(&mut self, _ctx: &AppContext, configure: WindowConfigure, _serial: u32) {
        let Some((id, ..)) = AppContext::current_surface_configure() else {
            return;
        };
        if let Some(picking) = self
            .picking
            .as_ref()
            .filter(|p| p.surface_id() == Some(id.clone()))
        {
            picking.configure(configure);
            return;
        }
        if let Some(doc) = self
            .docs
            .iter_mut()
            .find(|doc| doc.window.surface_id().as_ref() == Some(&id))
        {
            doc.configure(configure);
        }
    }

    fn on_modifiers(&mut self, _ctx: &AppContext, modifiers: Modifiers) {
        for doc in &self.docs {
            doc.viewer.lock().unwrap().modifiers = modifiers;
        }
    }

    fn on_key_event(
        &mut self,
        _ctx: &AppContext,
        event: &KeyEvent,
        state: wl_keyboard::KeyState,
        serial: u32,
    ) {
        if state != wl_keyboard::KeyState::Pressed {
            return;
        }
        let Some(doc) = self.focused() else {
            return;
        };
        doc.tooltip.dismiss();
        // Whether the chat's field has the keyboard: the file's undo and redo
        // are then not to be had, so Ctrl+Z typed there never steps the file
        // on disk back.
        let in_chat = {
            let viewer = doc.viewer.lock().unwrap();
            viewer.chat_open && doc.chat.borrow().focused
        };
        {
            let mut viewer = doc.viewer.lock().unwrap();
            let modifiers = viewer.modifiers;
            // A question keeps every key: Return gives its default answer,
            // Escape cancels.
            if let Some(question) = viewer.question.clone() {
                match event.keysym {
                    Keysym::Return | Keysym::KP_Enter => viewer.answer(question.default_answer()),
                    Keysym::Escape => viewer.answer(crate::confirm::Answer::Cancel),
                    _ => {}
                }
                drop(viewer);
                doc.redraw();
                return;
            }
            // A signature card keeps every key; Escape puts it away.
            if viewer.signature_card.is_some() {
                if event.keysym == Keysym::Escape {
                    viewer.card_action(crate::signature::CardAction::Close);
                }
                drop(viewer);
                doc.redraw();
                return;
            }
            // Text selected in the chat is what Cmd+C copies, whoever has the
            // keyboard, before the key means a copy in the document or a stop.
            if (modifiers.ctrl || modifiers.logo)
                && !modifiers.alt
                && !modifiers.shift
                && matches!(event.keysym, Keysym::c | Keysym::C)
                && viewer.chat_open
                && doc.chat.borrow().copy_selected(serial)
            {
                return;
            }
            // Select All with the pointer over the log selects the log, whoever
            // has the keyboard.
            if (modifiers.ctrl || modifiers.logo)
                && !modifiers.alt
                && !modifiers.shift
                && matches!(event.keysym, Keysym::a | Keysym::A)
                && viewer.chat_open
            {
                let over = viewer
                    .pointer
                    .zip(viewer.chat_rect())
                    .is_some_and(|(at, panel)| doc.chat.borrow().over_log(panel, at));
                if over {
                    doc.chat.borrow_mut().select_all();
                    drop(viewer);
                    doc.redraw();
                    return;
                }
            }
            // Text typed into the document, and the keys for what is
            // selected on it, before any of the window's own.
            if !in_chat && !viewer.shortcuts_open && viewer.edit_key(event, serial) {
                drop(viewer);
                doc.redraw();
                return;
            }
            // The shortcuts sheet goes with Escape, and keeps every other key
            // but the window's own from what is under it.
            if viewer.shortcuts_open && event.keysym == Keysym::Escape {
                viewer.shortcuts_open = false;
                drop(viewer);
                doc.redraw();
                return;
            }
            // The chat, the pen, the marks and the sheet, from anywhere.
            if let Some(command) = commands::global_key(event.keysym, modifiers) {
                drop(viewer);
                doc.run(command, serial);
                return;
            }
            if viewer.shortcuts_open {
                return;
            }
            if viewer.chat_open {
                let mut chat = doc.chat.borrow_mut();
                if chat.focused {
                    // The marks not yet sent go with this message, as files
                    // the agent reads and the chat doesn't list.
                    if chat.sends(event) {
                        attach_marks(&mut viewer, &mut chat);
                    }
                    let handled = chat.key(event, modifiers, serial);
                    drop(chat);
                    drop(viewer);
                    if handled {
                        doc.redraw();
                        return;
                    }
                } else if (modifiers.ctrl || modifiers.logo)
                    && matches!(event.keysym, Keysym::c | Keysym::C)
                    && chat.copy(serial)
                {
                    // Text selected in the log, with the document focused.
                    return;
                }
            }
        }
        let modifiers = doc.viewer.lock().unwrap().modifiers;
        if (modifiers.ctrl || modifiers.logo)
            && modifiers.shift
            && matches!(event.keysym, Keysym::s | Keysym::S)
        {
            doc.run(commands::Command::SaveAs, serial);
            return;
        }
        if let Some(command) = commands::document_key(event.keysym, modifiers) {
            if !in_chat {
                doc.run(command, serial);
            }
            return;
        }
        let outcome = doc.viewer.lock().unwrap().key(event.keysym);
        match outcome {
            KeyOutcome::Close => doc.viewer.lock().unwrap().request_close(),
            KeyOutcome::Copy(text) => {
                otto_kit::clipboard::set_text(&text, serial);
            }
            KeyOutcome::Handled | KeyOutcome::Ignored => {}
        }
        if std::mem::take(&mut doc.viewer.lock().unwrap().dirty) {
            doc.redraw();
        }
    }

    fn on_theme_changed(&mut self, _ctx: &AppContext) {
        for doc in &mut self.docs {
            doc.window
                .set_background(ground(&AppContext::current_theme()));
            doc.chat.borrow_mut().set_dark(dark());
            doc.redraw();
        }
    }

    fn on_pointer_pinch_begin(&mut self, _ctx: &AppContext, fingers: u32) {
        let Some(doc) = self.hovered() else {
            return;
        };
        let mut viewer = doc.viewer.lock().unwrap();
        viewer.pinch_base =
            (fingers == 2 && viewer.zoomable()).then_some(viewer.session.zoom.scale);
    }

    fn on_pointer_pinch_update(
        &mut self,
        _ctx: &AppContext,
        dx: f64,
        dy: f64,
        scale: f64,
        _rotation: f64,
    ) {
        let Some(doc) = self.hovered() else {
            return;
        };
        let mut viewer = doc.viewer.lock().unwrap();
        let Some(base) = viewer.pinch_base else {
            return;
        };
        // The pinch reports only how far its focal point has drifted, so it
        // zooms about where the pointer last was.
        let content = viewer.content();
        let origin = viewer
            .pointer
            .unwrap_or_else(|| Point::new(content.center_x(), content.center_y()));
        let focus = (origin.x + dx as f32, origin.y + dy as f32);
        let moved = viewer.zoom_about(base * scale as f32, focus);
        drop(viewer);
        if moved {
            doc.redraw();
        }
    }

    fn on_pointer_pinch_end(&mut self, _ctx: &AppContext, _cancelled: bool) {
        for doc in &self.docs {
            doc.viewer.lock().unwrap().pinch_base = None;
        }
    }

    fn on_update(&mut self, _ctx: &AppContext) {
        self.follow_pick();
        let requests = std::mem::take(&mut *self.inbox.lock().unwrap());
        for request in requests {
            if let Err(err) = self.open(request) {
                tracing::warn!(%err, "could not open a window");
            }
        }
        let documents = &self.documents;
        self.docs.retain(|doc| {
            let closing = doc.viewer.lock().unwrap().closing;
            if closing {
                documents.lock().unwrap().remove(&doc.key);
                doc.tooltip.dismiss();
                doc.window.close();
            }
            !closing
        });
        for doc in &mut self.docs {
            doc.follow_rename(documents);
        }
        // The last window closed is the application closed; the bus name
        // goes with the process, and the next start owns it.
        if self.docs.is_empty() && self.picking.is_none() {
            std::process::exit(0);
        }
        let now = Instant::now();
        let delta = now.duration_since(self.last_update).as_secs_f32();
        self.last_update = now;
        for doc in &self.docs {
            doc.update();
            doc.follow_menu();
            doc.follow_chat_menu();
            {
                let mut viewer = doc.viewer.lock().unwrap();
                if viewer.edit_tick(delta) && std::mem::take(&mut viewer.dirty) {
                    drop(viewer);
                    doc.window.request_frame();
                }
            }
            let mut chat = doc.chat.borrow_mut();
            doc.sync_marks(&mut chat);
            let dictated = chat.follow_dictation();
            if dictated.is_some_and(|followed| followed.send) {
                attach_marks(&mut doc.viewer.lock().unwrap(), &mut chat);
                chat.send_now();
            }
            if chat.pump() | chat.tick(delta) | dictated.is_some() {
                drop(chat);
                doc.redraw();
            }
        }
    }

    fn idle_timeout(&self) -> Option<Duration> {
        if self.docs.iter().any(|doc| {
            let chat = doc.chat.borrow();
            doc.viewer.lock().unwrap().animating() || chat.scrolling() || chat.dictating()
        }) {
            return Some(FRAME);
        }
        self.docs
            .iter()
            .any(|doc| {
                let viewer = doc.viewer.lock().unwrap();
                (viewer.chat_open && doc.chat.borrow().focused) || viewer.edit_animating()
            })
            .then_some(BLINK)
    }

    fn poll_fds(&self) -> Vec<std::os::fd::RawFd> {
        self.docs
            .iter()
            .flat_map(|doc| {
                let chat = doc.chat.borrow();
                [chat.poll_fd(), chat.dictation_fd()]
            })
            .flatten()
            .collect()
    }
}
