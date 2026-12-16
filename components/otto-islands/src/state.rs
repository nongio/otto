use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::activity::{Activity, ActivityId, ActivitySource, NotificationAction, Priority};
use crate::dialog::{DialogId, DialogRequest, DialogResponse, DialogView};

pub type SharedState = Arc<Mutex<IslandState>>;

/// Counter for generating unique org.freedesktop.Notifications IDs.
static NEXT_NOTIFICATION_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

pub struct IslandState {
    next_id: ActivityId,
    pub activities: Vec<Activity>,
    pub dirty: bool,
    /// Settings › Notifications' Do Not Disturb: arrivals settle straight
    /// into their stack instead of opening, except critical ones.
    pub do_not_disturb: bool,
    next_dialog_id: DialogId,
    /// Pending Access-style dialogs, presented one at a time in arrival order.
    pub dialogs: Vec<DialogRequest>,
}

impl IslandState {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            activities: Vec::new(),
            dirty: false,
            do_not_disturb: false,
            next_dialog_id: 1,
            dialogs: Vec::new(),
        }
    }

    fn next_activity_id(&mut self) -> ActivityId {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn create_activity(
        &mut self,
        app_id: String,
        title: String,
        icon: String,
        progress: Option<f64>,
        timeout_ms: u32,
        priority: Priority,
        live: bool,
        quiet: bool,
    ) -> ActivityId {
        let id = self.next_activity_id();
        self.activities.push(Activity {
            id,
            app_id,
            title,
            body: String::new(),
            icon,
            progress,
            timeout_ms,
            priority,
            live,
            quiet,
            created_at: Instant::now(),
            posted_at: std::time::SystemTime::now(),
            expired: false,
            actions: Vec::new(),
            default_action: None,
            category: None,
            image_path: None,
            transient: false,
            resident: false,
            banner: true,
            notification_id: None,
            source: ActivitySource::DBus,
        });
        self.dirty = true;
        id
    }

    /// Create an activity from an org.freedesktop.Notifications Notify call.
    /// Returns (activity_id, notification_id).
    pub fn create_notification(
        &mut self,
        app_id: String,
        replaces_id: u32,
        icon: String,
        title: String,
        body: String,
        actions: Vec<NotificationAction>,
        priority: Priority,
        timeout_ms: u32,
        category: Option<String>,
        image_path: Option<String>,
        transient: bool,
        resident: bool,
        banner: bool,
        default_action: Option<String>,
    ) -> (ActivityId, u32) {
        // If replaces_id > 0, update existing notification
        if replaces_id > 0 {
            if let Some(activity) = self
                .activities
                .iter_mut()
                .find(|a| a.notification_id == Some(replaces_id))
            {
                activity.title = title;
                activity.body = body;
                activity.icon = icon;
                activity.actions = actions;
                activity.priority = priority;
                activity.category = category;
                activity.image_path = image_path;
                activity.default_action = default_action;
                activity.transient = transient;
                activity.resident = resident;
                activity.banner = banner;
                activity.timeout_ms = timeout_ms;
                activity.created_at = Instant::now();
                activity.posted_at = std::time::SystemTime::now();
                activity.expired = false;
                self.dirty = true;
                return (activity.id, replaces_id);
            }
        }

        let notification_id =
            NEXT_NOTIFICATION_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let id = self.next_activity_id();
        self.activities.push(Activity {
            id,
            app_id,
            title,
            body,
            icon,
            progress: None,
            timeout_ms,
            priority,
            live: false,
            quiet: false,
            created_at: Instant::now(),
            posted_at: std::time::SystemTime::now(),
            expired: false,
            actions,
            default_action,
            category,
            image_path,
            transient,
            resident,
            banner,
            notification_id: Some(notification_id),
            source: ActivitySource::Notification,
        });
        self.dirty = true;
        (id, notification_id)
    }

    /// Put back the notifications a previous run kept, oldest first.
    ///
    /// They return as they were left, settled in their stacks: no banner, and
    /// no actions, since the app that offered them may not be running. Each
    /// gets a fresh notification id; the old ones meant nothing to anyone
    /// once the daemon that issued them had gone.
    pub fn restore(&mut self, saved: Vec<crate::saved::Saved>) {
        let now = Instant::now();
        for s in saved {
            let age = s.posted_at.elapsed().unwrap_or_default();
            let notification_id =
                NEXT_NOTIFICATION_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let id = self.next_activity_id();
            self.activities.push(Activity {
                id,
                app_id: s.app_id,
                title: s.title,
                body: s.body,
                icon: s.icon,
                progress: None,
                timeout_ms: 0,
                priority: s.priority,
                live: false,
                quiet: false,
                created_at: now.checked_sub(age).unwrap_or(now),
                posted_at: s.posted_at,
                expired: false,
                actions: Vec::new(),
                default_action: None,
                category: s.category,
                image_path: s.image_path,
                transient: false,
                resident: false,
                banner: false,
                notification_id: Some(notification_id),
                source: ActivitySource::Notification,
            });
        }
        self.dirty = true;
    }

    /// Dismiss a notification by its org.freedesktop.Notifications ID.
    pub fn dismiss_notification(&mut self, notification_id: u32) -> bool {
        let len_before = self.activities.len();
        self.activities
            .retain(|a| a.notification_id != Some(notification_id));
        if self.activities.len() != len_before {
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn update_activity(&mut self, id: ActivityId, title: &str, progress: f64) -> bool {
        if let Some(activity) = self.activities.iter_mut().find(|a| a.id == id) {
            let mut changed = false;
            if !title.is_empty() && activity.title != title {
                activity.title = title.to_string();
                changed = true;
            }
            let new_progress = if progress < 0.0 {
                None
            } else {
                Some(progress.clamp(0.0, 1.0))
            };
            if activity.progress != new_progress {
                activity.progress = new_progress;
                changed = true;
            }
            if changed {
                self.dirty = true;
            }
            true
        } else {
            false
        }
    }

    /// Put an activity on screen, or take it off it without ending it.
    ///
    /// A job that goes quiet keeps running and keeps filling its dock icon;
    /// it just stops being a bubble.
    pub fn set_activity_quiet(&mut self, id: ActivityId, quiet: bool) -> bool {
        let Some(activity) = self.activities.iter_mut().find(|a| a.id == id) else {
            return false;
        };
        if activity.quiet != quiet {
            activity.quiet = quiet;
            self.dirty = true;
        }
        true
    }

    pub fn dismiss_activity(&mut self, id: ActivityId) -> bool {
        let len_before = self.activities.len();
        self.activities.retain(|a| a.id != id);
        if self.activities.len() != len_before {
            self.dirty = true;
            true
        } else {
            false
        }
    }

    /// Retain ordinary expired activities, but remove temporary notifications.
    /// Return notification IDs that need a closed signal with reason expired.
    pub fn check_expired_refocus(&mut self) -> Vec<u32> {
        let now = Instant::now();
        for activity in &mut self.activities {
            // A running task ends when the app says it has ended, whatever
            // timeout came with it.
            if activity.live {
                continue;
            }
            if activity.timeout_ms > 0
                && !activity.expired
                && now.duration_since(activity.created_at).as_millis()
                    >= activity.timeout_ms as u128
            {
                activity.expired = true;
                self.dirty = true;
            }
        }
        let mut closed = Vec::new();
        self.activities.retain(|activity| {
            if activity.expired && activity.transient && !activity.live {
                if let Some(id) = activity.notification_id {
                    closed.push(id);
                    return false;
                }
            }
            true
        });
        if !closed.is_empty() {
            self.dirty = true;
        }
        closed
    }

    // -----------------------------------------------------------------------
    // Access-style dialogs
    // -----------------------------------------------------------------------

    /// Queue a new dialog request. Returns its assigned id.
    pub fn add_dialog(&mut self, mut req: DialogRequest) -> DialogId {
        let id = self.next_dialog_id;
        self.next_dialog_id += 1;
        req.id = id;
        self.dialogs.push(req);
        self.dirty = true;
        id
    }

    /// A display snapshot of the front dialog.
    pub fn front_dialog_view(&self) -> Option<DialogView> {
        self.dialogs.first().map(|d| d.view())
    }

    /// Takes down the dialog the caller named `cookie`, answering it as ended:
    /// what it was asking about has been settled somewhere else, so leaving
    /// the panel up would collect an answer nobody is waiting for. Returns
    /// whether one was found.
    pub fn withdraw_dialog(&mut self, app_id: &str, cookie: &str) -> bool {
        if cookie.is_empty() {
            return false;
        }
        let found = self
            .dialogs
            .iter()
            .find(|d| d.cookie == cookie && d.app_id == app_id)
            .map(|d| d.id);
        match found {
            Some(id) => self.resolve_dialog(id, DialogResponse::ended()),
            None => false,
        }
    }

    /// Deliver a decision for dialog `id` and remove it from the queue.
    /// Returns true if a dialog with that id was found.
    pub fn resolve_dialog(&mut self, id: DialogId, response: DialogResponse) -> bool {
        if let Some(pos) = self.dialogs.iter().position(|d| d.id == id) {
            let mut req = self.dialogs.remove(pos);
            if let Some(tx) = req.response_tx.take() {
                let _ = tx.send(response);
            }
            self.dirty = true;
            true
        } else {
            false
        }
    }

    /// Resolve every dialog whose caller has abandoned it (receiver dropped)
    /// with an "ended" response. Returns true if any were pruned.
    pub fn prune_withdrawn_dialogs(&mut self) -> bool {
        let before = self.dialogs.len();
        let mut i = 0;
        while i < self.dialogs.len() {
            if self.dialogs[i].is_withdrawn() {
                let mut req = self.dialogs.remove(i);
                if let Some(tx) = req.response_tx.take() {
                    let _ = tx.send(DialogResponse::ended());
                }
            } else {
                i += 1;
            }
        }
        if self.dialogs.len() != before {
            self.dirty = true;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn notify(state: &mut IslandState, replaces: u32, transient: bool, timeout: u32) -> u32 {
        state
            .create_notification(
                "test".into(),
                replaces,
                String::new(),
                "Saved".into(),
                String::new(),
                Vec::new(),
                Priority::Normal,
                timeout,
                None,
                None,
                transient,
                false,
                true,
                None,
            )
            .1
    }

    #[test]
    fn expiry_removes_only_temporary_notifications_and_signals_once() {
        let mut state = IslandState::new();
        let temporary = notify(&mut state, 0, true, 1);
        let ordinary = notify(&mut state, 0, false, 1);
        let persistent = notify(&mut state, 0, true, 0);
        for activity in &mut state.activities {
            activity.created_at = Instant::now() - Duration::from_secs(1);
        }
        state.dirty = false;
        assert_eq!(state.check_expired_refocus(), vec![temporary]);
        assert!(state.dirty);
        assert_eq!(state.activities.len(), 2);
        assert!(state
            .activities
            .iter()
            .any(|a| a.notification_id == Some(ordinary) && a.expired));
        assert!(state
            .activities
            .iter()
            .any(|a| a.notification_id == Some(persistent) && !a.expired));
        state.dirty = false;
        assert!(state.check_expired_refocus().is_empty());
        assert!(!state.dirty);
    }

    #[test]
    fn replacement_refreshes_transience_and_can_cancel_expiry() {
        let mut state = IslandState::new();
        let id = notify(&mut state, 0, true, 1);
        state.activities[0].created_at = Instant::now() - Duration::from_secs(1);
        assert_eq!(notify(&mut state, id, false, 0), id);
        assert!(!state.activities[0].transient);
        assert_eq!(state.activities[0].timeout_ms, 0);
        assert!(state.check_expired_refocus().is_empty());
        assert_eq!(notify(&mut state, id, true, 1), id);
        state.activities[0].created_at = Instant::now() - Duration::from_secs(1);
        assert_eq!(state.check_expired_refocus(), vec![id]);
    }
}
