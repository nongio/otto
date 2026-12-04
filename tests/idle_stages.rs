//! The idle stages (`specs/lid-power.md#idle`): screen off, waking on input,
//! and a change of power source that keeps the idle count running. And the
//! protocols that let other tools take part (`specs/lid-power.md#protocols`):
//! `ext-idle-notify-v1` and `wlr-output-power-management-v1`.

#[cfg(feature = "headless")]
mod idle_stages_tests {
    use std::time::{Duration, Instant};

    use otto::headless::{HeadlessConfig, HeadlessHandle};
    use serial_test::serial;
    use wayland_client::{
        delegate_noop,
        protocol::{wl_output, wl_registry, wl_seat},
        Connection, Dispatch, EventQueue, QueueHandle,
    };
    use wayland_protocols::ext::idle_notify::v1::client::{
        ext_idle_notification_v1::{self, ExtIdleNotificationV1},
        ext_idle_notifier_v1::ExtIdleNotifierV1,
    };
    use wayland_protocols_wlr::output_power_management::v1::client::{
        zwlr_output_power_manager_v1::ZwlrOutputPowerManagerV1,
        zwlr_output_power_v1::{self, ZwlrOutputPowerV1},
    };

    #[derive(Default)]
    struct Client {
        seat: Option<wl_seat::WlSeat>,
        output: Option<wl_output::WlOutput>,
        notifier: Option<ExtIdleNotifierV1>,
        power_manager: Option<ZwlrOutputPowerManagerV1>,
        idled: usize,
        resumed: usize,
        power_failed: bool,
    }

    impl Dispatch<wl_registry::WlRegistry, ()> for Client {
        fn event(
            state: &mut Self,
            registry: &wl_registry::WlRegistry,
            event: wl_registry::Event,
            _: &(),
            _: &Connection,
            qh: &QueueHandle<Self>,
        ) {
            if let wl_registry::Event::Global {
                name, interface, ..
            } = event
            {
                match interface.as_str() {
                    "wl_seat" => state.seat = Some(registry.bind(name, 1, qh, ())),
                    "wl_output" => state.output = Some(registry.bind(name, 1, qh, ())),
                    "ext_idle_notifier_v1" => state.notifier = Some(registry.bind(name, 1, qh, ())),
                    "zwlr_output_power_manager_v1" => {
                        state.power_manager = Some(registry.bind(name, 1, qh, ()))
                    }
                    _ => {}
                }
            }
        }
    }

    impl Dispatch<ExtIdleNotificationV1, ()> for Client {
        fn event(
            state: &mut Self,
            _: &ExtIdleNotificationV1,
            event: ext_idle_notification_v1::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            match event {
                ext_idle_notification_v1::Event::Idled => state.idled += 1,
                ext_idle_notification_v1::Event::Resumed => state.resumed += 1,
                _ => {}
            }
        }
    }

    impl Dispatch<ZwlrOutputPowerV1, ()> for Client {
        fn event(
            state: &mut Self,
            _: &ZwlrOutputPowerV1,
            event: zwlr_output_power_v1::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let zwlr_output_power_v1::Event::Failed = event {
                state.power_failed = true;
            }
        }
    }

    delegate_noop!(Client: ignore wl_seat::WlSeat);
    delegate_noop!(Client: ignore wl_output::WlOutput);
    delegate_noop!(Client: ExtIdleNotifierV1);
    delegate_noop!(Client: ZwlrOutputPowerManagerV1);

    fn connect(handle: &HeadlessHandle) -> (EventQueue<Client>, Client) {
        let path = format!(
            "{}/{}",
            std::env::var("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR"),
            handle.socket_name
        );
        let stream = std::os::unix::net::UnixStream::connect(path).expect("connect");
        let conn = Connection::from_socket(stream).expect("wayland connection");
        let mut queue: EventQueue<Client> = conn.new_event_queue();
        conn.display().get_registry(&queue.handle(), ());
        let mut client = Client::default();
        queue.roundtrip(&mut client).expect("bind globals");
        (queue, client)
    }

