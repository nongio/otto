//! The idle stages (`specs/lid-power.md#idle`): screen off, waking on input,
//! and a change of power source that keeps the idle count running.

#[cfg(feature = "headless")]
mod idle_stages_tests {
    use std::time::{Duration, Instant};

    use otto::headless::{HeadlessConfig, HeadlessHandle};
    use serial_test::serial;

    fn start() -> HeadlessHandle {
        let handle = HeadlessHandle::start(HeadlessConfig::default());
        handle.settle(20);
        handle
    }

    fn screens_off(handle: &HeadlessHandle) -> bool {
        handle.query(|state| state.idle.screens_off())
    }

    #[test]
    #[serial]
    fn the_input_that_wakes_the_screens_is_the_only_one_consumed() {
        let handle = start();
        handle.query(|state| state.set_screens_powered(false));
        assert!(screens_off(&handle));

        assert!(
            handle.query(|state| state.note_input_activity()),
            "the first input powers the screens back on"
        );
        assert!(!screens_off(&handle));
        assert!(
            !handle.query(|state| state.note_input_activity()),
            "later input is delivered as usual"
        );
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
    }
}
