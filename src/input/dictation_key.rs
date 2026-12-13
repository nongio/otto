//! Caps Lock as the dictation key (`input.caps_lock_dictation`).
//!
//! With the option on, a Caps Lock press runs `otto-dictate toggle`, the same
//! command as the Ctrl+Alt+m shortcut, and the key never reaches xkb: the
//! event is dropped before `KeyboardHandle::input`, which updates the xkb
//! state *before* its filter runs, so intercepting in the filter would still
//! lock capitals. The Caps Lock light then shows whether otto-stt is
//! listening rather than whether capitals are locked, and follows otto-stt's
//! own state, so it goes out however the dictation ends.
//!
//! The key is taken only while the layout still makes it Caps Lock: keyboard
//! options that remap it (`caps:escape`, `ctrl:nocaps`, …) win. Nor in a
//! greeter (`--login`), nor while the session is locked: there Caps Lock and
//! its light are ordinary Caps Lock, and the unlock brings dictation back,
//! unlocking any capitals locked meanwhile. See
//! `specs/dictation.md#caps-lock`.

// Rust guideline compliant 2026-02-21

use smithay::backend::input::KeyState;
use smithay::input::keyboard::{FilterResult, Keycode, Keysym, LedState};
use smithay::reexports::calloop::LoopHandle;
use smithay::utils::SERIAL_COUNTER;
use tracing::{debug, info, warn};

use crate::config::Config;
use crate::input::KeyAction;
use crate::state::{Backend, Otto};

/// Caps Lock's key as xkb numbers it: evdev's `KEY_CAPSLOCK` (58) plus the
/// 8 xkb adds to every evdev code.
const CAPS_LOCK_KEY: u32 = 58 + 8;

/// The command a Caps Lock press runs: the same as the shipped Ctrl+Alt+m.
/// otto-dictate decides where the words go (the focused field, or Ask).
const TOGGLE: (&str, &str) = ("otto-dictate", "toggle");

/// The dictation key's state, kept on [`Otto`].
#[derive(Debug, Default)]
pub struct DictationKey {
    /// Whether otto-stt is listening, as it last said.
    listening: bool,
    /// Whether the Caps Lock press now down was taken, so its release is
    /// taken too and xkb never sees half a key.
    held: bool,
}

/// What happens to one Caps Lock event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Not taken: it goes on to xkb and the clients as usual.
    Pass,
    /// Taken, and nothing else happens: the release of a taken press.
    Swallow,
    /// Taken, and dictation starts or stops.
    Toggle,
}

impl DictationKey {
    /// What to do with a Caps Lock event. `takes` is whether the key is the
    /// dictation key now.
    fn step(&mut self, takes: bool, state: KeyState) -> Step {
        match state {
            KeyState::Pressed if takes => {
                self.held = true;
                Step::Toggle
            }
            // A new press starts over: a release lost before (a VT switch, a
            // focus change) must not swallow this press's release.
            KeyState::Pressed => {
                self.held = false;
                Step::Pass
            }
            // A release follows its press, whatever changed in between: a
            // press xkb saw needs its release, and one it didn't must not
            // reach it.
            KeyState::Released if self.held => {
                self.held = false;
                Step::Swallow
            }
            KeyState::Released => Step::Pass,
        }
    }
}

/// Whether Ctrl, Alt, Shift or Logo is held.
fn keyboard_modifiers<B: Backend>(state: &Otto<B>) -> bool {
    state.seat.get_keyboard().is_some_and(|keyboard| {
        let held = keyboard.modifier_state();
        held.ctrl || held.alt || held.shift || held.logo
    })
}

/// The lights to show: `keyboard`'s own, with Caps Lock showing whether
/// dictation is `listening` when the key is the dictation key.
fn leds(keyboard: LedState, dictation_key: bool, listening: bool) -> LedState {
    if dictation_key {
        LedState {
            caps: Some(listening),
            ..keyboard
        }
    } else {
        keyboard
    }
}

