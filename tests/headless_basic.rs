//! Integration tests for the Otto headless compositor.
//!
//! These tests start a headless compositor instance, connect Wayland clients,
//! and verify compositor behavior: gestures, expose mode, workspace switching,
//! layer visibility, and animations.

#[cfg(feature = "headless")]
mod headless_tests {
    use otto::headless::{HeadlessConfig, HeadlessHandle};
    use otto_kit::testing::TestClient;
    use serial_test::serial;
    use std::time::Duration;

    fn start_compositor() -> HeadlessHandle {
        HeadlessHandle::start(HeadlessConfig::default())
    }

    fn connect_client(handle: &HeadlessHandle) -> TestClient {
        TestClient::connect(&handle.socket_name).expect("Failed to connect to compositor")
    }

    // ── Basic lifecycle ──────────────────────────────────────────────────

    #[test]
    #[serial]
    fn client_connects_and_binds_globals() {
        let handle = start_compositor();
        let client = connect_client(&handle);

        assert!(
            client.state.wl_compositor.is_some(),
            "wl_compositor not bound"
        );
        assert!(client.state.wl_shm.is_some(), "wl_shm not bound");
        assert!(client.state.xdg_wm_base.is_some(), "xdg_wm_base not bound");

        handle.stop();
    }

    #[test]
    #[serial]
    fn client_creates_toplevel() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        let toplevel = client.create_toplevel("test-window", 640, 480);
        handle.wait(Duration::from_millis(100));
        let _ = client.roundtrip();

        assert!(
            toplevel.lock().unwrap().configured,
            "Toplevel should be configured"
        );

