//! The exposé backdrop must show the wallpaper that is actually set.

#[cfg(feature = "headless")]
mod expose_wallpaper_tests {
    use otto::headless::{HeadlessConfig, HeadlessHandle};
    use serial_test::serial;

    /// Paint the plane subtrees in scanout order, the way the udev backend
    /// composites them. `draw_scene` from the scene root alone misses them:
    /// each plane root is parentless.
    fn paint_planes(
        engine: &std::sync::Arc<layers::prelude::Engine>,
        state: &otto::state::Otto<otto::headless::HeadlessData>,
        canvas: &layers::skia::Canvas,
    ) {
        for ows in state.workspaces.output_workspaces.values() {
            for root in [
                &ows.background_plane,
                &ows.windows_plane,
                &ows.expose_layer,
                &ows.overlay_plane,
            ] {
                layers::drawing::draw_scene(canvas, engine.scene(), root.id);
            }
        }
    }

    /// A point on the exposé backdrop, below the selector strip, and a point
    /// inside the first workspace preview in the strip.
    const BACKDROP: (i32, i32) = (100, 600);
    const PREVIEW: (i32, i32) = (746, 115);

    /// Write a solid-colour PNG and return its path.
    fn wallpaper(name: &str, colour: layers::skia::Color) -> String {
        use layers::skia;
        let mut surface = skia::surfaces::raster_n32_premul((64, 64)).unwrap();
        surface.canvas().clear(colour);
        let image = surface.image_snapshot();
        let data = image
            .encode(None, skia::EncodedImageFormat::PNG, 100)
            .unwrap();
        let path = std::env::temp_dir().join(format!("otto-test-{name}.png"));
        std::fs::write(&path, data.as_bytes()).unwrap();
        path.to_string_lossy().into_owned()
    }

    fn pixel(handle: &HeadlessHandle, at: (i32, i32)) -> (u8, u8, u8) {
        use layers::skia;
        handle.query(move |state| {
            let engine = state.layers_engine.clone();
            let mut surface = skia::surfaces::raster_n32_premul((1920, 1080)).unwrap();
            let canvas = surface.canvas();
            canvas.clear(skia::Color::from_argb(255, 0, 0, 0));
            paint_planes(&engine, state, canvas);
            let image = surface.image_snapshot();
            let info = skia::ImageInfo::new(
                (1, 1),
                skia::ColorType::RGBA8888,
                skia::AlphaType::Unpremul,
                None,
            );
            let mut px = [0u8; 4];
            assert!(image.read_pixels(&info, &mut px, 4, at, skia::image::CachingHint::Disallow));
            (px[0], px[1], px[2])
        })
    }

    fn set_wallpaper(handle: &HeadlessHandle, path: &str) {
        handle.set_background(path);
        handle.settle(200);
    }

    /// Whether exposé claims to fill the output, and whether what it paints is
    /// the same on a white canvas as on a magenta one.
    fn hides_what_is_below(handle: &HeadlessHandle) -> (bool, bool) {
        use layers::skia;
        use smithay::{backend::renderer::element::Element, utils::Rectangle};
        handle.query(|state| {
            let ows = state.workspaces.output_workspaces.values().next().unwrap();
            let output = Rectangle::from_size((1920, 1080).into());
            let stack = otto::render::expose_scene_stack(&state.scene_element, ows, false);
            let Some(expose) = stack
                .iter()
                .find(|element| element.opaque_regions(1.0.into()).contains(&output))
            else {
                return (false, false);
            };
            let paint = |below: skia::Color| {
                let mut surface = skia::surfaces::raster_n32_premul((1920, 1080)).unwrap();
                surface.canvas().clear(below);
                expose.draw_scene(surface.canvas(), output, &[output]);
                let image = surface.image_snapshot();
                let pixels = image.peek_pixels().unwrap();
                pixels.bytes().unwrap().to_vec()
            };
            let same = paint(skia::Color::WHITE) == paint(skia::Color::MAGENTA);
            (true, same)
        })
    }

    /// The background under exposé is not drawn, so it must never be seen,
    /// at rest or on the way there.
    #[test]
    #[serial]
    fn nothing_below_expose_shows_through() {
        let handle = HeadlessHandle::start(HeadlessConfig::default());
        handle.settle(200);
        let mut client = otto_kit::testing::TestClient::connect(&handle.socket_name).unwrap();
        for title in ["one", "two"] {
            client.create_toplevel_with_app_id(title, "otto-test", 700, 500);
        }
        handle.wait(std::time::Duration::from_millis(200));
        client.roundtrip().unwrap();
        handle.settle(200);
        handle.decorate_window("two");
        assert_eq!(hides_what_is_below(&handle), (false, false), "closed");

        handle.swipe_begin();
        for step in 0..8 {
            handle.swipe_update(0.0, -20.0);
            handle.tick(0.008);
            if step > 0 {
                assert_eq!(hides_what_is_below(&handle), (true, true), "step {step}");
            }
        }
        handle.swipe_end();
        handle.settle(400);
        assert_eq!(hides_what_is_below(&handle), (true, true), "open");
        handle.toggle_expose();
        handle.settle(600);
        assert_eq!(hides_what_is_below(&handle), (false, false), "closed again");
        handle.stop();
    }

    #[test]
    #[serial]
    fn the_expose_backdrop_shows_a_wallpaper_set_while_it_was_closed() {
        let red = wallpaper("red", layers::skia::Color::from_argb(255, 255, 0, 0));
        let blue = wallpaper("blue", layers::skia::Color::from_argb(255, 0, 0, 255));

        let handle = HeadlessHandle::start(HeadlessConfig::default());
        handle.settle(200);

        set_wallpaper(&handle, &red);
        handle.toggle_expose();
        handle.settle(400);
        assert_eq!(pixel(&handle, BACKDROP), (255, 0, 0), "first exposé, red");
        handle.toggle_expose();
        handle.settle(400);

        set_wallpaper(&handle, &blue);
        handle.toggle_expose();
        handle.settle(400);
        assert_eq!(
            pixel(&handle, BACKDROP),
            (0, 0, 255),
            "the exposé backdrop is still showing the old wallpaper"
        );
        assert_eq!(
            pixel(&handle, PREVIEW),
            (0, 0, 255),
            "the workspace preview is still showing the old wallpaper"
        );

        handle.stop();
    }
}
