//! Bounded presentation of an unbounded unread list. History is data, never a
//! hidden stack of Wayland surfaces; only one panel is painted at a time.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{Duration, Instant};

use crate::activity::{Activity, ActivitySource, Priority};

pub const MAX_APPS: usize = 3;
pub const RECENT: Duration = Duration::from_secs(30);
pub const BATCH: Duration = Duration::from_millis(400);
pub const READ: Duration = Duration::from_secs(6);
pub const COOLDOWN: Duration = Duration::from_secs(10);
pub const HISTORY_ID: u64 = u64::MAX;
pub const HISTORY_APP: &str = "org.otto.NotificationHistory";
pub const WIDTH: f32 = 420.0;
pub const HEIGHT: f32 = 340.0;
const HEADER: f32 = 84.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Delivery {
    #[default]
    Announce,
    Silent,
    Muted,
}
impl Delivery {
    fn name(self) -> &'static str {
        match self {
            Self::Announce => "announce",
            Self::Silent => "silent",
            Self::Muted => "muted",
        }
    }
    fn next(self) -> Self {
        match self {
            Self::Announce => Self::Silent,
            Self::Silent => Self::Muted,
            Self::Muted => Self::Announce,
        }
    }
    fn label(self) -> String {
        match self {
            Self::Announce => otto_kit::t_owned!("islands-delivery-announce"),
            Self::Silent => otto_kit::t_owned!("islands-delivery-silent"),
            Self::Muted => otto_kit::t_owned!("islands-delivery-muted"),
        }
    }
}

#[derive(Clone, Default)]
pub struct Settings {
    pub dnd: bool,
    pub apps: BTreeMap<String, Delivery>,
}
impl Settings {
    pub fn delivery(&self, app: &str) -> Delivery {
        self.apps.get(app).copied().unwrap_or_default()
    }
    pub fn announces(&self, a: &Activity) -> bool {
        self.delivery(&a.app_id) == Delivery::Announce
            && (!self.dnd || a.priority == Priority::Critical)
    }
    pub fn load() -> Self {
        let Some(path) = otto_kit::xdg::otto_config_file("notifications.json") else {
            return Self::default();
        };
        let Ok(bytes) = std::fs::read(path) else {
            return Self::default();
        };
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            return Self::default();
        };
        let mut settings = Self {
            dnd: value["do_not_disturb"].as_bool().unwrap_or(false),
            ..Self::default()
        };
        if let Some(apps) = value["apps"].as_object() {
            for (app, value) in apps {
                let delivery = match value.as_str() {
                    Some("silent") => Delivery::Silent,
                    Some("muted") => Delivery::Muted,
                    _ => Delivery::Announce,
                };
                settings.apps.insert(app.clone(), delivery);
            }
        }
        settings
    }
    fn save(&self) {
        let Some(path) = otto_kit::xdg::otto_config_file("notifications.json") else {
            return;
        };
        let apps: BTreeMap<_, _> = self
            .apps
            .iter()
            .map(|(app, delivery)| (app, delivery.name()))
            .collect();
        let value = serde_json::json!({"do_not_disturb": self.dnd, "apps": apps});
        let result = (|| -> std::io::Result<()> {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            otto_kit::fs::write_atomically(&path, value.to_string().as_bytes())
        })();
        if let Err(error) = result {
            tracing::warn!(%error, "could not save notification preferences");
        }
    }
}