    /// Round-trip until `done` holds, or give up after a few seconds.
    fn until(
        handle: &HeadlessHandle,
        queue: &mut EventQueue<Client>,
        client: &mut Client,
        done: impl Fn(&Client) -> bool,
    ) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !done(client) && Instant::now() < deadline {
            handle.settle(1);
            queue.roundtrip(client).expect("roundtrip");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn start() -> HeadlessHandle {
        let handle = HeadlessHandle::start(HeadlessConfig::default());
        handle.settle(20);
        handle
    }

    /// Set the idle lock on AC and on battery, in seconds.
    fn set_lock(handle: &HeadlessHandle, ac: i64, battery: i64) {
        for (id, seconds) in [
            ("power_management.ac.lock", ac),
            ("power_management.battery.lock", battery),
        ] {
            handle
                .set_setting(id, otto::settings::value::SettingValue::Int(seconds))
                .unwrap_or_else(|err| panic!("{id} was refused: {err}"));
        }
        handle.settle(5);
    }

    fn screens_off(handle: &HeadlessHandle) -> bool {
        handle.query(|state| state.idle.screens_off())
    }

    #[test]
    #[serial]
    fn input_ends_screen_off() {
        // The event that does so is delivered like any other: there is
        // nothing for the input path to drop.
        let handle = start();
        handle.query(|state| state.set_screens_powered(false));
        assert!(screens_off(&handle));
        handle.query(|state| state.note_input_activity());
        assert!(!screens_off(&handle), "input ends the stage");
    }

    #[test]
    #[serial]
    fn waking_from_sleep_turns_the_screens_back_on() {
        let handle = start();
        handle.query(|state| state.set_screens_powered(false));
        handle.query(|state| state.idle_resumed());
        assert!(!screens_off(&handle));
    }

    #[test]
    #[serial]
    fn unplugging_fires_a_stage_the_idle_count_has_already_passed() {
        let handle = start();
        // The stage under test is screen-off; with locking off, crossing the
        // battery's lock timeout does not start a real locker.
        set_lock(&handle, 0, 0);
        // Seven minutes idle: past the battery's screen-off (5 min), short of
        // AC's (10 min).
        handle.query(|state| {
            state.idle.last_activity = Instant::now() - Duration::from_secs(420);
            state.arm_idle_timer();
        });
        handle.settle(5);
        assert!(!screens_off(&handle), "still within AC's timeout");

        handle.query(|state| state.set_power_source(otto::idle::PowerSource::Battery));
        let deadline = Instant::now() + Duration::from_secs(5);
        while !screens_off(&handle) && Instant::now() < deadline {
            handle.settle(1);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            screens_off(&handle),
            "the battery table applies at once, counting from the last input"
        );
        set_lock(&handle, 600, 300);
    }

    #[test]
    #[serial]
    fn an_idle_daemon_hears_when_the_user_goes_and_comes_back() {
        let handle = start();
        let (mut queue, mut client) = connect(&handle);
        let qh = queue.handle();
        let _notification = client
            .notifier
            .as_ref()
            .expect("ext_idle_notifier_v1 is offered")
            .get_idle_notification(100, client.seat.as_ref().expect("wl_seat"), &qh, ());
        until(&handle, &mut queue, &mut client, |c| c.idled > 0);
        assert_eq!(client.idled, 1, "idled after 100 ms without input");

        handle.query(|state| {
            state.note_input_activity();
        });
        until(&handle, &mut queue, &mut client, |c| c.resumed > 0);
        assert_eq!(client.resumed, 1, "resumed on input");
    }

    #[test]
    #[serial]
    fn a_display_the_backend_cannot_power_fails_its_control() {
        // The headless backend has no displays of its own, as winit and x11
        // do not: the protocol says so rather than pretending.
        let handle = start();
        let (mut queue, mut client) = connect(&handle);
        let qh = queue.handle();
        let _control = client
            .power_manager
            .as_ref()
            .expect("zwlr_output_power_manager_v1 is offered")
            .get_output_power(client.output.as_ref().expect("wl_output"), &qh, ());
        until(&handle, &mut queue, &mut client, |c| c.power_failed);
        assert!(client.power_failed);
    }

    #[test]
    #[serial]
    fn output_power_says_so_where_no_display_can_be_powered() {
        let handle = start();
        let results = handle.query(|state| state.run_command("output * power off"));
        assert_eq!(results.len(), 1);
        let error = results[0]
            .clone()
            .expect_err("headless has no displays to power");
        assert!(error.contains("no display"), "{error}");
    }
}