        handle.stop();
    }

    // ── Gesture: workspace switching ─────────────────────────────────────

    #[test]
    #[serial]
    fn swipe_gesture_state_machine() {
        let handle = start_compositor();

        // Initially idle
        assert_eq!(handle.swipe_gesture_state(), "idle");

        // Begin 3-finger swipe
        handle.swipe_begin();
        assert_eq!(handle.swipe_gesture_state(), "detecting");

        // Horizontal swipe → workspace switching
        handle.swipe_update(20.0, 0.0);
        assert_eq!(handle.swipe_gesture_state(), "workspace_switching");

        // End gesture
        handle.swipe_end();
        assert_eq!(handle.swipe_gesture_state(), "idle");

        handle.stop();
    }

    #[test]
    #[serial]
    fn vertical_swipe_triggers_expose() {
        let handle = start_compositor();

        // Begin 3-finger swipe
        handle.swipe_begin();
        assert_eq!(handle.swipe_gesture_state(), "detecting");

        // Vertical swipe → expose mode
        handle.swipe_update(0.0, -20.0);
        assert_eq!(handle.swipe_gesture_state(), "expose");

        // End gesture
        handle.swipe_end();
        assert_eq!(handle.swipe_gesture_state(), "idle");

        handle.stop();
    }

    // ── Expose mode ──────────────────────────────────────────────────────

    #[test]
    #[serial]
    fn expose_toggle_and_settle() {
        let handle = start_compositor();

        assert!(!handle.is_expose_active());

        // Toggle expose on
        handle.toggle_expose();

        // Should be active (or transitioning)
        assert!(handle.is_expose_active() || handle.is_expose_transitioning());

        // Let animations settle
        let frames = handle.settle(300);
        assert!(
            frames > 0,
            "Expected animation frames during expose transition"
        );

        // Should be fully active after settling
        assert!(handle.is_expose_active());

        // Toggle expose off
        handle.toggle_expose();
        handle.settle(300);
        assert!(!handle.is_expose_active());

        handle.stop();
    }

    // ── Expose with windows ──────────────────────────────────────────────

    #[test]
    #[serial]
    fn expose_with_three_windows() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        // Create 3 windows
        let _w1 = client.create_toplevel("window-1", 640, 480);
        let _w2 = client.create_toplevel("window-2", 800, 600);
        let _w3 = client.create_toplevel("window-3", 400, 300);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();

        assert_eq!(handle.window_count(), 3);

        // Simulate a strong vertical swipe to enter expose
        handle.swipe(&[(0.0, -10.0), (0.0, -50.0), (0.0, -80.0), (0.0, -80.0)]);

        // Let the spring animation finish
        handle.settle(300);

        // Verify expose is active
        assert!(
            handle.is_expose_active(),
            "Expose should be active after strong upward swipe"
        );

        handle.stop();
    }

    // ── Pinch: show desktop ──────────────────────────────────────────────

    #[test]
    #[serial]
    fn pinch_show_desktop() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);
        let _toplevel = client.create_toplevel("show-desktop-window", 400, 300);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        handle.settle(200);

        assert!(!handle.is_show_desktop_active());

        // 4-finger pinch out (spread) to show desktop
        handle.pinch_begin();
        for scale in [1.1f64, 1.3, 1.6, 2.0, 2.5] {
            handle.pinch_update(scale); // scale > 1.0 = spread
            handle.settle(5);
        }
        handle.pinch_end();
        handle.settle(600);

        assert!(
            handle.is_show_desktop_active(),
            "pinch out should activate show desktop"
        );

        // The windows are shown through their expose mirrors while the desktop
        // is revealed, so the real workspace content must be hidden — otherwise
        // the untouched windows keep drawing on top of the mirrors sliding away
        // and the gesture looks like it does nothing.
        let snapshot = handle.scene_snapshot();
        fn find<'a>(
            node: &'a layers::engine::scene::SceneNodeSnapshot,
            key: &str,
        ) -> Option<&'a layers::engine::scene::SceneNodeSnapshot> {
            if node.key == key {
                return Some(node);
            }
            node.children.iter().find_map(|child| find(child, key))
        }
        let workspaces = snapshot
            .nodes
            .iter()
            .find_map(|node| find(node, "workspaces_headless"))
            .expect("no workspaces layer in the scene");
        assert!(
            workspaces.hidden,
            "real workspace content still visible during show desktop"
        );

        // Clicking a window dismisses show desktop, and the mirrors animate
        // back to their places first. The real windows may only take over once
        // that animation ends — swapping them in on the click frame makes the
        // windows snap back with no animation at all.
        handle.pointer_move(760.0, 400.0);
        handle.settle(5);
        let (hidden_on_click, mirrors_on_click) = handle.click_and_sample_show_desktop_exit();
        assert!(
            hidden_on_click,
            "scene swapped the real windows back in on the click frame — the exit animation is skipped"
        );
        assert!(
            mirrors_on_click,
            "render paths drop the mirrors on the click frame — the windows plane snaps back under the flying mirrors"
        );

        handle.settle(600);
        assert!(
            !handle.is_show_desktop_active(),
            "clicking a window should dismiss show desktop"
        );

        handle.stop();
    }

    /// otto-bar takes the keyboard while one of its menus is open and gives
    /// it back when the menu closes. The grant therefore has to fire on every
    /// switch into `Exclusive`, not once per surface — otherwise the second
    /// menu never receives a key. And a press away from the bar has to take
    /// the keyboard off it: that `wl_keyboard.leave` is what closes the menu.
    #[test]
    #[serial]
    fn a_top_panel_is_given_the_keyboard_every_time_it_asks() {
        use otto_kit::testing::{KeyboardInteractivity, Layer};

        let handle = start_compositor();
        let mut client = connect_client(&handle);

        let panel = client.create_layer_surface(
            "test-bar",
            Layer::Top,
            200,
            30,
            KeyboardInteractivity::Exclusive,
        );
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        assert!(
            panel.lock().unwrap().configured,
            "the panel was never configured"
        );
        assert_eq!(
            handle.focused_layer_namespace().as_deref(),
            Some("test-bar"),
            "an exclusive top panel takes the keyboard as it maps"
        );

        // The menu closes: the bar releases the keyboard, and a window takes
        // it, as it would when the user clicks back into their work.
        panel
            .lock()
            .unwrap()
            .set_keyboard_interactivity(KeyboardInteractivity::None);
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(200));

        let _window = client.create_toplevel("some-window", 300, 200);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        handle.focus_window("some-window");
        handle.wait(Duration::from_millis(100));
        assert_eq!(
            handle.focused_layer_namespace(),
            None,
            "the window holds the keyboard once the menu has closed"
        );

        // A second menu opens: the bar asks for the keyboard again and must
        // be given it again.
        panel
            .lock()
            .unwrap()
            .set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(200));
        assert_eq!(
            handle.focused_layer_namespace().as_deref(),
            Some("test-bar"),
            "the grant must fire on every switch into Exclusive, not once per surface"
        );

        // Clicking away from the bar hands the keyboard back to the
        // workspace, so the bar learns the user has moved on.
        handle.pointer_move(900.0, 700.0);
        handle.pointer_click();
        handle.wait(Duration::from_millis(200));
        assert_eq!(
            handle.focused_layer_namespace(),
            None,
            "a press away from the panel must take the keyboard off it"
        );

        handle.stop();
    }

    // ── Layer visibility ─────────────────────────────────────────────────

    #[test]
    #[serial]
    fn scene_snapshot_has_root() {
        let handle = start_compositor();

        let snapshot = handle.scene_snapshot();
        assert!(
            !snapshot.nodes.is_empty(),
            "Scene should have at least the root node"
        );

        // The root should have key "otto_root"
        let root = &snapshot.nodes[0];
        assert_eq!(root.key, "otto_root");

        handle.stop();
    }

    #[test]
    #[serial]
    fn check_layer_hidden_by_key() {
        let handle = start_compositor();

        // The root layer should exist and not be hidden
        let hidden = handle.is_layer_hidden("otto_root");
        assert_eq!(hidden, Some(false), "otto_root should not be hidden");

        // A non-existent layer should return None
        let missing = handle.is_layer_hidden("nonexistent_layer_xyz");
        assert_eq!(missing, None, "Non-existent layer should return None");

        handle.stop();
    }

    // ── Workspace switching ──────────────────────────────────────────────

    #[test]
    #[serial]
    fn workspace_switch_programmatic() {
        let handle = start_compositor();

        let initial = handle.current_workspace_index();
        assert_eq!(initial, 0);

        // Switch to workspace 1
        handle.set_workspace(1);
        handle.settle(300);

        assert_eq!(handle.current_workspace_index(), 1);

        // Switch back
        handle.set_workspace(0);
        handle.settle(300);

        assert_eq!(handle.current_workspace_index(), 0);

        handle.stop();
    }

    // ── Compositor state query via closures ───────────────────────────────

    #[test]
    #[serial]
    fn state_query_window_count() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        let _w1 = client.create_toplevel("query-test-1", 800, 600);
        let _w2 = client.create_toplevel("query-test-2", 400, 300);
        handle.wait(Duration::from_millis(100));
        let _ = client.roundtrip();

        let count = handle.window_count();
        assert!(count >= 2, "Expected at least 2 windows, got {}", count);

        handle.stop();
    }

    // ── Bug: expose should preserve focused window ─────────────────────

    /// Helper: get the window stacking order as a list of titles (bottom to top).
    fn window_order(handle: &HeadlessHandle) -> Vec<String> {
        handle.query(|state| {
            state
                .workspaces
                .spaces_elements()
                .map(|w| w.xdg_title())
                .collect()
        })
    }

    #[test]
    #[serial]
    fn expose_roundtrip_preserves_window_order() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        // Create 3 windows — last opened is on top
        let _w1 = client.create_toplevel("window-1", 640, 480);
        let _w2 = client.create_toplevel("window-2", 800, 600);
        let _w3 = client.create_toplevel("window-3", 400, 300);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();

        assert_eq!(handle.window_count(), 3);

        // Focus window-1 (simulates clicking on it — raises + focuses)
        handle.with_state(|state| {
            let w1_id = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == "window-1")
                .map(|w| w.id())
                .expect("window-1 not found");
            state.workspaces.raise_element(&w1_id, true, true);
            state.set_keyboard_focus_on_surface(&w1_id);
        });
        handle.settle(60);

        // Record stacking order before expose
        let order_before = window_order(&handle);
        eprintln!("Order before expose: {:?}", order_before);

        // Swipe UP to enter expose
        handle.swipe_begin();
        handle.swipe_update(0.0, -10.0);
        handle.swipe_update(0.0, -50.0);
        handle.swipe_update(0.0, -80.0);
        handle.swipe_update(0.0, -80.0);
        handle.swipe_end();
        handle.settle(300);
        assert!(
            handle.is_expose_active(),
            "Expose should be active after swipe up"
        );

        // Swipe DOWN to close expose (without selecting a window)
        handle.swipe_begin();
        handle.swipe_update(0.0, 10.0);
        handle.swipe_update(0.0, 50.0);
        handle.swipe_update(0.0, 80.0);
        handle.swipe_update(0.0, 80.0);
        handle.swipe_end();
        handle.settle(300);
        assert!(
            !handle.is_expose_active(),
            "Expose should be closed after swipe down"
        );

        // Stacking order must be identical
        let order_after = window_order(&handle);
        eprintln!("Order after expose: {:?}", order_after);

        assert_eq!(
            order_before, order_after,
            "Window stacking order should be preserved after expose roundtrip"
        );
    }

    #[test]
    #[serial]
    fn expose_click_raises_window() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        // Create 3 windows — last opened ends up on top
        let _w1 = client.create_toplevel("window-1", 640, 480);
        let _w2 = client.create_toplevel("window-2", 800, 600);
        let _w3 = client.create_toplevel("window-3", 400, 300);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        assert_eq!(handle.window_count(), 3);

        // Record which window is on top before expose
        let top_before = window_order(&handle).last().cloned().unwrap();
        eprintln!("Top window before expose: {}", top_before);

        // Enter expose via swipe
        handle.swipe_begin();
        handle.swipe_update(0.0, -10.0);
        handle.swipe_update(0.0, -50.0);
        handle.swipe_update(0.0, -80.0);
        handle.swipe_update(0.0, -80.0);
        handle.swipe_end();
        handle.settle(300);
        assert!(handle.is_expose_active(), "Expose should be active");

        // Find the expose rect for a window that is NOT currently on top
        let rects = handle.expose_window_rects();
        eprintln!("Expose rects: {:?}", rects);
        assert!(!rects.is_empty(), "Expose should have window rects");

        let target = rects
            .iter()
            .find(|(title, _, _, _, _)| *title != top_before)
            .expect("Should find a non-top window to click");
        let target_title = target.0.clone();
        eprintln!(
            "Clicking on '{}' at physical ({}, {}, {}, {})",
            target_title, target.1, target.2, target.3, target.4
        );

        // Click the center of the target window rect.
        // Rects are in physical pixels; pointer_move takes logical pixels.
        let scale: f64 = handle.query(|state| {
            state
                .workspaces
                .outputs()
                .next()
                .map(|o| o.current_scale().fractional_scale())
                .unwrap_or(1.0)
        });
        let center_x = (target.1 + target.3 / 2.0) as f64 / scale;
        let center_y = (target.2 + target.4 / 2.0) as f64 / scale;
        eprintln!("Pointer move to logical ({}, {})", center_x, center_y);

        // Establish pointer focus on window selector (first move triggers smithay
        // enter, not motion — the selection is only updated on motion events).
        handle.pointer_move(5.0, 300.0);
        handle.settle(2);
        handle.pointer_move(center_x, center_y);
        handle.settle(10);
        handle.pointer_click();
        handle.settle(300);

        assert!(
            !handle.is_expose_active(),
            "Expose should close after clicking a window"
        );

        // The clicked window should now be on top
        let order_after = window_order(&handle);
        let top_after = order_after.last().cloned().unwrap();
        eprintln!("Order after: {:?}", order_after);

        assert_eq!(
            top_after, target_title,
            "Clicked window '{}' should be raised to top, but top is '{}'",
            target_title, top_after
        );
    }

    #[test]
    #[serial]
    fn expose_pointer_selects_hovered_window() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        let _w1 = client.create_toplevel("window-1", 640, 480);
        let _w2 = client.create_toplevel("window-2", 800, 600);
        let _w3 = client.create_toplevel("window-3", 400, 300);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();

        // Enter expose
        handle.swipe_begin();
        handle.swipe_update(0.0, -10.0);
        handle.swipe_update(0.0, -50.0);
        handle.swipe_update(0.0, -80.0);
        handle.swipe_update(0.0, -80.0);
        handle.swipe_end();
        handle.settle(300);
        assert!(handle.is_expose_active(), "Expose should be active");

        // No selection yet
        assert_eq!(
            handle.expose_selected_title(),
            None,
            "No window should be selected before pointer enters any rect"
        );

        let rects = handle.expose_window_rects();
        let scale: f64 = handle.query(|state| {
            state
                .workspaces
                .outputs()
                .next()
                .map(|o| o.current_scale().fractional_scale())
                .unwrap_or(1.0)
        });

        // Establish pointer focus on the window selector area (smithay sends
        // enter on first focus, then motion on subsequent moves within the
        // same target).  Move to a point that lies inside the window selector
        // but outside any window rect.
        handle.pointer_move(5.0, 300.0);
        handle.settle(2);

        // Move pointer over each window rect and verify it becomes selected
        for (title, x, y, w, h) in &rects {
            let cx = (*x + *w / 2.0) as f64 / scale;
            let cy = (*y + *h / 2.0) as f64 / scale;
            handle.pointer_move(cx, cy);
            handle.settle(10);

            let selected = handle.expose_selected_title();
            assert_eq!(
                selected.as_deref(),
                Some(title.as_str()),
                "Moving pointer over '{}' should select it, but selected is {:?}",
                title,
                selected
            );
        }

        // Move pointer away from all rects — selection should clear
        handle.pointer_move(0.0, 0.0);
        handle.settle(10);
        assert_eq!(
            handle.expose_selected_title(),
            None,
            "Moving pointer away should clear selection"
        );
    }

    #[test]
    #[serial]
    fn expose_selection_survives_client_commit() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        let w1 = client.create_toplevel("window-1", 640, 480);
        let _w2 = client.create_toplevel("window-2", 800, 600);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();

        // Enter expose
        handle.swipe(&[(0.0, -10.0), (0.0, -50.0), (0.0, -80.0), (0.0, -80.0)]);
        handle.settle(300);
        assert!(handle.is_expose_active(), "Expose should be active");

        let rects = handle.expose_window_rects();
        let scale: f64 = handle.query(|state| {
            state
                .workspaces
                .outputs()
                .next()
                .map(|o| o.current_scale().fractional_scale())
                .unwrap_or(1.0)
        });
        let target = rects
            .iter()
            .find(|(title, _, _, _, _)| title == "window-2")
            .expect("window-2 should have an expose rect");

        // Establish pointer focus, then hover window-2
        handle.pointer_move(5.0, 300.0);
        handle.settle(2);
        let cx = (target.1 + target.3 / 2.0) as f64 / scale;
        let cy = (target.2 + target.4 / 2.0) as f64 / scale;
        handle.pointer_move(cx, cy);
        handle.settle(10);
        assert_eq!(
            handle.expose_selected_title().as_deref(),
            Some("window-2"),
            "window-2 should be selected while hovered"
        );

        // Another window redraws while the pointer stays put.
        w1.lock().unwrap().commit_frame();
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(100));
        handle.settle(30);

        assert_eq!(
            handle.expose_selected_title().as_deref(),
            Some("window-2"),
            "A client commit must not clear the expose hover selection"
        );

        // A relayout (window geometry changed under the grid) must also keep
        // the hovered window selected.
        handle.with_state(|state| {
            let ws_index = state.workspaces.get_current_workspace_index();
            if let Some(workspace) = state.workspaces.get_workspace_at(ws_index) {
                workspace.window_selector_view.invalidate_layout();
            }
            state.workspaces.expose_update_if_needed();
        });

        assert_eq!(
            handle.expose_selected_title().as_deref(),
            Some("window-2"),
            "An expose relayout must not clear the hover selection"
        );

        // ...and the overlay that draws the highlight must stay visible
        // instead of being blanked for the length of the re-layout animation.
        let overlay_opacity: f32 = handle.query(|state| {
            let ws_index = state.workspaces.get_current_workspace_index();
            state
                .workspaces
                .get_workspace_at(ws_index)
                .map(|w| w.window_selector_view.window_selector_view.opacity())
                .unwrap_or(-1.0)
        });
        assert_eq!(
            overlay_opacity, 1.0,
            "Selection overlay should stay visible across a re-layout"
        );
    }

    #[test]
    #[serial]
    fn expose_preview_repaints_on_client_commit() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        let w1 = client.create_toplevel("window-1", 640, 480);
        let _w2 = client.create_toplevel("window-2", 800, 600);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();

        // Enter expose and let everything come to rest.
        handle.swipe(&[(0.0, -10.0), (0.0, -50.0), (0.0, -80.0), (0.0, -80.0)]);
        handle.settle(300);
        assert!(handle.is_expose_active(), "Expose should be active");
        assert_eq!(
            handle.settle(300),
            0,
            "Scene should be quiescent before the commit"
        );

        // A client redraws while expose is open: its preview mirror has to
        // repaint, or the previews freeze on their last frame (a playing
        // video looks stuck). The compositor loop ticks the engine on its
        // own, so watch the accumulated damage rect rather than a tick's
        // return value.
        handle.with_state(|state| state.layers_engine.clear_damage());
        w1.lock().unwrap().commit_frame();
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(200));
        handle.settle(10);

        let preview_damage = handle.query(|state| {
            let mirror = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == "window-1")
                .map(|w| w.mirror_layer().id)
                .expect("window-1 should have a preview mirror");
            state
                .layers_engine
                .subtree_damage(mirror)
                .map(|r| (r.width(), r.height()))
        });
        assert!(
            preview_damage.is_some_and(|(w, h)| w > 0.0 && h > 0.0),
            "A client commit while expose is open must repaint that window's \
             preview mirror (subtree damage was {preview_damage:?})"
        );
    }

    /// A preview replayed from a recording draws the window's shadow blurs
    /// again on every frame: only drawn into the frame itself can the shadow
    /// be the image it is cached as.
    #[test]
    #[serial]
    fn expose_previews_are_drawn_live() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);
        let _w1 = client.create_toplevel("window-1", 640, 480);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        handle.swipe(&[(0.0, -10.0), (0.0, -50.0), (0.0, -80.0), (0.0, -80.0)]);
        handle.settle(300);
        assert!(handle.is_expose_active(), "Expose should be active");

        let (_, recorded_content) = handle.query(|state| {
            let mirror = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == "window-1")
                .map(|w| usize::from(w.mirror_layer().id))
                .expect("window-1 should have a preview mirror");
            state
                .layers_engine
                .scene()
                .with_renderable_arena(|renderables| renderables[&mirror].debug_ops())
        });
        assert_eq!(recorded_content, -1, "the preview's content is recorded");
    }

    /// A swipe that has already brought the windows home closes exposé as it
    /// ends: there is nothing left to animate, and until exposé is gone every
    /// frame paints all windows in full.
    #[test]
    #[serial]
    fn a_swipe_that_closed_expose_leaves_no_animation() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);
        let _w1 = client.create_toplevel("window-1", 640, 480);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        handle.swipe(&[(0.0, -10.0), (0.0, -50.0), (0.0, -80.0), (0.0, -80.0)]);
        handle.settle(300);
        assert!(handle.is_expose_active(), "Expose should be active");

        handle.swipe_begin();
        for _ in 0..30 {
            handle.swipe_update(0.0, 20.0);
        }
        assert_eq!(handle.is_layer_hidden("expose_headless"), Some(false));
        handle.swipe_end();

        assert!(!handle.is_expose_active());
        assert!(!handle.is_expose_transitioning());
        assert_eq!(handle.is_layer_hidden("expose_headless"), Some(true));
        assert_eq!(handle.is_layer_hidden("workspaces_headless"), Some(false));
        assert_eq!(handle.is_layer_hidden("popup_overlay"), Some(false));
    }

    /// Lifted halfway, exposé animates shut, and stays the one on screen until
    /// it is. The other workspaces are put in place at once, which must not
    /// count as the desktop being back.
    #[test]
    #[serial]
    fn expose_animating_shut_is_not_closed_by_the_other_workspaces() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);
        let _w1 = client.create_toplevel("window-1", 640, 480);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        handle.swipe(&[(0.0, -10.0), (0.0, -50.0), (0.0, -80.0), (0.0, -80.0)]);
        handle.settle(300);
        let workspaces = handle.query(|s| s.workspaces.with_model(|m| m.workspaces.len()));
        assert!(workspaces > 1, "the test needs another workspace");

        handle.swipe(&[(0.0, 10.0), (0.0, 80.0), (0.0, 80.0)]);
        let animating = || {
            handle.query(|s| {
                s.workspaces
                    .is_animating
                    .load(std::sync::atomic::Ordering::Relaxed)
            })
        };
        assert!(!handle.is_expose_active(), "the swipe should close exposé");
        assert!(handle.is_expose_transitioning());
        assert!(animating());
        assert_eq!(handle.is_layer_hidden("popup_overlay"), Some(true));

        handle.settle(300);
        assert!(!animating());
        assert_eq!(handle.is_layer_hidden("expose_headless"), Some(true));
        assert_eq!(handle.is_layer_hidden("popup_overlay"), Some(false));
    }

    #[test]
    #[serial]
    fn expose_gesture_close_raises_hovered_window() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        // Open 4 windows — w4 ends up on top
        let _w1 = client.create_toplevel("window-1", 640, 480);
        let _w2 = client.create_toplevel("window-2", 800, 600);
        let _w3 = client.create_toplevel("window-3", 400, 300);
        let _w4 = client.create_toplevel("window-4", 500, 400);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        assert_eq!(handle.window_count(), 4);

        let order_before = window_order(&handle);
        let top_before = order_before.last().cloned().unwrap();
        assert_eq!(
            top_before, "window-4",
            "window-4 should be on top initially"
        );

        // Enter expose via swipe
        handle.swipe_begin();
        handle.swipe_update(0.0, -10.0);
        handle.swipe_update(0.0, -50.0);
        handle.swipe_update(0.0, -80.0);
        handle.swipe_update(0.0, -80.0);
        handle.swipe_end();
        handle.settle(300);
        assert!(handle.is_expose_active(), "Expose should be active");

        // Find the expose rect for window-1 (the bottom-most window)
        let rects = handle.expose_window_rects();
        let scale: f64 = handle.query(|state| {
            state
                .workspaces
                .outputs()
                .next()
                .map(|o| o.current_scale().fractional_scale())
                .unwrap_or(1.0)
        });
        let target = rects
            .iter()
            .find(|(title, _, _, _, _)| title == "window-1")
            .expect("window-1 should have an expose rect");

        // Establish pointer focus, then hover window-1
        handle.pointer_move(5.0, 300.0);
        handle.settle(2);
        let cx = (target.1 + target.3 / 2.0) as f64 / scale;
        let cy = (target.2 + target.4 / 2.0) as f64 / scale;
        handle.pointer_move(cx, cy);
        handle.settle(10);
        assert_eq!(
            handle.expose_selected_title().as_deref(),
            Some("window-1"),
            "window-1 should be selected"
        );

        // Close expose via downward swipe gesture (no click)
        handle.swipe_begin();
        handle.swipe_update(0.0, 10.0);
        handle.swipe_update(0.0, 50.0);
        handle.swipe_update(0.0, 80.0);
        handle.swipe_update(0.0, 80.0);
        handle.swipe_end();
        handle.settle(300);
        assert!(!handle.is_expose_active(), "Expose should be closed");

        // window-1 must now be on top
        let order_after = window_order(&handle);
        let top_after = order_after.last().cloned().unwrap();
        assert_eq!(
            top_after, "window-1",
            "Hovered window-1 should be raised to top after gesture close, but top is '{}'",
            top_after
        );
    }

    // ── Scene JSON for debugging ─────────────────────────────────────────

    #[test]
    #[serial]
    fn scene_json_is_valid() {
        let handle = start_compositor();

        let json = handle.scene_json();
        assert!(!json.is_empty(), "Scene JSON should not be empty");
        assert!(
            json.contains("otto_root"),
            "Scene JSON should contain root node"
        );

        // Should be valid JSON
        let parsed: Result<serde_json::Value, _> = serde_json::from_str(&json);
        assert!(parsed.is_ok(), "Scene JSON should be valid: {}", json);

        handle.stop();
    }

    // ── Direct scanout candidate selection ───────────────────────────────
    //
    // These tests exercise `Workspaces::get_plane_candidates()` — the
    // selector the udev render path uses to decide which client windows are
    // promoted to KMS plane scanout. A window is a candidate when no overlay
    // UI (expose, app switcher, OSD, layer-shell chrome) overlaps it, it is
    // not animating/minimizing, owns no popups, and is not covered by a
    // higher window; the set is capped at the promotion limit.

    /// Titles of the current scanout candidates, top-most first.
    fn scanout_candidate_titles(handle: &HeadlessHandle) -> Vec<String> {
        handle.query(|state| {
            let Some(output) = state.workspaces.outputs().next().cloned() else {
                return Vec::new();
            };
            state
                .workspaces
                .get_plane_candidates(&output)
                .raw
                .iter()
                .filter_map(|id| {
                    state
                        .workspaces
                        .get_window_for_surface(id)
                        .map(|w| w.xdg_title())
                })
                .collect()
        })
    }

    /// Wait until animations from compositor startup have settled, so
    /// `get_plane_candidates()` reflects the steady state.
    ///
    /// Note: in headless mode the workspace `is_animating` flag isn't
    /// reset by the udev render loop (which doesn't run), so we also
    /// clear it explicitly to put the compositor into a stable state
    /// the eligibility predicate can return true for.
    fn settle_animations(handle: &HeadlessHandle) {
        handle.settle(300);
        handle.with_state(|state| {
            state
                .workspaces
                .is_animating
                .store(false, std::sync::atomic::Ordering::Relaxed);
        });
    }

    #[test]
    #[serial]
    fn scanout_candidate_with_no_clients_is_none() {
        let handle = start_compositor();
        settle_animations(&handle);

        // Diagnostic: query each global gate individually so a failure
        // pinpoints which one is active.
        let (show_all, app_switcher_alive, osd, animating): (bool, bool, bool, bool) = handle
            .query(|state| {
                (
                    state.workspaces.get_show_all(),
                    {
                        use otto::focus::IsAlive;
                        state.workspaces.app_switcher.alive()
                    },
                    state.workspaces.osd.is_visible(),
                    state
                        .workspaces
                        .is_animating
                        .load(std::sync::atomic::Ordering::Relaxed),
                )
            });

        eprintln!(
            "show_all={show_all} app_switcher={app_switcher_alive} \
             osd={osd} animating={animating}"
        );

        let candidates = scanout_candidate_titles(&handle);
        assert!(
            candidates.is_empty(),
            "No candidates when no clients are connected, got {candidates:?}"
        );

        handle.stop();
    }

    #[test]
    #[serial]
    fn scanout_candidate_with_one_toplevel_returns_it() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        // Sized to fit above the dock: the dock bar is a scanout occluder, so
        // a window tall enough to reach the bottom-centre strip of the
        // 960x540-logical headless desktop is legitimately not promotable.
        let _w = client.create_toplevel("scanout-only-window", 400, 300);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        settle_animations(&handle);

        let candidates = scanout_candidate_titles(&handle);
        assert_eq!(
            candidates,
            vec!["scanout-only-window".to_string()],
            "One windowed toplevel + no overlays → it is the only candidate"
        );

        handle.stop();
    }

    #[test]
    #[serial]
    fn scanout_candidate_returns_topmost_after_raise() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        // All three must clear the dock strip — whichever is on top has to be
        // promotable for the assertions below to mean anything.
        let _w1 = client.create_toplevel("bottom-window", 400, 300);
        let _w2 = client.create_toplevel("middle-window", 360, 240);
        let _w3 = client.create_toplevel("top-window", 320, 200);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        settle_animations(&handle);

        // Last-created window is on top by default.
        let top = scanout_candidate_titles(&handle);
        assert_eq!(top.first().map(String::as_str), Some("top-window"));

        // Raise bottom-window to the top.
        handle.with_state(|state| {
            let id = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == "bottom-window")
                .map(|w| w.id())
                .expect("bottom-window not found");
            state.workspaces.raise_element(&id, true, true);
        });
        handle.settle(60);

        let top_after = scanout_candidate_titles(&handle);
        assert_eq!(
            top_after.first().map(String::as_str),
            Some("bottom-window"),
            "After raising bottom-window, it should be the scanout candidate"
        );

        handle.stop();
    }

    /// A subsurface drawn past its window — Files' Peek, centred on the
    /// display — is composited into the windows plane, so the window it hangs
    /// over must not be promoted: its plane would cover the panel.
    #[test]
    #[serial]
    fn subsurface_past_its_window_keeps_the_window_below_off_a_plane() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        let _below = client.create_toplevel("below-window", 300, 200);
        let top = client.create_toplevel("overhang-window", 300, 200);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        // Side by side, like two tiles.
        handle.move_window("below-window", 400, 100);
        handle.move_window("overhang-window", 50, 100);
        settle_animations(&handle);

        assert_eq!(
            scanout_candidate_titles(&handle),
            vec!["overhang-window".to_string(), "below-window".to_string()],
            "two windows that do not overlap both go to planes"
        );

        // Entirely outside its own window, so the top window stays eligible,
        // and reaching across the gap into the window below.
        // The window declares its geometry, as Files does — without it the
        // geometry would be the whole surface tree, subsurface included.
        let (parent, xdg_surface) = {
            let top = top.lock().unwrap();
            (top.surface.clone(), top.xdg_surface.clone().unwrap())
        };
        xdg_surface.set_window_geometry(0, 0, 300, 200);
        let _panel = client.create_subsurface(&parent, 320, 40, 200, 120);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        // The geometry change re-places the window; put both back.
        handle.move_window("below-window", 400, 100);
        handle.move_window("overhang-window", 50, 100);
        settle_animations(&handle);
        assert_eq!(
            handle.window_logical_geometry("overhang-window"),
            Some((50, 100, 300, 200)),
            "the windows must still sit side by side, not overlapping"
        );

        assert_eq!(
            scanout_candidate_titles(&handle),
            vec!["overhang-window".to_string()],
            "the window under the overhanging subsurface must stay composited"
        );

        handle.stop();
    }

    #[test]
    #[serial]
    fn expose_blocks_scanout_eligibility() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        let _w = client.create_toplevel("hidden-by-expose", 400, 300);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();
        settle_animations(&handle);

        // Sanity check: window is a candidate before expose.
        let before = scanout_candidate_titles(&handle);
        assert!(!before.is_empty(), "Candidate exists before expose opens");

        // Open expose.
        handle.toggle_expose();
        handle.settle(300);
        assert!(handle.is_expose_active(), "Expose should be active");

        let during = scanout_candidate_titles(&handle);
        assert!(
            during.is_empty(),
            "Expose mode must block scanout candidates (overlay UI visible), got {during:?}"
        );

        // Close expose — candidates return.
        handle.toggle_expose();
        settle_animations(&handle);
        assert!(!handle.is_expose_active(), "Expose should be closed");

        let after = scanout_candidate_titles(&handle);
        assert!(
            !after.is_empty(),
            "Candidates should return after expose closes"
        );

        handle.stop();
    }

    // ── ext-background-effect-v1 ─────────────────────────────────────────

    /// A client that commits a blur region through the standard protocol
    /// gets the same frost an otto-kit popup gets: its surface layer flips to
    /// `BackgroundBlur` and the window counts as carrying a compositor-drawn
    /// material (so it stays off a raw scanout plane). Destroying the effect
    /// object takes both back on the next commit.
    #[test]
    #[serial]
    fn background_effect_blur_follows_commits() {
        use layers::types::BlendMode;

        let handle = start_compositor();
        let mut client = connect_client(&handle);

        let toplevel = client.create_toplevel("blur-me", 640, 480);
        handle.wait(Duration::from_millis(100));
        let _ = client.roundtrip();

        assert_eq!(
            client.state.background_effect_capabilities,
            Some(1),
            "the global must advertise the blur capability on bind"
        );

        fn material_and_blend(handle: &HeadlessHandle, title: &'static str) -> (bool, BlendMode) {
            handle.query(move |state| {
                let window = state
                    .workspaces
                    .spaces_elements()
                    .find(|w| w.xdg_title() == title)
                    .expect("window mapped");
                let blend = state
                    .surface_layers
                    .get(&window.id())
                    .expect("surface layer")
                    .render_layer()
                    .blend_mode;
                (window.has_material(), blend)
            })
        }

        assert_eq!(
            material_and_blend(&handle, "blur-me"),
            (false, BlendMode::Normal),
            "a plain window starts without a material"
        );

        // Pending until the surface commits: the region alone changes nothing.
        let surface = toplevel.lock().unwrap().surface.clone();
        let effect = client
            .request_background_blur(&surface, 640, 480)
            .expect("ext_background_effect_manager_v1 advertised");
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(50));
        assert_eq!(
            material_and_blend(&handle, "blur-me"),
            (false, BlendMode::Normal),
            "set_blur_region is double-buffered"
        );

        toplevel.lock().unwrap().commit_frame();
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(100));
        assert_eq!(
            material_and_blend(&handle, "blur-me"),
            (true, BlendMode::BackgroundBlur),
            "the commit applies the blur to the surface layer"
        );

        // Destroying the effect removes the blur on the next commit.
        effect.destroy();
        let _ = client.roundtrip();
        toplevel.lock().unwrap().commit_frame();
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(100));
        assert_eq!(
            material_and_blend(&handle, "blur-me"),
            (false, BlendMode::Normal),
            "destroying the effect object takes the blur back"
        );

        handle.stop();
    }

    // ── Expose: moving a window to another workspace ─────────────────────

    /// Pick a preview up in expose and drop it on another workspace's
    /// thumbnail: the source grid must re-layout for the windows that stay,
    /// and the target grid must pick the moved one up.
    #[test]
    #[serial]
    fn expose_drag_window_to_other_workspace() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);

        let _w1 = client.create_toplevel("window-1", 640, 480);
        let _w2 = client.create_toplevel("window-2", 800, 600);
        let _w3 = client.create_toplevel("window-3", 400, 300);
        handle.wait(Duration::from_millis(200));
        let _ = client.roundtrip();

        handle.toggle_expose();
        handle.settle(300);
        let before = handle.expose_window_rects();
        assert_eq!(before.len(), 3);

        // Grid rects are physical; the pointer takes logical coordinates.
        let scale = handle.query(|state| {
            state
                .workspaces
                .outputs()
                .next()
                .map(|o| o.current_scale().fractional_scale())
                .unwrap_or(1.0)
        }) as f32;

        // The second workspace, addressed the way the drop targets are: by
        // workspace *view* index, not by position.
        let second = handle
            .query(|state| {
                state
                    .workspaces
                    .with_model(|m| m.workspaces.get(1).map(|w| w.index))
            })
            .expect("a second workspace");
        let target = handle
            .query(move |state| {
                state
                    .workspaces
                    .focused_output_selector()
                    .and_then(|selector| {
                        selector
                            .get_drop_targets()
                            .iter()
                            .find(|t| t.workspace_index == second)
                            .map(|t| {
                                let b = t.drop_layer.render_bounds_transformed();
                                (b.left(), b.top(), b.width(), b.height())
                            })
                    })
            })
            .expect("a drop target for the second workspace");

        // Pick window-3 up. The first motion after entering the selector only
        // delivers `enter`, so hover (and with it the pressed selection) needs
        // a second one.
        let (moved_title, x, y, w, h) = before[2].clone();
        let (sx, sy) = ((x + w / 2.0) / scale, (y + h / 2.0) / scale);
        handle.pointer_move(sx as f64, sy as f64);
        handle.settle(5);
        handle.pointer_move(sx as f64 + 1.0, sy as f64);
        handle.settle(5);
        handle.pointer_press();
        handle.pointer_move(sx as f64 + 4.0, sy as f64 - 4.0);
        handle.settle(20);
        assert!(
            handle.query(|state| state.workspaces.is_window_selector_dragging()),
            "drag should have started past the threshold"
        );

        // Drop it on the second workspace's thumbnail.
        let (tx, ty) = (
            (target.0 + target.2 / 2.0) / scale,
            (target.1 + target.3 / 2.0) / scale,
        );
        for i in 1..=10 {
            let f = i as f32 / 10.0;
            handle.pointer_move((sx + (tx - sx) * f) as f64, (sy + (ty - sy) * f) as f64);
            handle.settle(3);
        }
        assert_eq!(
            handle.query(|state| state
                .workspaces
                .focused_output_selector()
                .and_then(|s| s.get_drop_hover())),
            Some(second),
            "the thumbnail under the dragged preview should be the drop target"
        );
        // The drop itself must re-lay the grid out. The drag already laid the
        // source grid out without the dragged window when it was picked up, so
        // a drop that leans on the cached layout applies nothing here and the
        // grid stays as dropped until an unrelated commit moves it.
        handle.pointer_release();
        let frames = handle.settle(300);
        assert!(
            frames > 0,
            "the drop should animate the grids into their new layout"
        );

        // Nothing is under the pointer in the grid the window just left — it
        // is over the strip — so no preview may be left highlighted.
        assert_eq!(
            handle.expose_selected_title(),
            None,
            "the source grid should hold no selection after the drop"
        );
        // The pointer lingers on the strip afterwards, as it does for real.
        for d in [1.0f32, 2.0, 3.0] {
            handle.pointer_move((tx + d) as f64, (ty + d) as f64);
            handle.settle(5);
        }
        assert_eq!(handle.expose_selected_title(), None);
        // Source grid: the moved window is gone and the rest have re-laid out.
        let after = handle.expose_window_rects();
        assert_eq!(after.len(), 2, "source grid should hold 2 previews");
        assert!(
            !after.iter().any(|(title, ..)| *title == moved_title),
            "moved window should be gone from the source grid"
        );
        assert!(
            after[0] != before[0],
            "the previews that stay should re-layout, got {after:#?}"
        );

        // Target grid: the moved window arrived.
        let target_rects = handle.query(|state| {
            let Some(workspace) = state.workspaces.get_workspace_at(1) else {
                return Vec::new();
            };
            let selector = workspace.window_selector_view.clone();
            let rects = selector.view.get_state().rects;
            rects
                .iter()
                .filter_map(|r| r.window_id.as_ref().map(|_| r.window_title.clone()))
                .collect::<Vec<_>>()
        });
        assert_eq!(target_rects, vec![moved_title]);

        handle.stop();
    }

    // ── Closing windows fade out ─────────────────────────────────────────

    /// Map a window with a subsurface and return its id, plus the scene
    /// nodes of the root and subsurface layers.
    fn map_window_with_subsurface(
        handle: &HeadlessHandle,
        client: &mut TestClient,
        title: &'static str,
    ) -> (
        std::sync::Arc<std::sync::Mutex<otto_kit::testing::TestToplevel>>,
        (
            wayland_client::protocol::wl_surface::WlSurface,
            wayland_client::protocol::wl_subsurface::WlSubsurface,
            otto_kit::testing::ShmBuffer,
        ),
    ) {
        let toplevel = client.create_toplevel(title, 400, 300);
        handle.wait(Duration::from_millis(100));
        let _ = client.roundtrip();
        let parent = toplevel.lock().unwrap().surface.clone();
        let sub = client.create_subsurface(&parent, 20, 20, 100, 100);
        toplevel.lock().unwrap().commit_frame();
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(100));
        (toplevel, sub)
    }

    /// Every layer the engine holds, whatever tree it is in. Not taken from a
    /// scene snapshot, which leaves out layers that are marked for deletion:
    /// one the engine never gets round to freeing has to count.
    fn layer_count(handle: &HeadlessHandle) -> usize {
        handle.query(|state| {
            state.layers_engine.scene().with_arena(|arena| {
                arena
                    .iter_node_ids()
                    .filter(|id| arena.get(*id).is_some_and(|node| !node.is_removed()))
                    .count()
            })
        })
    }

    /// A window, its subsurfaces and its dock icon take all their layers with
    /// them, also those that were never shown. A layer that never got a parent
    /// is not deleted with the window's and would stay for the session.
    #[test]
    #[serial]
    fn opening_and_closing_windows_leaves_no_layers_behind() {
        let handle = start_compositor();
        let open_and_close = |windows: usize| {
            let mut client = connect_client(&handle);
            for _ in 0..windows {
                let toplevel = client.create_toplevel("leaky", 400, 300);
                handle.wait(Duration::from_millis(60));
                let _ = client.roundtrip();
                let surface = toplevel.lock().unwrap().surface.clone();
                client.create_unmapped_subsurface(&surface);
                toplevel.lock().unwrap().commit_frame();
                let _ = client.roundtrip();
            }
            handle.settle(300);
            assert_eq!(handle.window_count(), windows);
            drop(client);
            // The windows fade out, then the dock lets go of the app's icon.
            for _ in 0..4 {
                handle.wait(Duration::from_millis(300));
                handle.settle(300);
            }
            assert_eq!(handle.window_count(), 0);
            layer_count(&handle)
        };

        // The first round creates what the app keeps for good: its icon.
        let settled = open_and_close(1);
        assert_eq!(open_and_close(1), settled);
        assert_eq!(open_and_close(3), settled);

        handle.stop();
    }

    /// A style is put on the layer its surface already has, so styling a
    /// window adds none.
    #[test]
    #[serial]
    fn styling_a_surface_adds_no_layer() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);
        let toplevel = client.create_toplevel("styled", 400, 300);
        handle.wait(Duration::from_millis(60));
        let _ = client.roundtrip();
        let surface = toplevel.lock().unwrap().surface.clone();
        handle.settle(300);
        let before = layer_count(&handle);

        let _style = client.request_rounded(&surface);
        let _ = client.roundtrip();
        toplevel.lock().unwrap().commit_frame();
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(60));
        handle.settle(300);
        assert_eq!(layer_count(&handle), before);

        handle.stop();
    }

    /// A client may destroy a subsurface's `wl_surface` before its
    /// `wl_subsurface`. The dying surface is then still in its window's tree,
    /// and must not be given a new layer.
    #[test]
    #[serial]
    fn a_surface_destroyed_before_its_subsurface_leaves_no_layer() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);
        let toplevel = client.create_toplevel("host", 400, 300);
        handle.wait(Duration::from_millis(60));
        let _ = client.roundtrip();
        let parent = toplevel.lock().unwrap().surface.clone();
        handle.settle(300);
        let before = layer_count(&handle);

        let (surface, subsurface) = client.create_unmapped_subsurface(&parent);
        surface.destroy();
        subsurface.destroy();
        let _ = client.roundtrip();
        toplevel.lock().unwrap().commit_frame();
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(60));
        handle.settle(300);
        assert_eq!(layer_count(&handle), before);

        handle.stop();
    }

    /// Every client that quits destroys its toplevel and its surfaces in one
    /// flush. The window keeps drawing its last frame while it fades, so the
    /// surface layers (root and subsurface) must outlive the surfaces and
    /// go together with the window layer once the fade has ended.
    #[test]
    #[serial]
    fn closing_window_keeps_its_content_while_it_fades() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);
        let (toplevel, (sub_surface, sub_subsurface, _sub_buffer)) =
            map_window_with_subsurface(&handle, &mut client, "fading");
        settle_animations(&handle);

        let (window_id, root_node, sub_node) = handle.query(|state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == "fading")
                .expect("window mapped");
            let root = state
                .surface_layers
                .get(&window.id())
                .expect("root surface layer")
                .id();
            let sub = state
                .surface_layers
                .iter()
                .find(|(id, _)| **id != window.id())
                .map(|(_, layer)| layer.id())
                .expect("subsurface layer");
            (window.id(), root, sub)
        });

        // Quit the way a client does: role objects first, then the surfaces.
        {
            let top = toplevel.lock().unwrap();
            top.toplevel.as_ref().unwrap().destroy();
            top.xdg_surface.as_ref().unwrap().destroy();
            sub_subsurface.destroy();
            sub_surface.destroy();
            top.surface.destroy();
        }
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(30));
        handle.tick(1.0 / 60.0);

        let (closing, view_alive, content_children, root_alive, sub_alive, root_children) = handle
            .query(move |state| {
                let closing = state.workspaces.closing_window_views();
                let view = closing
                    .iter()
                    .find(|(id, _)| *id == window_id)
                    .map(|(_, view)| view.clone());
                let engine = &state.layers_engine;
                (
                    closing.len(),
                    view.as_ref().is_some_and(|v| v.is_alive()),
                    view.as_ref()
                        .map(|v| v.content_layer.children_nodes())
                        .unwrap_or_default(),
                    engine.is_layer_alive(&root_node),
                    engine.is_layer_alive(&sub_node),
                    engine
                        .get_layer(&root_node)
                        .map(|l| l.children_nodes())
                        .unwrap_or_default(),
                )
            });
        assert_eq!(closing, 1, "the closed window is fading out");
        assert!(view_alive, "the window layer is still in the scene");
        assert!(
            content_children.contains(&root_node) && root_alive,
            "the root surface layer stays under the content layer during the fade"
        );
        assert!(
            root_children.contains(&sub_node) && sub_alive,
            "the subsurface layer stays under the root during the fade"
        );

        // The fade ends, and the next loop turn reaps the whole subtree.
        settle_animations(&handle);
        handle.wait(Duration::from_millis(50));
        handle.tick(1.0 / 60.0);
        let (closing, root_alive, sub_alive) = handle.query(move |state| {
            (
                state.workspaces.closing_window_views().len(),
                state.layers_engine.is_layer_alive(&root_node),
                state.layers_engine.is_layer_alive(&sub_node),
            )
        });
        assert_eq!(closing, 0, "the window is reaped once faded");
        assert!(
            !root_alive && !sub_alive,
            "the surface layers go with the window layer"
        );

        handle.stop();
    }

    /// A client that quits by dropping its connection destroys nothing
    /// itself; the server tears its objects down in id order, so the
    /// surfaces die before the toplevel does. The window still fades out
    /// showing its last frame.
    #[test]
    #[serial]
    fn window_of_disconnected_client_fades_out() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);
        let (toplevel, sub) = map_window_with_subsurface(&handle, &mut client, "vanishing");
        settle_animations(&handle);

        let (window_id, root_node, sub_node) = handle.query(|state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == "vanishing")
                .expect("window mapped");
            let root = state
                .surface_layers
                .get(&window.id())
                .expect("root surface layer")
                .id();
            let sub = state
                .surface_layers
                .iter()
                .find(|(id, _)| **id != window.id())
                .map(|(_, layer)| layer.id())
                .expect("subsurface layer");
            (window.id(), root, sub)
        });

        drop(sub);
        drop(toplevel);
        drop(client);
        handle.wait(Duration::from_millis(50));
        handle.tick(1.0 / 60.0);

        let (closing, content_children, root_alive, sub_alive, root_children) =
            handle.query(move |state| {
                let closing = state.workspaces.closing_window_views();
                let view = closing
                    .iter()
                    .find(|(id, _)| *id == window_id)
                    .map(|(_, view)| view.clone());
                let engine = &state.layers_engine;
                (
                    closing.len(),
                    view.as_ref()
                        .map(|v| v.content_layer.children_nodes())
                        .unwrap_or_default(),
                    engine.is_layer_alive(&root_node),
                    engine.is_layer_alive(&sub_node),
                    engine
                        .get_layer(&root_node)
                        .map(|l| l.children_nodes())
                        .unwrap_or_default(),
                )
            });
        assert_eq!(closing, 1, "the window of the gone client is fading out");
        assert!(
            content_children.contains(&root_node) && root_alive,
            "the root surface layer stays under the content layer during the fade"
        );
        assert!(
            root_children.contains(&sub_node) && sub_alive,
            "the subsurface layer stays under the root during the fade"
        );

        settle_animations(&handle);
        handle.wait(Duration::from_millis(50));
        handle.tick(1.0 / 60.0);
        let (closing, root_alive, sub_alive) = handle.query(move |state| {
            (
                state.workspaces.closing_window_views().len(),
                state.layers_engine.is_layer_alive(&root_node),
                state.layers_engine.is_layer_alive(&sub_node),
            )
        });
        assert_eq!(closing, 0, "the window is reaped once faded");
        assert!(
            !root_alive && !sub_alive,
            "the surface layers go with the window layer"
        );

        handle.stop();
    }

    /// A window on its own plane closes: its layer must be back under the
    /// workspace's windows container before the fade starts, or it fades in
    /// the plane container the next promotion assumes empty.
    #[test]
    #[serial]
    fn closing_promoted_window_fades_in_the_windows_tree() {
        let handle = start_compositor();
        let mut client = connect_client(&handle);
        let (toplevel, (sub_surface, sub_subsurface, _sub_buffer)) =
            map_window_with_subsurface(&handle, &mut client, "promoted");
        settle_animations(&handle);

        let (window_id, output_name, window_node) = handle.query(|state| {
            let window = state
                .workspaces
                .spaces_elements()
                .find(|w| w.xdg_title() == "promoted")
                .expect("window mapped");
            let output = state
                .workspaces
                .output_workspaces
                .keys()
                .next()
                .expect("an output")
                .clone();
            let view = state
                .workspaces
                .get_window_view(&window.id())
                .expect("window view");
            assert!(
                state
                    .workspaces
                    .set_promoted_window(&output, Some(&window.id())),
                "promotion changes the plane assignment"
            );
            let ows = &state.workspaces.output_workspaces[&output];
            assert!(
                ows.promoted_plane
                    .children_nodes()
                    .contains(&view.window_layer.id()),
                "the window layer moved into the plane container"
            );
            (window.id(), output, view.window_layer.id())
        });

        {
            let top = toplevel.lock().unwrap();
            top.toplevel.as_ref().unwrap().destroy();
            top.xdg_surface.as_ref().unwrap().destroy();
            sub_subsurface.destroy();
            sub_surface.destroy();
            top.surface.destroy();
        }
        let _ = client.roundtrip();
        handle.wait(Duration::from_millis(30));

        let (closing, in_plane, in_windows) = handle.query(move |state| {
            let closing = state
                .workspaces
                .closing_window_views()
                .iter()
                .any(|(id, _)| *id == window_id);
            let ows = &state.workspaces.output_workspaces[&output_name];
            let in_plane = ows.promoted_plane.children_nodes().contains(&window_node);
            let in_windows = ows.workspace_views[ows.current_workspace]
                .windows_layer
                .children_nodes()
                .contains(&window_node);
            (closing, in_plane, in_windows)
        });
        assert!(closing, "the closed window is fading out");
        assert!(!in_plane, "the fading layer left the plane container");
        assert!(
            in_windows,
            "the fading layer is back under the windows container"
        );

        handle.stop();
    }
}
