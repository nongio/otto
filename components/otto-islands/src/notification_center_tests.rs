use super::*;

fn notification(id: u64, app: &str, at: Instant) -> Activity {
    Activity {
        id,
        app_id: app.into(),
        title: format!("Message {id}"),
        body: "A notification body with useful details.".into(),
        icon: String::new(),
        progress: None,
        timeout_ms: 5000,
        priority: Priority::Normal,
        live: false,
        quiet: false,
        created_at: at,
        expired: false,
        actions: Vec::new(),
        default_action: None,
        category: None,
        image_path: None,
        transient: false,
        resident: false,
        notification_id: Some(id as u32),
        source: ActivitySource::Notification,
    }
}

#[test]
fn a_thousand_notifications_need_only_three_app_slots_and_history() {
    let now = Instant::now();
    let entries: Vec<_> = (1..=1000)
        .map(|id| notification(id, &format!("app-{id}"), now))
        .collect();
    let visible = projection(&entries, &Settings::default(), now, None);
    assert_eq!(visible.len(), MAX_APPS + 1);
    assert_eq!(visible.last().unwrap().body, "+997");
    let same_app: Vec<_> = (1..=1000).map(|id| notification(id, "chat", now)).collect();
    assert_eq!(
        projection(&same_app, &Settings::default(), now, None).len(),
        2
    );
    assert_eq!(counts(&same_app)["chat"], 1000);
}

#[test]
fn history_is_data_and_running_activities_do_not_spend_notification_slots() {
    let now = Instant::now();
    let mut entries: Vec<_> = (1..=8)
        .map(|id| notification(id, &format!("app-{id}"), now - RECENT))
        .collect();
    let mut running = notification(9, "transfer", now);
    running.source = ActivitySource::DBus;
    running.live = true;
    entries.push(running);
    let row = projection(&entries, &Settings::default(), now, None);
    assert_eq!(row.len(), 2);
    assert_eq!(row[0].app_id, "transfer");
    assert_eq!(row[1].body, "+8");
    let mut center = Center::default();
    center.open(None, &entries);
    assert_eq!(center.panel.unwrap().entries.len(), 8);
}

#[test]
fn hover_keeps_app_slots_stable_until_the_pointer_leaves() {
    let now = Instant::now();
    let entries = vec![
        notification(1, "old", now - RECENT),
        notification(2, "new", now),
    ];
    let row = projection(&entries, &Settings::default(), now, Some(&["old".into()]));
    assert_eq!(row[0].app_id, "old");
    assert_eq!(row.len(), 2);
    let row = projection(&entries, &Settings::default(), now, None);
    assert_eq!(row[0].app_id, "new");
}

#[test]
fn a_burst_announces_once_and_never_extends_its_read_window() {
    let now = Instant::now();
    let settings = Settings::default();
    let mut center = Center::default();
    let mut entries = vec![notification(1, "chat", now)];
    center.update(&entries, &settings, now, false);
    assert!(center.panel.is_none());
    for id in 2..100 {
        entries.push(notification(id, "chat", now + BATCH / 2));
    }
    center.update(&entries, &settings, now + BATCH, false);
    let until = center.panel.as_ref().unwrap().until;
    assert_eq!(center.panel.as_ref().unwrap().entries[0].id, 99);
    entries.push(notification(
        100,
        "chat",
        now + BATCH + Duration::from_secs(1),
    ));
    center.update(
        &entries,
        &settings,
        now + BATCH + Duration::from_secs(1),
        false,
    );
    assert_eq!(center.panel.as_ref().unwrap().until, until);
    assert_eq!(center.panel.as_ref().unwrap().entries[0].id, 100);
    center.update(&entries, &settings, until.unwrap(), false);
    assert!(center.panel.is_none());
    center.update(&entries, &settings, now + Duration::from_secs(20), false);
    assert!(center.panel.is_none(), "old notifications must not replay");
}

#[test]
fn arrivals_do_not_replace_history_or_a_preview_under_the_pointer() {
    let now = Instant::now();
    let settings = Settings::default();
    let mut entries = vec![notification(1, "chat", now)];
    let mut center = Center::default();
    center.update(&entries, &settings, now, false);
    center.update(&entries, &settings, now + BATCH, false);
    center.hovered = true;
    entries.push(notification(2, "chat", now + Duration::from_secs(1)));
    center.update(&entries, &settings, now + Duration::from_secs(1), false);
    assert_eq!(center.panel.as_ref().unwrap().entries[0].id, 1);
    center.open(None, &entries);
    entries.push(notification(3, "mail", now + Duration::from_secs(2)));
    center.update(&entries, &settings, now + Duration::from_secs(2), false);
    assert_eq!(center.panel.as_ref().unwrap().entries.len(), 2);
    assert!(center.panel.as_ref().unwrap().until.is_none());
}

#[test]
fn temporary_notifications_never_enter_history_and_removed_items_leave_previews() {
    let now = Instant::now();
    let mut screenshot = notification(1, "screenshot", now);
    screenshot.transient = true;
    let mut center = Center::default();
    center.open(None, &[screenshot.clone()]);
    assert!(center.panel.as_ref().unwrap().entries.is_empty());
    center.panel = None;
    center.update(&[screenshot.clone()], &Settings::default(), now, false);
    center.update(&[screenshot], &Settings::default(), now + BATCH, false);
    assert!(center.panel.is_some());
    center.update(&[], &Settings::default(), now + BATCH, false);
    assert!(center.panel.is_none());
}

