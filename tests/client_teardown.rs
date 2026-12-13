//! A client that disconnects without cleaning up does not take the
//! compositor down (headless).
//!
//! libwayland destroys a disconnecting client's objects one at a time, in id
//! order, and the destroy handlers run in between. The objects not destroyed
//! yet are still alive but no longer resolve to a client, so an event sent to
//! one of them that carries another of them as an argument aborts in
//! wayland-backend. Closing a popup restores the pointer focus: when the
//! surface under the cursor and a `wl_pointer` of the same client are both
//! newer than the popup, that sends `wl_pointer.enter` to the dying client.
//!
//! The compositor runs in this process, so the abort fails the test.

// Rust guideline compliant 2026-02-21

#[cfg(feature = "headless")]
mod client_teardown_tests {
    use otto::headless::{HeadlessConfig, HeadlessHandle};
    use otto_kit::testing::TestClient;
    use serial_test::serial;
    use std::{net::Shutdown, os::unix::net::UnixStream, time::Duration};

    const OLDER: &str = "teardown-older";
    const NEWER: &str = "teardown-newer";

    fn connect_raw(handle: &HeadlessHandle) -> (TestClient, UnixStream) {
        let path = otto_kit::xdg::runtime_dir()
            .expect("no runtime directory")
            .join(&handle.socket_name);
        let stream = UnixStream::connect(path).expect("connect to the compositor");
        let hangup = stream.try_clone().expect("clone the client socket");
        let client = TestClient::from_stream(stream).expect("bind globals");
        (client, hangup)
    }

    #[test]
    #[serial]
    fn disconnect_with_popup_under_pointer_survives() {
        let handle = HeadlessHandle::start(HeadlessConfig::default());
        let (mut client, hangup) = connect_raw(&handle);

        // The older window and its popup get the lowest ids, so they are
        // destroyed first.
        let older = client.create_toplevel(OLDER, 400, 300);
        handle.wait(Duration::from_millis(100));
        client.roundtrip().unwrap();
        let _popup = client.create_popup(&older, 20, 20, 150, 100);
        handle.wait(Duration::from_millis(100));
        client.roundtrip().unwrap();

        // Freed ids (the popup's positioner, sync callbacks) are reused
        // first: take them, so the objects below are all newer than the popup.
        let _soak: Vec<_> = (0..8).map(|_| client.create_surface()).collect();
        let seat = client.state.wl_seat.clone().expect("wl_seat not bound");
        let _late_pointer = seat.get_pointer(&client.qh, ());
        let _newer = client.create_toplevel(NEWER, 400, 300);
        handle.wait(Duration::from_millis(100));
        client.roundtrip().unwrap();

        // The newer window lies right under the older one, and the pointer
        // rests on both, outside the popup.
        handle.move_window(NEWER, 100, 100);
        handle.move_window(OLDER, 100, 100);
        handle.focus_window(OLDER);
        handle.wait(Duration::from_millis(100));
        assert_eq!(handle.top_window_title().as_deref(), Some(OLDER));
        handle.pointer_move(400.0, 350.0);
        handle.wait(Duration::from_millis(100));
        client.roundtrip().unwrap();

        // Hang up without destroying anything.
        hangup.shutdown(Shutdown::Both).unwrap();
        drop(client);
        handle.wait(Duration::from_millis(500));

        assert_eq!(handle.window_count(), 0, "the client's windows are gone");
        let mut next = TestClient::connect(&handle.socket_name).expect("compositor still accepts");
        next.roundtrip().expect("compositor still answers");
        drop(next);
        drop(_popup);
        drop(older);
        drop(_newer);

        handle.stop();
    }
}
