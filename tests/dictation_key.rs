//! End-to-end tests for Caps Lock as the dictation key.
//!
//! Keys go through the same path a physical keyboard's take. The action a
//! taken press resolves to (running `otto-dictate toggle`) is not carried
//! out by the harness, so nothing is spawned; what is checked is that the
//! key never locks capitals while it is the dictation key, that the lock
//! screen keeps an ordinary Caps Lock, and that it locks capitals again once
//! the option is off.

#[cfg(feature = "headless")]
mod dictation_key_tests {
    use otto::headless::{HeadlessConfig, HeadlessHandle};
    use otto::settings::value::SettingValue;
    use serial_test::serial;

    /// evdev's `KEY_CAPSLOCK`.
    const CAPS_LOCK: u32 = 58;

    fn tap(handle: &HeadlessHandle, code: u32) {
        handle.key(code, true);
        handle.key(code, false);
        handle.settle(5);
    }

    fn lock(handle: &HeadlessHandle) {
        handle.query(|state| state.lock_session());
        assert!(handle.query(|state| state.is_session_locked()));
    }

    fn unlock(handle: &HeadlessHandle) {
        handle.query(|state| state.finish_unlock());
        handle.settle(5);
        assert!(!handle.query(|state| state.is_session_locked()));
    }

    fn capitals_locked(handle: &HeadlessHandle) -> bool {
        handle.query(|state| {
            state
                .seat
                .get_keyboard()
                .expect("the seat has a keyboard")
                .modifier_state()
                .caps_lock
        })
    }

    #[test]
    #[serial]
    fn caps_lock_locks_capitals_only_where_it_is_not_the_dictation_key() {
        // A lock the compositor starts runs `lock.locker_command`; pointing
        // it nowhere keeps a real otto-lock from being launched by a test.
        std::env::set_var("OTTO_LOCKER_COMMAND", "/nonexistent/otto-lock-under-test");
        let handle = HeadlessHandle::start(HeadlessConfig::default());

        // Off by default: Caps Lock as before.
        tap(&handle, CAPS_LOCK);
        assert!(capitals_locked(&handle), "the option is off by default");

        // Turning it on unlocks the capitals left locked.
        handle
            .set_setting("input.caps_lock_dictation", SettingValue::Bool(true))
            .expect("the switch applies live");
        handle.settle(5);
        assert!(!capitals_locked(&handle), "turning it on unlocks capitals");

        tap(&handle, CAPS_LOCK);
        assert!(!capitals_locked(&handle), "the dictation key locks nothing");
        tap(&handle, CAPS_LOCK);
        assert!(!capitals_locked(&handle));

        // A keyboard option that remaps the key wins.
        handle
            .set_setting(
                "input.xkb_options",
                SettingValue::StrList(vec!["ctrl:swapcaps".into()]),
            )
            .expect("the keymap accepts ctrl:swapcaps");
        handle.settle(5);
        // With ctrl:swapcaps, Left Ctrl (29) is Caps Lock, and is left
        // alone: only the key the layout still makes Caps Lock is taken.
        tap(&handle, 29);
        assert!(
            capitals_locked(&handle),
            "a remapped Caps Lock is untouched"
        );
        tap(&handle, 29);
        handle
            .set_setting("input.xkb_options", SettingValue::StrList(Vec::new()))
            .expect("the keymap accepts no options");

        // The lock screen has an ordinary Caps Lock; the unlock brings the
        // dictation key back and unlocks what was locked meanwhile.
        lock(&handle);
        tap(&handle, CAPS_LOCK);
        assert!(
            capitals_locked(&handle),
            "Caps Lock works on the lock screen"
        );
        unlock(&handle);
        assert!(!capitals_locked(&handle), "the unlock unlocks capitals");
        tap(&handle, CAPS_LOCK);
        assert!(!capitals_locked(&handle), "the dictation key again");

        // A press taken before the lock has its release taken on the lock
        // screen: xkb never sees half a key, and the next tap there works.
        handle.key(CAPS_LOCK, true);
        lock(&handle);
        handle.key(CAPS_LOCK, false);
        assert!(!capitals_locked(&handle));
        tap(&handle, CAPS_LOCK);
        assert!(
            capitals_locked(&handle),
            "Caps Lock still pairs on the lock screen"
        );
        tap(&handle, CAPS_LOCK);
        assert!(!capitals_locked(&handle));

        // A press on the lock screen goes to xkb, and so does its release
        // after the unlock; the next press is the dictation key's again.
        handle.key(CAPS_LOCK, true);
        assert!(capitals_locked(&handle));
        unlock(&handle);
        handle.key(CAPS_LOCK, false);
        handle.settle(5);
        assert!(
            capitals_locked(&handle),
            "held through the unlock: left to xkb"
        );
        tap(&handle, CAPS_LOCK);
        assert!(!capitals_locked(&handle), "the next press unlocks capitals");

        // Off again: Caps Lock locks capitals.
        handle
            .set_setting("input.caps_lock_dictation", SettingValue::Bool(false))
            .expect("the switch applies live");
        handle.settle(5);
        tap(&handle, CAPS_LOCK);
        assert!(capitals_locked(&handle), "off again: as before");
    }
}