#[test]
fn dnd_allows_only_critical_and_never_overrides_an_app_setting() {
    let now = Instant::now();
    let mut settings = Settings {
        dnd: true,
        ..Settings::default()
    };
    let mut entry = notification(1, "chat", now);
    assert!(!settings.announces(&entry));
    entry.priority = Priority::Critical;
    assert!(settings.announces(&entry));
    settings.apps.insert("chat".into(), Delivery::Silent);
    assert!(!settings.announces(&entry));
    settings.apps.insert("chat".into(), Delivery::Muted);
    assert!(!settings.announces(&entry));
}

#[test]
fn no_preview_is_queued_behind_a_dialog() {
    let now = Instant::now();
    let entries = vec![notification(1, "chat", now)];
    let mut center = Center::default();
    center.update(&entries, &Settings::default(), now, true);
    center.update(&entries, &Settings::default(), now + BATCH, false);
    assert!(center.panel.is_none());
}

#[test]
fn scroll_hits_are_clipped_and_actions_win_over_the_card_body() {
    let now = Instant::now();
    let mut entries: Vec<_> = (1..=20).map(|id| notification(id, "Chat", now)).collect();
    entries
        .last_mut()
        .unwrap()
        .actions
        .push(crate::activity::NotificationAction {
            id: "reply".into(),
            label: "Reply".into(),
        });
    let mut center = Center::default();
    center.open(None, &entries);
    let panel = center.panel.as_mut().unwrap();
    let mut surface =
        otto_kit::skia::surfaces::raster_n32_premul((WIDTH as i32, HEIGHT as i32)).unwrap();
    panel.draw(surface.canvas(), &Settings::default(), &counts(&entries));
    let reply = panel
        .controls
        .iter()
        .find(|c| matches!(&c.hit, Hit::Activate(_, Some(key)) if key == "reply"))
        .unwrap();
    assert_eq!(
        panel.hit(reply.rect.center_x(), reply.rect.center_y()),
        Some(reply.hit.clone())
    );
    panel.scroll = 100000.0;
    panel.draw(surface.canvas(), &Settings::default(), &counts(&entries));
    assert!(panel.scroll < 100000.0);
    assert!(panel
        .controls
        .iter()
        .any(|c| matches!(c.hit, Hit::Activate(1, _))));
    assert!(panel
        .controls
        .iter()
        .filter(|c| matches!(
            c.hit,
            Hit::Activate(..) | Hit::Dismiss(..) | Hit::Delivery(..)
        ))
        .all(|c| c.rect.top >= HEADER && c.rect.bottom <= HEIGHT - 8.0));
}

#[test]
#[ignore = "offscreen visual inspection"]
fn render_history_preview() {
    let now = Instant::now();
    let mut entries: Vec<_> = (1..=5)
        .map(|id| notification(id, if id < 4 { "Messages" } else { "Mail" }, now))
        .collect();
    entries[2].title = "Alex: Dinner at seven?".into();
    entries[2].body =
        "I booked the little place near the station. Let me know if you can make it.".into();
    entries[2]
        .actions
        .push(crate::activity::NotificationAction {
            id: "reply".into(),
            label: "Reply".into(),
        });
    let mut center = Center::default();
    center.open(None, &entries);
    let mut surface = otto_kit::skia::surfaces::raster_n32_premul((840, 680)).unwrap();
    surface.canvas().scale((2.0, 2.0));
    surface.canvas().clear(Theme::dark().material_medium);
    center
        .panel
        .as_mut()
        .unwrap()
        .draw(surface.canvas(), &Settings::default(), &counts(&entries));
    let image = surface.image_snapshot();
    let data = image
        .encode(None, otto_kit::skia::EncodedImageFormat::PNG, None)
        .unwrap();
    std::fs::write("/tmp/otto-notification-history.png", data.as_bytes()).unwrap();
}

#[test]
fn a_replacement_waits_until_the_pointer_leaves() {
    let now = Instant::now();
    let settings = Settings::default();
    let mut entry = notification(1, "chat", now);
    let mut center = Center::default();
    center.update(&[entry.clone()], &settings, now, false);
    center.update(&[entry.clone()], &settings, now + BATCH, false);
    center.hovered = true;
    entry.title = "Replacement".into();
    entry.created_at = now + Duration::from_secs(1);
    center.update(
        &[entry.clone()],
        &settings,
        now + Duration::from_secs(1),
        false,
    );
    assert_eq!(center.panel.as_ref().unwrap().entries[0].title, "Message 1");
    center.hovered = false;
    center.update(
        &[entry.clone()],
        &settings,
        now + Duration::from_secs(1),
        false,
    );
    assert_eq!(
        center.panel.as_ref().unwrap().entries[0].title,
        "Replacement"
    );
    center.open(None, &[entry.clone()]);
    center.hovered = true;
    entry.title = "Another replacement".into();
    entry.created_at = now + Duration::from_secs(2);
    center.update(&[entry], &settings, now + Duration::from_secs(2), false);
    assert_eq!(
        center.panel.as_ref().unwrap().entries[0].title,
        "Replacement"
    );
}

#[test]
fn replacement_during_batch_uses_latest_content_not_insertion_order() {
    let now = Instant::now();
    let settings = Settings::default();
    let mut entries = vec![notification(1, "chat", now), notification(2, "chat", now)];
    let mut center = Center::default();
    center.update(&entries, &settings, now, false);
    entries[0].created_at = now + BATCH / 2;
    center.update(&entries, &settings, now + BATCH, false);
    assert_eq!(center.panel.as_ref().unwrap().entries[0].id, 1);
}