impl<B: Backend> Otto<B> {
    /// Whether Caps Lock is the dictation key now: the option is on, this is
    /// not a greeter, the session is not locked, and the layout still makes
    /// the key Caps Lock.
    pub fn caps_lock_is_dictation_key(&mut self) -> bool {
        if !Config::with(|c| c.input.caps_lock_dictation)
            || crate::login::is_login_mode()
            || self.is_session_locked()
        {
            return false;
        }
        let Some(keyboard) = self.seat.get_keyboard() else {
            return false;
        };
        keyboard.with_xkb_state(self, |context| {
            let xkb = context.xkb().lock().unwrap();
            xkb.raw_syms_for_key_in_layout(Keycode::new(CAPS_LOCK_KEY), xkb.active_layout())
                .contains(&Keysym::Caps_Lock)
        })
    }

    /// Take a Caps Lock event when Caps Lock is the dictation key. `None`
    /// leaves the event to the usual path; `Some` is what Otto does instead,
    /// and the event must go no further.
    pub(crate) fn dictation_key_event(
        &mut self,
        keycode: Keycode,
        state: KeyState,
    ) -> Option<KeyAction> {
        if keycode.raw() != CAPS_LOCK_KEY {
            return None;
        }
        // Caps Lock with a modifier held is a combination an option such as
        // `grp:alt_caps_toggle` gives its own job; it goes on to xkb.
        let modifiers = keyboard_modifiers(self);
        let takes =
            matches!(state, KeyState::Pressed) && !modifiers && self.caps_lock_is_dictation_key();
        if takes {
            self.unlock_capitals();
        }
        match self.dictation_key.step(takes, state) {
            Step::Pass => None,
            Step::Swallow => Some(KeyAction::None),
            Step::Toggle => {
                debug!("Caps Lock: dictation toggle");
                Some(KeyAction::Run((
                    TOGGLE.0.to_owned(),
                    vec![TOGGLE.1.to_owned()],
                )))
            }
        }
    }

    /// Release Caps Lock's lock on capitals, left on from before the option
    /// was turned on, by putting one Caps Lock press and release through
    /// xkb. No client is sent the key; the focused one is sent the new
    /// modifiers.
    fn unlock_capitals(&mut self) {
        let Some(keyboard) = self.seat.get_keyboard() else {
            return;
        };
        if !keyboard.modifier_state().caps_lock {
            return;
        }
        // A Caps Lock press xkb already holds (pressed on the lock screen,
        // released after the unlock) would be pressed twice; the next taken
        // press unlocks the capitals instead.
        if keyboard
            .pressed_keys()
            .contains(&Keycode::new(CAPS_LOCK_KEY))
        {
            return;
        }
        let time = smithay::backend::input::InputTime::now();
        for state in [KeyState::Pressed, KeyState::Released] {
            keyboard.input::<(), _>(
                self,
                Keycode::new(CAPS_LOCK_KEY),
                state,
                SERIAL_COUNTER.next_serial(),
                time,
                |_, _, _| FilterResult::Intercept(()),
            );
        }
        keyboard.advertise_modifier_state(self);
        self.current_modifiers = keyboard.modifier_state();
    }

    /// The lights for every keyboard: the seat's, with Caps Lock showing
    /// dictation when it is the dictation key.
    pub fn keyboard_leds(&mut self, keyboard: LedState) -> LedState {
        let dictation_key = self.caps_lock_is_dictation_key();
        leds(keyboard, dictation_key, self.dictation_key.listening)
    }

    /// Push the lights to every keyboard again, after something they depend
    /// on changed: the option, the keymap, or whether dictation listens.
    pub fn refresh_keyboard_leds(&mut self) {
        let Some(keyboard) = self.seat.get_keyboard() else {
            return;
        };
        let leds = self.keyboard_leds(keyboard.led_state());
        self.backend_data.update_keyboard_leds(leds);
    }

    /// `input.caps_lock_dictation` changed: unlock capitals when Caps Lock
    /// just became the dictation key, and relight the keyboards.
    pub fn caps_lock_dictation_changed(&mut self) {
        if self.caps_lock_is_dictation_key() {
            self.unlock_capitals();
        }
        self.refresh_keyboard_leds();
    }

    /// The session locked or unlocked. While locked Caps Lock is ordinary
    /// Caps Lock with its own light; on the unlock it is the dictation key
    /// again, with capitals locked on the lock screen unlocked.
    pub fn dictation_key_lock_changed(&mut self) {
        self.caps_lock_dictation_changed();
    }