/// Stable app order follows the oldest unread item. Only recent, announcing
/// apps occupy the row. Running activities are outside this notification budget.
pub fn projection(
    activities: &[Activity],
    settings: &Settings,
    now: Instant,
    frozen: Option<&[String]>,
) -> Vec<Activity> {
    let mut result: Vec<_> = activities
        .iter()
        .filter(|a| a.source != ActivitySource::Notification && !a.quiet)
        .cloned()
        .collect();
    let mut groups: Vec<(&str, Vec<&Activity>)> = Vec::new();
    let mut group_indices = HashMap::new();
    for a in activities
        .iter()
        .filter(|a| a.source == ActivitySource::Notification)
    {
        let index = *group_indices.entry(a.app_id.as_str()).or_insert_with(|| {
            groups.push((&a.app_id, Vec::new()));
            groups.len() - 1
        });
        groups[index].1.push(a);
    }

    for (app, members) in &groups {
        let latest = members.iter().max_by_key(|a| a.created_at).unwrap();
        let visible = frozen.map_or_else(
            || {
                now.saturating_duration_since(latest.created_at) < RECENT
                    && settings.announces(latest)
            },
            |apps| apps.iter().any(|a| a == app),
        );
        if !visible
            || result
                .iter()
                .filter(|a| a.source == ActivitySource::Notification)
                .count()
                >= MAX_APPS
        {
            continue;
        }
        let mut representative = (*latest).clone();
        representative.id = members[0].id;
        representative.title = app.to_string();
        representative.body.clear();
        representative.actions.clear();
        result.push(representative);
    }
    let count = activities
        .iter()
        .filter(|a| a.source == ActivitySource::Notification && !a.transient)
        .count();
    let hidden = activities
        .iter()
        .filter(|a| {
            a.source == ActivitySource::Notification
                && !a.transient
                && !result
                    .iter()
                    .any(|r| r.source == ActivitySource::Notification && r.app_id == a.app_id)
        })
        .count();
    result.push(Activity {
        id: HISTORY_ID,
        app_id: HISTORY_APP.into(),
        title: otto_kit::t_owned!("a11y-notifications"),
        body: if hidden > 0 {
            format!("+{hidden}")
        } else {
            count.to_string()
        },
        icon: "notifications".into(),
        progress: None,
        timeout_ms: 0,
        priority: Priority::Low,
        live: true,
        quiet: false,
        created_at: now,
        expired: false,
        actions: Vec::new(),
        default_action: None,
        category: None,
        image_path: None,
        transient: false,
        resident: false,
        notification_id: None,
        source: ActivitySource::Internal,
    });
    result
}

