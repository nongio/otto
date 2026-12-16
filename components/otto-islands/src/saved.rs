//! Notifications kept across restarts.
//!
//! A notification stays until the user deals with it, so it outlives the
//! daemon: whatever is still in the row is written to
//! `$XDG_STATE_HOME/otto/notifications.json` as it changes, and put back
//! quietly when the daemon starts. Transient notifications and running tasks
//! are not kept. Neither are actions: the app that offered them may be long
//! gone, so a restored notification only opens its app.

// Rust guideline compliant 2026-02-21

use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::activity::{Activity, ActivitySource, Priority};

/// The most notifications kept. Past this the oldest are let go: a row that
/// long has stopped being read.
pub const KEPT: usize = 100;

/// A notification as it is written down.
#[derive(Debug, Clone, PartialEq)]
pub struct Saved {
    pub app_id: String,
    pub title: String,
    pub body: String,
    pub icon: String,
    pub priority: Priority,
    pub category: Option<String>,
    pub image_path: Option<String>,
    pub posted_at: SystemTime,
}

fn path() -> Option<PathBuf> {
    Some(
        otto_kit::xdg::state_home()?
            .join("otto")
            .join("notifications.json"),
    )
}

fn priority_name(priority: Priority) -> &'static str {
    match priority {
        Priority::Low => "low",
        Priority::Normal => "normal",
        Priority::High => "high",
        Priority::Critical => "critical",
    }
}

/// The notifications in `activities` worth keeping, oldest first.
pub fn kept(activities: &[Activity]) -> Vec<Saved> {
    let mut saved: Vec<Saved> = activities
        .iter()
        .filter(|a| a.source == ActivitySource::Notification && !a.transient && !a.live)
        .map(|a| Saved {
            app_id: a.app_id.clone(),
            title: a.title.clone(),
            body: a.body.clone(),
            icon: a.icon.clone(),
            priority: a.priority,
            category: a.category.clone(),
            image_path: a.image_path.clone(),
            posted_at: a.posted_at,
        })
        .collect();
    if saved.len() > KEPT {
        saved.drain(..saved.len() - KEPT);
    }
    saved
}

/// The file's text for `saved`.
pub fn to_json(saved: &[Saved]) -> String {
    let items: Vec<Value> = saved
        .iter()
        .map(|s| {
            let posted_ms = s
                .posted_at
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
            json!({
                "app_id": s.app_id,
                "title": s.title,
                "body": s.body,
                "icon": s.icon,
                "priority": priority_name(s.priority),
                "category": s.category,
                "image_path": s.image_path,
                "posted_ms": posted_ms,
            })
        })
        .collect();
    json!({ "version": 1, "notifications": items }).to_string()
}

/// The notifications in a file's text. Anything unreadable is skipped
/// rather than failing the lot: losing one notification beats losing all.
pub fn from_json(text: &str) -> Vec<Saved> {
    let Ok(root) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let Some(items) = root.get("notifications").and_then(Value::as_array) else {
        return Vec::new();
    };
    let string = |item: &Value, key: &str| item.get(key).and_then(Value::as_str).map(str::to_owned);
    items
        .iter()
        .filter_map(|item| {
            Some(Saved {
                app_id: string(item, "app_id")?,
                title: string(item, "title").unwrap_or_default(),
                body: string(item, "body").unwrap_or_default(),
                icon: string(item, "icon").unwrap_or_default(),
                priority: string(item, "priority")
                    .and_then(|p| Priority::try_from(p.as_str()).ok())
                    .unwrap_or(Priority::Normal),
                category: string(item, "category"),
                image_path: string(item, "image_path"),
                posted_at: UNIX_EPOCH
                    + Duration::from_millis(item.get("posted_ms").and_then(Value::as_u64)?),
            })
        })
        .take(KEPT)
        .collect()
}

/// The notifications kept by the last run, oldest first.
pub fn load() -> Vec<Saved> {
    let Some(path) = path() else {
        return Vec::new();
    };
    match std::fs::read_to_string(&path) {
        Ok(text) => from_json(&text),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(err) => {
            tracing::warn!(error = %err, "could not read the kept notifications");
            Vec::new()
        }
    }
}