    fn set_dictation_listening(&mut self, listening: bool) {
        if self.dictation_key.listening == listening {
            return;
        }
        debug!(listening, "dictation state");
        self.dictation_key.listening = listening;
        self.refresh_keyboard_leds();
    }

    /// Follow whether otto-stt is listening, for the Caps Lock light, for
    /// the rest of the session. The bus is watched on a thread of its own
    /// and the event loop only hears about changes.
    pub fn watch_dictation(handle: &LoopHandle<'static, Self>) {
        use smithay::reexports::calloop::channel::{channel, Event};

        let (tx, rx) = channel::<bool>();
        if handle
            .insert_source(rx, |event, _, state| {
                if let Event::Msg(listening) = event {
                    state.set_dictation_listening(listening);
                }
            })
            .is_err()
        {
            warn!("could not follow dictation; the Caps Lock light won't show it");
            return;
        }
        let spawned = std::thread::Builder::new()
            .name("dictation-watch".into())
            .spawn(move || {
                if let Err(err) = follow_dictation(&tx) {
                    info!(%err, "not following dictation");
                }
                // Whatever ended the watch, nothing listens any more that
                // Otto knows of.
                let _ = tx.send(false);
            });
        if let Err(err) = spawned {
            warn!(%err, "could not start the dictation watcher");
        }
    }
}

/// Send whether otto-stt listens, now and on every change, until the session
/// bus goes away. otto-stt leaving the bus reads as not listening.
fn follow_dictation(
    tx: &smithay::reexports::calloop::channel::Sender<bool>,
) -> Result<(), Box<dyn std::error::Error>> {
    use otto_kit::dictation_status::{watch, Phase};

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let bus = zbus::Connection::session().await?;
        let mut last = None;
        watch(&bus, |status| {
            let listening = status.phase == Phase::Listening;
            if last != Some(listening) {
                last = Some(listening);
                let _ = tx.send(listening);
            }
        })
        .await
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_press_toggles_and_its_release_is_taken_too() {
        let mut key = DictationKey::default();
        assert_eq!(key.step(true, KeyState::Pressed), Step::Toggle);
        assert_eq!(key.step(true, KeyState::Released), Step::Swallow);
    }

    #[test]
    fn a_lost_release_does_not_swallow_the_next_presses_release() {
        let mut key = DictationKey::default();
        assert_eq!(key.step(true, KeyState::Pressed), Step::Toggle);
        // The release never arrives; the next press goes to xkb.
        assert_eq!(key.step(false, KeyState::Pressed), Step::Pass);
        assert_eq!(key.step(false, KeyState::Released), Step::Pass);
    }

    #[test]
    fn caps_lock_passes_through_when_it_is_not_the_dictation_key() {
        let mut key = DictationKey::default();
        assert_eq!(key.step(false, KeyState::Pressed), Step::Pass);
        assert_eq!(key.step(false, KeyState::Released), Step::Pass);
    }

    #[test]
    fn a_press_taken_before_the_lock_has_its_release_taken_after() {
        // Pressed unlocked (taken); the session locks; released while locked,
        // when the key is no longer the dictation key.
        let mut key = DictationKey::default();
        assert_eq!(key.step(true, KeyState::Pressed), Step::Toggle);
        assert_eq!(key.step(false, KeyState::Released), Step::Swallow);
    }

    #[test]
    fn a_release_whose_press_went_to_xkb_goes_to_xkb() {
        // Pressed on the lock screen (passed); released after the unlock.
        let mut key = DictationKey::default();
        assert_eq!(key.step(false, KeyState::Pressed), Step::Pass);
        assert_eq!(key.step(true, KeyState::Released), Step::Pass);
    }

    #[test]
    fn the_caps_light_shows_dictation_only_when_caps_lock_is_the_key() {
        let keyboard = LedState {
            num: Some(true),
            caps: Some(true),
            scroll: None,
        };
        let shown = leds(keyboard, true, false);
        assert_eq!(shown.caps, Some(false), "capitals don't light it");
        assert_eq!(shown.num, Some(true), "the other lights are the keyboard's");
        assert_eq!(leds(keyboard, true, true).caps, Some(true));
        assert_eq!(
            leds(keyboard, false, false),
            keyboard,
            "off or locked: as before"
        );
    }
}