#[derive(Default)]
pub struct Center {
    seen: HashMap<u64, Instant>,
    pending: Option<(String, Instant)>,
    cooldown: HashMap<String, Instant>,
    pub panel: Option<Panel>,
    pub hovered: bool,
    next_recent: Option<Instant>,
    last_render_key: Option<u64>,
    counts: HashMap<String, usize>,
    total: usize,
}
impl Center {
    /// No backlog: arrivals while the user reads, or another app announces,
    /// go straight to history. A burst gets one fixed read window.
    pub fn update(
        &mut self,
        activities: &[Activity],
        settings: &Settings,
        now: Instant,
        blocked: bool,
    ) -> bool {
        let mut changed = false;
        if self
            .panel
            .as_ref()
            .is_some_and(|p| p.until.is_some_and(|t| now >= t) && !self.hovered)
        {
            self.panel = None;
            changed = true;
        }
        self.counts = counts(activities);
        self.total = activities.len();
        let current_ids: HashSet<_> = activities.iter().map(|a| a.id).collect();
        self.seen.retain(|id, _| current_ids.contains(id));
        self.cooldown.retain(|_, until| *until > now);
        self.next_recent = activities
            .iter()
            .filter(|a| a.source == ActivitySource::Notification)
            .map(|a| a.created_at + RECENT)
            .filter(|until| *until > now)
            .min();
        for a in activities
            .iter()
            .filter(|a| a.source == ActivitySource::Notification)
        {
            if self.seen.insert(a.id, a.created_at) == Some(a.created_at) {
                continue;
            }
            if blocked || !settings.announces(a) || a.expired {
                continue;
            }
            if let Some(panel) = self.panel.as_mut() {
                if panel.until.is_some() && !self.hovered && panel.app.as_deref() == Some(&a.app_id)
                {
                    panel.entries = vec![a.clone()];
                    panel.invalidate();
                    changed = true;
                }
                continue;
            }
            if self
                .cooldown
                .get(&a.app_id)
                .is_some_and(|until| now < *until)
            {
                continue;
            }
            let deadline = self
                .pending
                .as_ref()
                .map_or(now + BATCH, |(_, until)| *until);
            self.pending = Some((a.app_id.clone(), deadline));
        }
        if blocked {
            self.pending = None;
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|(_, until)| now >= *until)
        {
            let (app, _) = self.pending.take().unwrap();
            if self.panel.is_none() && !blocked {
                if let Some(a) = activities
                    .iter()
                    .filter(|a| {
                        a.app_id == app
                            && a.source == ActivitySource::Notification
                            && !a.expired
                            && settings.announces(a)
                    })
                    .max_by_key(|a| a.created_at)
                {
                    self.panel = Some(Panel::preview(a.clone(), now + READ));
                    self.cooldown.insert(app, now + COOLDOWN);
                    changed = true;
                }
            }
        }
        if self.panel.as_ref().is_some_and(|p| {
            p.until.is_some() && p.entries.first().is_some_and(|a| !settings.announces(a))
        }) {
            self.panel = None;
            changed = true;
        }
        if let Some(panel) = &mut self.panel {
            let before = panel.entries.len();
            let by_id: HashMap<_, _> = activities.iter().map(|a| (a.id, a)).collect();
            panel.entries.retain(|entry| by_id.contains_key(&entry.id));
            let mut updated = panel.entries.len() != before;
            if !self.hovered {
                for entry in &mut panel.entries {
                    if let Some(current) = by_id.get(&entry.id) {
                        if entry.title != current.title
                            || entry.body != current.body
                            || entry.icon != current.icon
                            || entry.actions != current.actions
                            || entry.created_at != current.created_at
                        {
                            *entry = (*current).clone();
                            updated = true;
                        }
                    }
                }
            }
            if updated {
                panel.invalidate();
            }
            changed |= panel.entries.len() != before;
            if panel.until.is_some() && panel.entries.is_empty() {
                self.panel = None;
                changed = true;
            }
        }
        changed
    }
    pub fn deadline(&self, _now: Instant) -> Option<Instant> {
        self.pending
            .as_ref()
            .map(|(_, t)| *t)
            .into_iter()
            .chain(
                self.panel
                    .as_ref()
                    .and_then(|p| p.until)
                    .filter(|_| !self.hovered),
            )
            .chain(self.next_recent)
            .min()
    }
    pub fn open(&mut self, app: Option<String>, activities: &[Activity]) {
        self.pending = None;
        let entries = activities
            .iter()
            .filter(|a| {
                a.source == ActivitySource::Notification
                    && !a.transient
                    && app.as_ref().is_none_or(|app| app == &a.app_id)
            })
            .cloned()
            .collect();
        self.panel = Some(Panel {
            app,
            entries,
            until: None,
            scroll: 0.0,
            focus: 0,
            keyboard_nav: false,
            controls: Vec::new(),
            rows: Vec::new(),
            content_height: 0.0,
            layout_dirty: true,
            revision: 0,
        });
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hit {
    Close,
    Dnd,
    Clear,
    All,
    Delivery(String),
    Activate(u64, Option<String>),
    Dismiss(u64),
}
#[derive(Clone)]
pub struct Control {
    pub hit: Hit,
    pub rect: otto_kit::skia::Rect,
    pub label: String,
}
pub struct Panel {
    pub app: Option<String>,
    pub entries: Vec<Activity>,
    pub until: Option<Instant>,
    pub scroll: f32,
    pub focus: usize,
    pub keyboard_nav: bool,
    pub controls: Vec<Control>,
    rows: Vec<LayoutRow>,
    content_height: f32,
    layout_dirty: bool,
    revision: u64,
}
impl Panel {
    fn preview(a: Activity, until: Instant) -> Self {
        Self {
            app: Some(a.app_id.clone()),
            entries: vec![a],
            until: Some(until),
            scroll: 0.0,
            focus: 0,
            keyboard_nav: false,
            controls: Vec::new(),
            rows: Vec::new(),
            content_height: 0.0,
            layout_dirty: true,
            revision: 0,
        }
    }
    pub fn height(&self) -> f32 {
        if self.until.is_some() {
            HEADER
                + self
                    .entries
                    .first()
                    .map_or(68.0, crate::renderer::card_height)
                + 12.0
        } else {
            HEIGHT
        }
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<Hit> {
        self.controls
            .iter()
            .rev()
            .find(|c| c.rect.contains(otto_kit::skia::Point::new(x, y)))
            .map(|c| c.hit.clone())
    }
}

use otto_kit::common::Renderable;
use otto_kit::components::button::Button;
use otto_kit::skia::{Canvas, Contains, Paint, Rect};
use otto_kit::theme::Theme;
use otto_kit::typography::styles;

fn text(canvas: &Canvas, value: &str, x: f32, y: f32, width: f32, heading: bool) {
    let theme = Theme::dark();
    let font = if heading {
        styles::HEADLINE
    } else {
        styles::CAPTION_1
    }
    .font();
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(if heading {
        theme.text_primary
    } else {
        theme.text_secondary
    });
    canvas.draw_str(
        crate::renderer::truncate_text(value, &font, width),
        (x, y),
        &font,
        &paint,
    );
}

impl Panel {
    fn button(&mut self, canvas: &Canvas, hit: Hit, label: String, rect: Rect) {
        let theme = Theme::dark();
        Button::new(&label)
            .at(rect.left, rect.top)
            .with_size(rect.width(), rect.height())
            .with_text_style(styles::CAPTION_1)
            .with_background(theme.fill_secondary)
            .with_text_color(theme.text_primary)
            .render(canvas);
        self.controls.push(Control { hit, rect, label });
    }

    /// Draw only the viewport into one retained buffer, regardless of history size.
    pub fn draw(&mut self, canvas: &Canvas, settings: &Settings, counts: &HashMap<String, usize>) {
        self.controls.clear();
        let height = self.height();
        let preview = self.until.is_some();
        let title = self
            .app
            .clone()
            .unwrap_or_else(|| otto_kit::t_owned!("a11y-notifications"));
        text(canvas, &title, 12.0, 25.0, WIDTH - 100.0, true);
        self.button(
            canvas,
            Hit::Close,
            otto_kit::t_owned!("islands-close"),
            Rect::from_xywh(WIDTH - 76.0, 8.0, 64.0, 28.0),
        );
        if preview {
            let count = self
                .app
                .as_ref()
                .and_then(|a| counts.get(a))
                .copied()
                .unwrap_or(1);
            let label = otto_kit::t_owned!("islands-unread-count", count = count as f64);
            self.button(
                canvas,
                Hit::All,
                label,
                Rect::from_xywh(12.0, 44.0, WIDTH - 24.0, 28.0),
            );
        } else {
            self.button(
                canvas,
                Hit::Dnd,
                if settings.dnd {
                    otto_kit::t_owned!("islands-dnd-on")
                } else {
                    otto_kit::t_owned!("islands-dnd-off")
                },
                Rect::from_xywh(12.0, 44.0, 176.0, 28.0),
            );
            self.button(
                canvas,
                Hit::Clear,
                otto_kit::t_owned!("islands-clear-all"),
                Rect::from_xywh(196.0, 44.0, 100.0, 28.0),
            );
            if self.app.is_some() {
                self.button(
                    canvas,
                    Hit::All,
                    otto_kit::t_owned!("islands-show-all"),
                    Rect::from_xywh(304.0, 44.0, 104.0, 28.0),
                );
            }
        }
        let viewport = Rect::from_xywh(0.0, HEADER, WIDTH, height - HEADER - 8.0);
        self.ensure_layout(settings);
        let content_h = self.content_height;
        self.scroll = self
            .scroll
            .clamp(0.0, (content_h - viewport.height()).max(0.0));
        canvas.save();
        canvas.clip_rect(viewport, None, false);
        if self.rows.is_empty() {
            text(
                canvas,
                &otto_kit::t_owned!("islands-history-empty"),
                16.0,
                HEADER + 32.0,
                WIDTH - 32.0,
                false,
            );
        }
        let first = self
            .rows
            .partition_point(|row| row.top + row.height <= self.scroll);
        let visible: Vec<_> = self.rows[first..]
            .iter()
            .take_while(|row| row.top < self.scroll + viewport.height())
            .cloned()
            .collect();
        for row in visible {
            let y = HEADER + row.top - self.scroll;
            match row.kind {
                RowKind::App(app) => {
                    text(canvas, &app, 12.0, y + 24.0, WIDTH - 160.0, true);
                    self.button(
                        canvas,
                        Hit::Delivery(app.clone()),
                        settings.delivery(&app).label(),
                        Rect::from_xywh(WIDTH - 140.0, y + 4.0, 128.0, 28.0),
                    );
                }
                RowKind::Entry(index) => {
                    let entry = &self.entries[index];
                    let h = row.height - 8.0;
                    let rect = Rect::from_xywh(12.0, y, WIDTH - 24.0, h);
                    canvas.save();
                    canvas.translate((12.0, y));
                    crate::renderer::draw_card(canvas, entry, rect.width(), h);
                    canvas.restore();
                    self.controls.push(Control {
                        hit: Hit::Activate(entry.id, None),
                        rect: Rect::from_xywh(12.0, y, rect.width() - 40.0, h),
                        label: format!("{}: {}", entry.title, entry.body),
                    });
                    self.controls.push(Control {
                        hit: Hit::Dismiss(entry.id),
                        rect: Rect::from_xywh(rect.right - 40.0, y, 40.0, h),
                        label: otto_kit::t_owned!("islands-dismiss", title = entry.title.as_str()),
                    });
                    for (x, ay, w, ah, id, label) in crate::renderer::card_action_rects(
                        &entry.body,
                        &entry.actions,
                        false,
                        rect.width(),
                    ) {
                        self.controls.push(Control {
                            hit: Hit::Activate(entry.id, Some(id)),
                            rect: Rect::from_xywh(12.0 + x, y + ay, w, ah),
                            label,
                        });
                    }
                }
            }
        }
        canvas.restore();
        // Clip the hit and accessibility boxes as well as the pixels.
        self.controls.retain_mut(|c| {
            if matches!(
                c.hit,
                Hit::Activate(..) | Hit::Dismiss(..) | Hit::Delivery(..)
            ) {
                c.rect.top = c.rect.top.max(viewport.top);
                c.rect.bottom = c.rect.bottom.min(viewport.bottom);
                c.rect.height() > 0.0
            } else {
                true
            }
        });
        self.focus = self.focus.min(self.controls.len().saturating_sub(1));
        if let Some(control) = self.controls.get(self.focus).filter(|_| self.keyboard_nav) {
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            paint.set_style(otto_kit::skia::paint::Style::Stroke);
            paint.set_stroke_width(1.5);
            paint.set_color(Theme::dark().accent);
            canvas.draw_rect(control.rect.with_inset((1.0, 1.0)), &paint);
        }
        if content_h > viewport.height() {
            let mut paint = Paint::default();
            paint.set_color(Theme::dark().text_tertiary);
            let thumb = (viewport.height() * viewport.height() / content_h).max(16.0);
            let top = HEADER
                + (viewport.height() - thumb) * self.scroll / (content_h - viewport.height());
            canvas.draw_round_rect(
                Rect::from_xywh(WIDTH - 5.0, top, 3.0, thumb),
                1.5,
                1.5,
                &paint,
            );
        }
    }
}

pub fn counts(activities: &[Activity]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for a in activities
        .iter()
        .filter(|a| a.source == ActivitySource::Notification)
    {
        *counts.entry(a.app_id.clone()).or_default() += 1;
    }
    counts
}

pub fn draw_count(canvas: &Canvas, count: usize, overflow: bool, w: f32, h: f32) {
    let label = if count > 99 {
        "99+".into()
    } else {
        count.to_string()
    };
    let label = if overflow { format!("+{label}") } else { label };
    text(canvas, &label, 27.0, h / 2.0 + 4.0, w - 29.0, false);
}

impl crate::IslandApp {
    pub(super) fn open_center(&mut self, app: Option<String>) {
        let state = self.state.lock().unwrap();
        self.center.open(app, &state.activities);
        drop(state);
        for island in &mut self.islands {
            island.peek_until = None;
            island.opened_by_user = false;
            island.mode = crate::IslandMode::Mini;
        }
        self.focused_island = None;
        self.focus_pulse_until = Some(Instant::now() + Duration::from_millis(400));
        self.sync_dialog_keyboard();
        self.state.lock().unwrap().dirty = true;
    }
    pub(super) fn close_center(&mut self) {
        if self.center.panel.take().is_some() {
            self.center.hovered = false;
            self.state.lock().unwrap().dirty = true;
        }
    }
    pub(super) fn update_center(&mut self, now: Instant) {
        let mut state = self.state.lock().unwrap();
        let due = self.center.deadline(now).is_some_and(|until| until <= now);
        if !state.dirty && !due {
            return;
        }
        let blocked = !state.dialogs.is_empty() || self.islands.iter().any(|i| i.opened_by_user);
        if !state.dialogs.is_empty() {
            self.center.panel = None;
        }
        let changed = self.center.update(
            &state.activities,
            &state.notification_settings,
            now,
            blocked,
        );
        let aging = self.center.panel.is_none()
            && self.hovered_island.is_none()
            && self
                .islands
                .iter()
                .filter(|i| i.notification_group)
                .any(|i| {
                    state
                        .activities
                        .iter()
                        .filter(|a| {
                            a.app_id == i.app_id && a.source == ActivitySource::Notification
                        })
                        .map(|a| a.created_at + RECENT)
                        .max()
                        .is_some_and(|t| t <= now)
                });
        state.dirty |= changed || aging || due;
    }
    pub(super) fn over_center(&self, x: f32, y: f32) -> bool {
        self.center.panel.as_ref().is_some_and(|panel| {
            Rect::from_xywh(
                (self.layer_width() - WIDTH) / 2.0,
                crate::DIALOG_TOP,
                WIDTH,
                panel.height(),
            )
            .contains(otto_kit::skia::Point::new(x, y))
        })
    }
    pub(super) fn center_hit(&self, x: f32, y: f32) -> Option<Hit> {
        self.center.panel.as_ref()?.hit(
            x - (self.layer_width() - WIDTH) / 2.0,
            y - crate::DIALOG_TOP,
        )
    }
    pub(super) fn render_center(&mut self) {
        if self.center.panel.is_none() {
            if let Some(mut surface) = self.center_surface.take() {
                surface.destroy();
            }
            self.center.last_render_key = None;
            let resized = self.update_layer_size();
            self.update_input_region(resized);
            return;
        }
        if self.center_surface.is_none() {
            self.center_surface = self.create_pill_subsurface();
        }
        let settings = self.state.lock().unwrap().notification_settings.clone();
        let key = self
            .center
            .panel
            .as_ref()
            .unwrap()
            .render_key(&settings, self.center.total)
            ^ (u64::from(self.last_content_width.to_bits()) << 32);
        if self.center.last_render_key == Some(key) {
            return;
        }
        let Some(surface) = self.center_surface.as_mut() else {
            return;
        };
        let panel = self.center.panel.as_mut().unwrap();
        let height = panel.height();
        crate::renderer::draw_content(surface, WIDTH, height, |canvas| {
            panel.draw(canvas, &settings, &self.center.counts)
        });
        crate::renderer::set_size_and_position(
            surface,
            WIDTH,
            height,
            self.last_content_width / 2.0,
            crate::DIALOG_TOP + height / 2.0,
        );
        if let Some(style) = surface.base_surface().surface_style() {
            style.set_corner_radius(crate::renderer::CARD_RADIUS as f64);
        }
        self.center.last_render_key = Some(key);
        let resized = self.update_layer_size();
        self.update_input_region(resized);
    }
    pub(super) fn center_action(&mut self, hit: Hit) {
        match hit {
            Hit::Close => self.close_center(),
            Hit::All => self.open_center(None),
            Hit::Dnd => {
                let mut state = self.state.lock().unwrap();
                state.notification_settings.dnd = !state.notification_settings.dnd;
                state.notification_settings.save();
                state.dirty = true;
            }
            Hit::Delivery(app) => {
                let mut state = self.state.lock().unwrap();
                let delivery = state.notification_settings.delivery(&app).next();
                state.notification_settings.apps.insert(app, delivery);
                state.notification_settings.save();
                state.dirty = true;
            }
            Hit::Clear => {
                let ids: Vec<_> = self
                    .center
                    .panel
                    .as_ref()
                    .map(|p| p.entries.iter().map(|a| a.id).collect())
                    .unwrap_or_default();
                for id in ids {
                    self.notification_action(id, None, true);
                }
            }
            Hit::Activate(id, action) => {
                self.notification_action(id, action, false);
            }
            Hit::Dismiss(id) => {
                self.notification_action(id, None, true);
            }
        }
        self.render_center();
    }
    fn notification_action(&mut self, id: u64, action: Option<String>, dismiss: bool) {
        let mut state = self.state.lock().unwrap();
        let Some(activity) = state.activities.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if dismiss || !activity.resident {
            state.dismiss_activity(id);
        }
        drop(state);
        if !dismiss {
            crate::request_focus_app(activity.app_id);
            if let Some(nid) = activity.notification_id {
                crate::emit_action_invoked(
                    nid,
                    action
                        .or(activity.default_action)
                        .unwrap_or_else(|| "default".into()),
                );
            }
        }
        if dismiss || !activity.resident {
            if let Some(nid) = activity.notification_id {
                crate::emit_notification_closed(nid, 2);
            }
            if let Some(panel) = &mut self.center.panel {
                panel.entries.retain(|a| a.id != id);
                panel.invalidate();
            }
        }
    }
    pub(super) fn center_key(&mut self, key: u32) {
        match key {
            1 => self.close_center(),
            15 | 103 | 108 => {
                if let Some(panel) = &mut self.center.panel {
                    panel.keyboard_nav = true;
                    let len = panel.controls.len();
                    if len > 0 {
                        if key == 103 || (key == 15 && self.shift_held) {
                            panel.focus = (panel.focus + len - 1) % len;
                        } else {
                            panel.focus = (panel.focus + 1) % len;
                        }
                    }
                }
            }
            104 | 109 => {
                // Page Up/Down keep the list fully keyboard reachable.
                if let Some(panel) = &mut self.center.panel {
                    panel.scroll += if key == 104 { -180.0 } else { 180.0 };
                }
            }
            28 | 96 | 57 => {
                if let Some(hit) = self
                    .center
                    .panel
                    .as_ref()
                    .and_then(|p| p.controls.get(p.focus))
                    .map(|c| c.hit.clone())
                {
                    self.center_action(hit);
                }
            }
            _ => {}
        }
        self.render_center();
    }
}

impl Panel {
    fn render_key(&self, settings: &Settings, total: usize) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        self.scroll.to_bits().hash(&mut hash);
        self.focus.hash(&mut hash);
        self.keyboard_nav.hash(&mut hash);
        self.app.hash(&mut hash);
        self.until.hash(&mut hash);
        settings.dnd.hash(&mut hash);
        for (app, delivery) in &settings.apps {
            app.hash(&mut hash);
            delivery.name().hash(&mut hash);
        }
        total.hash(&mut hash);
        self.revision.hash(&mut hash);
        hash.finish()
    }
}

pub fn control_focus(hit: &Hit) -> otto_kit::focus::FocusId {
    otto_kit::focus::FocusId::new(format!("notification-center-{hit:?}"))
}

impl crate::IslandApp {
    pub(super) fn invalidate_center(&mut self) {
        self.center.last_render_key = None;
    }
}

#[derive(Clone)]
enum RowKind {
    App(String),
    Entry(usize),
}
#[derive(Clone)]
struct LayoutRow {
    kind: RowKind,
    top: f32,
    height: f32,
}

impl Panel {
    fn invalidate(&mut self) {
        self.layout_dirty = true;
        self.revision = self.revision.wrapping_add(1);
    }
    fn ensure_layout(&mut self, settings: &Settings) {
        if !self.layout_dirty {
            return;
        }
        let preview = self.until.is_some();
        let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
        let mut indices = HashMap::new();
        for (index, entry) in self.entries.iter().enumerate() {
            let group = *indices.entry(entry.app_id.as_str()).or_insert_with(|| {
                groups.push((entry.app_id.clone(), Vec::new()));
                groups.len() - 1
            });
            groups[group].1.push(index);
        }
        if !preview && self.app.is_none() {
            for app in settings.apps.keys() {
                if !indices.contains_key(app.as_str()) {
                    groups.push((app.clone(), Vec::new()));
                }
            }
        }
        self.rows.clear();
        let mut y = 0.0;
        for (app, entries) in groups {
            if !preview {
                self.rows.push(LayoutRow {
                    kind: RowKind::App(app),
                    top: y,
                    height: 40.0,
                });
                y += 40.0;
            }
            for index in entries.into_iter().rev() {
                let height = crate::renderer::card_height(&self.entries[index]) + 8.0;
                self.rows.push(LayoutRow {
                    kind: RowKind::Entry(index),
                    top: y,
                    height,
                });
                y += height;
            }
        }
        self.content_height = y;
        self.layout_dirty = false;
    }
}

#[cfg(test)]
#[path = "notification_center_tests.rs"]
mod tests;