/// Writes the kept notifications down whenever they change.
pub struct Store {
    /// What the file holds now, so an unchanged row isn't written again.
    written: String,
}

impl Store {
    /// A store whose file already holds `saved`.
    pub fn new(saved: &[Saved]) -> Self {
        Self {
            written: to_json(saved),
        }
    }

    /// Write `activities`' notifications down, if they changed.
    pub fn save(&mut self, activities: &[Activity]) {
        let text = to_json(&kept(activities));
        if text == self.written {
            return;
        }
        match write(&text) {
            Ok(()) => self.written = text,
            Err(err) => tracing::warn!(error = %err, "could not keep the notifications"),
        }
    }
}

/// Replace the file in one step, so a crash mid-write leaves the old one.
fn write(text: &str) -> std::io::Result<()> {
    let path = path().ok_or_else(|| std::io::Error::other("no state directory"))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let partial = path.with_extension("json.partial");
    let mut file = std::fs::File::create(&partial)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    std::fs::rename(&partial, &path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::IslandState;

    fn post(state: &mut IslandState, app: &str, transient: bool) {
        state.create_notification(
            app.into(),
            0,
            "mail-unread".into(),
            "Title".into(),
            "Body".into(),
            vec![crate::activity::NotificationAction {
                id: "reply".into(),
                label: "Reply".into(),
            }],
            Priority::High,
            0,
            Some("email".into()),
            None,
            transient,
            false,
            true,
            Some("default".into()),
        );
    }

    #[test]
    fn a_notification_survives_the_round_trip() {
        let mut state = IslandState::new();
        post(&mut state, "Mail", false);
        let saved = kept(&state.activities);
        assert_eq!(saved.len(), 1);
        let back = from_json(&to_json(&saved));
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].app_id, "Mail");
        assert_eq!(back[0].priority, Priority::High);
        assert_eq!(back[0].category.as_deref(), Some("email"));
        // Milliseconds are what the file keeps.
        let drift = saved[0]
            .posted_at
            .duration_since(back[0].posted_at)
            .unwrap_or_default();
        assert!(drift < Duration::from_millis(1));
    }

    #[test]
    fn transient_notifications_and_tasks_are_not_kept() {
        let mut state = IslandState::new();
        post(&mut state, "Downloads", true);
        state.create_activity(
            "Files".into(),
            "Copying".into(),
            String::new(),
            Some(0.5),
            0,
            Priority::Normal,
            true,
            false,
        );
        assert!(kept(&state.activities).is_empty());
    }

    #[test]
    fn only_the_newest_are_kept() {
        let mut state = IslandState::new();
        for _ in 0..KEPT + 5 {
            post(&mut state, "Mail", false);
        }
        let last = state.activities.last().map(|a| a.posted_at);
        let saved = kept(&state.activities);
        assert_eq!(saved.len(), KEPT);
        assert_eq!(saved.last().map(|s| s.posted_at), last);
    }

    #[test]
    fn a_damaged_file_loses_only_what_is_damaged() {
        let text = r#"{"version":1,"notifications":[
            {"app_id":"Mail","title":"Hi","posted_ms":1000},
            {"title":"no app"},
            {"app_id":"Chat","posted_ms":"soon"}
        ]}"#;
        let saved = from_json(text);
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].title, "Hi");
        assert!(from_json("not json").is_empty());
    }

    #[test]
    fn restored_notifications_arrive_quietly_without_actions() {
        let mut state = IslandState::new();
        post(&mut state, "Mail", false);
        let saved = kept(&state.activities);
        let mut fresh = IslandState::new();
        fresh.restore(saved);
        let restored = &fresh.activities[0];
        assert!(!restored.banner);
        assert!(restored.actions.is_empty());
        assert!(restored.default_action.is_none());
        assert!(restored.notification_id.is_some());
        assert_eq!(restored.title, "Title");
    }
}
