//! End-to-end tests for Caps Lock as the dictation key.
//!
//! Keys go through the same path a physical keyboard's take. The action a
//! taken press resolves to (running `otto-dictate toggle`) is not carried
//! out by the harness, so nothing is spawned; what is checked is that the
//! key never locks capitals while it is the dictation key, and does again
//! once the option is off.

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
    fn caps_lock_locks_capitals_only_while_it_is_not_the_dictation_key() {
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

        // Off again: Caps Lock locks capitals.
        handle
            .set_setting("input.caps_lock_dictation", SettingValue::Bool(false))
            .expect("the switch applies live");
        handle.settle(5);
        tap(&handle, CAPS_LOCK);
        assert!(capitals_locked(&handle), "off again: as before");
    }
}
