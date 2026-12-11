# otto-dictate

Dictation as a Wayland input method. It runs for the whole session as the seat's input method and waits. `otto-dictate toggle` starts listening in the focused text field, or for a request to Ask when no field takes text; a balloon under the caret shows an equaliser and the words heard so far, and when listening stops otto-stt's final text goes into the field as one commit. otto-stt does the listening and the recognising, over D-Bus.

- **Layer:** app. Used by nothing (an app).

## Dependencies
- **Internal:** `otto-kit` with its `dictation` feature, for otto-stt's client (`dictation::Client`, which also finds the focused app's id), the language (`dictation::language`) and the equaliser bars; also Skia text, the XDG runtime dir and the logging setup. The launcher reaches the same code through `otto-agents-kit`.
- **External:**
  - `zwp_input_method_v2`, with its keyboard grab and input popup surface, from the compositor (through `wayland-protocols-misc`). It works in any app that supports text input.
  - otto-stt (`org.otto.Dictation1`) on the session bus, started by D-Bus activation. It needs a downloaded model: Settings ▸ Dictation.
  - `~/.config/otto/dictation.toml`, written by the Settings app's Dictation pane and read again at each start.

## Develop
- Against a dev compositor: `cargo run -- --winit`, then `WAYLAND_DISPLAY=wayland-1 cargo run -p otto-dictate`, and in another shell `cargo run -p otto-dictate -- toggle`. otto-stt must be reachable on the session bus.
- It is in the packages and starts with the session from `[[exec_once]]`; `Ctrl+Alt+m` runs `otto-dictate toggle` in the shipped config. Restart it by killing it and running `otto-dictate` again.
- `OTTO_DICTATE_LANGUAGE` overrides `language` in `dictation.toml`. `OTTO_STT_WAV`, set for otto-stt, plays a WAV in place of the microphone.
- Logs: `RUST_LOG=otto_dictate=debug` (the default is `otto_dictate=info`). Tests: `cargo test -p otto-dictate`.

## Where things are
- `src/main.rs` is the input method, the toggle socket, the dictation's text (`Text`) and the commit; `src/balloon.rs` draws the balloon under the caret.

## Rules
- The toggle socket is `otto-dictate.sock` in the user's runtime directory, with no `/tmp` fallback: any local user could reach a socket there. Without a runtime directory the program exits with an error.
- Each toggle connection gets one second to send one short line (`toggle`). Keep it that way so a silent client cannot block the next.
- The field is not touched while listening; text is committed once, when listening stops.
- While listening the keyboard is grabbed and no key reaches the app. Escape discards, Backspace drops the last settled phrase, any other key stops.
- `dictation.toml` and its keys are shared with otto-stt, the launcher and the Settings app. Keep them in step with the spec.

## See also
- [Dictation spec](../../specs/dictation.md) and [otto-stt](../otto-stt/AGENTS.md).
- [Settings app spec](../../specs/settings-app.md) for the Dictation pane.
