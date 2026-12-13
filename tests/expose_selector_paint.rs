//! What the exposé workspace strip paints, checked in pixels: the drop-target
//! darkening while a window is carried onto a workspace.
//!
//! Which preview is the drop target is covered by `workspace_selector`; this
//! checks that the state reaches the screen, which a lay-rs caching detail
//! can silently stop (a colour filter only applies to an image-cached layer).

#[cfg(feature = "headless")]
mod support;

#[cfg(feature = "headless")]
mod expose_selector_paint_tests {
    use crate::support::rgba;
    use layers::skia;
    use otto::headless::{HeadlessConfig, HeadlessHandle};
    use otto_kit::testing::TestClient;
    use serial_test::serial;
    use std::time::Duration;

    const SIZE: (i32, i32) = (1920, 1080);
    /// Stripe width of the wallpaper, in wallpaper pixels.
    const STRIPE: u32 = 8;

    fn find<'a>(
        nodes: &'a [layers::engine::scene::SceneNodeSnapshot],
        key: &str,
    ) -> Option<&'a layers::engine::scene::SceneNodeSnapshot> {
        nodes.iter().find_map(|n| {
            if n.key == key {
                Some(n)
            } else {
                find(&n.children, key)
            }
        })
    }

    /// Bounds of a layer in physical px (the output runs at scale 1, so also
    /// logical).
    fn bounds(handle: &HeadlessHandle, key: &str) -> (f32, f32, f32, f32) {
        let snap = handle.scene_snapshot();
        let b = &find(&snap.nodes, key)
            .unwrap_or_else(|| panic!("layer {key} not in scene"))
            .global_bounds;
        (b.x, b.y, b.width, b.height)
    }

    /// Blue and white vertical stripes: a backdrop whose blur is plain to
    /// see, unlike a solid colour's.
    fn striped_wallpaper() -> String {
        let mut surface = skia::surfaces::raster_n32_premul((256, 256)).unwrap();
        let canvas = surface.canvas();
        canvas.clear(skia::Color::WHITE);
        let mut paint = skia::Paint::default();
        paint.set_color(skia::Color::from_rgb(20, 20, 160));
        for i in (0..256 / STRIPE).step_by(2) {
            let x = (i * STRIPE) as f32;
            canvas.draw_rect(skia::Rect::from_xywh(x, 0.0, STRIPE as f32, 256.0), &paint);
        }
        let data = surface
            .image_snapshot()
            .encode(None, skia::EncodedImageFormat::PNG, 100)
            .unwrap();
        let path = std::env::temp_dir().join(format!(
            "otto-test-expose-stripes-{}.png",
            std::process::id()
        ));
        std::fs::write(&path, data.as_bytes()).unwrap();
        path.to_string_lossy().into_owned()
    }

    /// The output drawn whole, as RGBA.
    fn frame(handle: &HeadlessHandle) -> Vec<u8> {
        handle.query(|state| {
            let ows = state.workspaces.output_workspaces.values().next().unwrap();
            let root = ows.output_layer.id();
            let scene = state.layers_engine.scene().clone();
            std::thread::spawn(move || {
                let mut surface = skia::surfaces::raster_n32_premul(SIZE).unwrap();
                scene.with_arena(|arena| {
                    scene.with_renderable_arena(|renderables| {
                        layers::drawing::render_node_tree(
                            root,
                            arena,
                            renderables,
                            surface.canvas(),
                            1.0,
                            None,
                            None,
                            None,
                        );
                    })
                });
                rgba(&surface.image_snapshot())
            })
            .join()
            .unwrap()
        })
    }

    fn pixel(frame: &[u8], x: i32, y: i32) -> [f32; 3] {
        let i = ((y * SIZE.0 + x) * 4) as usize;
        [frame[i] as f32, frame[i + 1] as f32, frame[i + 2] as f32]
    }

    /// Mean luminance over a rect.
    fn luminance(frame: &[u8], (x, y, w, h): (i32, i32, i32, i32)) -> f32 {
        let mut sum = 0.0;
        for py in y..y + h {
            for px in x..x + w {
                let [r, g, b] = pixel(frame, px, py);
                sum += 0.2126 * r + 0.7152 * g + 0.0722 * b;
            }
        }
        sum / (w * h) as f32
    }

    /// Exposé open on a striped desktop with one window and a second, empty
    /// workspace; returns the handle and that empty workspace's index.
    fn open_expose() -> (HeadlessHandle, TestClient, usize) {
        let wallpaper = striped_wallpaper();
        let handle = HeadlessHandle::start(HeadlessConfig {
            scale: Some(1.0),
            ..Default::default()
        });
        handle.settle(200);
        handle.set_background(&wallpaper);
        let mut client = TestClient::connect(&handle.socket_name).expect("client");
        client.create_toplevel_with_app_id("Wanderer", "org.otto.Wanderer", 640, 480);
        handle.wait(Duration::from_millis(100));
        let _ = client.roundtrip();
        handle.settle(300);
        handle.with_state(|state| {
            state.workspaces.add_workspace_to_output("headless");
        });
        handle.settle(300);
        handle.toggle_expose();
        handle.settle(500);

        // A removable workspace is one that is not on screen.
        let snap = handle.scene_snapshot();
        let target = (0..8)
            .find(|i| {
                find(
                    &snap.nodes,
                    &format!("workspace_selector_desktop_remove_{i}"),
                )
                .is_some()
            })
            .expect("a workspace other than the current one");

        // Smithay sends an enter on first focus and motion only afterwards.
        handle.pointer_move(5.0, 5.0);
        handle.settle(50);
        (handle, client, target)
    }

    /// Carrying a window onto a workspace preview darkens that preview.
    #[test]
    #[serial]
    fn the_drop_target_darkens_under_a_dragged_window() {
        let (handle, _client, target) = open_expose();
        let preview = bounds(
            &handle,
            &format!("workspace_selector_desktop_content_{target}"),
        );
        // A band down the preview's left edge, clear of the dragged window
        // that lands over its centre.
        let band = (
            preview.0 as i32 + 12,
            preview.1 as i32 + 12,
            40,
            preview.3 as i32 - 24,
        );
        let before = luminance(&frame(&handle), band);

        let window = handle
            .expose_window_rects()
            .into_iter()
            .find(|r| r.0 == "Wanderer")
            .expect("the window has a preview");
        let from = (
            (window.1 + window.3 / 2.0) as f64,
            (window.2 + window.4 / 2.0) as f64,
        );
        let to = (
            (preview.0 + preview.2 / 2.0) as f64,
            (preview.1 + preview.3 / 2.0) as f64,
        );
        // Land inside the window selector before aiming at the preview.
        handle.pointer_move(5.0, from.1);
        handle.settle(10);
        handle.pointer_move(from.0, from.1);
        handle.settle(60);
        handle.pointer_press();
        handle.settle(10);
        for step in 1..=8 {
            let t = step as f64 / 8.0;
            handle.pointer_move(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            handle.settle(20);
        }
        handle.settle(300);
        let during = luminance(&frame(&handle), band);

        assert!(
            during < before * 0.7,
            "the drop-target preview did not darken: luminance {before:.0} before the \
             drag, {during:.0} with the window over it"
        );

        handle.pointer_release();
        handle.settle(300);
        handle.stop();
    }
}
