# otto-dictate

**User guide:** [Settings: Dictation](../user/settings.md#dictation)\
**Specs:** [Dictation](../../specs/dictation.md)

otto-dictate dictates into any text field. It runs for the whole session as
the seat's Wayland input method and waits. `otto-dictate toggle` starts
listening in the focused field (or, with none, for a request to Ask): a balloon under the caret shows an equaliser
and the words heard so far, and when listening stops the whole text goes into
the field as one commit. It lives in `components/otto-dictate/` and sits in
the `app` layer of `architecture.toml`. Speech is recognised by
[otto-stt](../../components/otto-stt/AGENTS.md) over D-Bus, not in this
process. The packages start it with the session from `[[exec_once]]`, and
the shipped config binds `Ctrl+Alt+m` to `otto-dictate toggle`.

![otto-dictate: the toggle socket, the input method and otto-stt's client on one calloop loop, with the balloon](diagrams/otto-dictate.svg)

## Modules

| Path | What it does |
|------|--------------|
| `src/main.rs` | The input method, the toggle socket, the dictation's text and the commit. |
| `src/balloon.rs` | Draws the balloon: the equaliser on the left, settled words bright and the unsettled tail dimmed. |

otto-stt's client, the language and the equaliser bars are otto-kit's
`dictation` module, shared with the launcher's dictation.

## How it runs

**One loop.** A calloop event loop on a plain `wayland-client` connection,
without otto-kit's app runner. It binds `zwp_input_method_manager_v2` for
the seat, `wl_compositor` and `wl_shm`, and draws the balloon in software into
shared-memory buffers at the scale the compositor prefers for the popup
(`wp_fractional_scale_v1`, shown 1:1 through a `wp_viewport`; 2x until it
says), using otto-kit's `surfaces::ScaledSurface`. Three sources feed the
loop: the Wayland queue, a channel from the toggle socket, and a socket otto-stt's
client writes a byte to whenever it has news. A timer, faster while
listening, redraws the balloon.

**The toggle.** `otto-dictate toggle` connects to `otto-dictate.sock` in the
user's runtime directory and writes one line. A thread accepts connections
and gives each a second to send it. There is no fallback outside the runtime
directory.

**Where the words go.** A toggle decides when it starts: with otto-dictate
holding the input method and a text field active (the input method has seen
`activate`), it dictates into the field; otherwise (nothing focused takes
text, or another input method has the seat) it dictates a request to Ask,
as `otto-dictate ask` does. `route` in `src/main.rs` is that decision.

**Listening.** A toggle with a text field active starts a dictation:

1. `dictation::language()` reads `dictation.toml` again, so a change in
   Settings applies to the next dictation.
2. otto-stt is asked to `Start`, for the app with the focused window, which
   the compositor's tree names. otto-stt captures the microphone, picks the
   model `dictation.toml` names, and shows the dictation in the top bar and
   the island.
3. The input method grabs the keyboard and opens an input popup surface,
   which the compositor places at the field's text rectangle.
4. otto-stt's `Words` fill the balloon: the text its model committed bright,
   the rest dimmed. Its `Levels` move the equaliser.
5. Escape discards (the dictation is cancelled), Backspace drops the last
   settled phrase, and any other key or a second toggle stops. otto-stt's
   final text goes to the field in one `commit_string`; after a Backspace,
   what is left in the balloon and what the final text adds after it.

The field is never touched while listening. If it loses focus the dictation
is dropped. If another input method holds the seat, otto-dictate tries to
bind again a little later.

**Settings.** `~/.config/otto/dictation.toml`: `model` for otto-stt and
`language`, written by the Dictation pane of [otto-settings](otto-settings.md).
`OTTO_DICTATE_LANGUAGE` overrides the language.

## Dependencies

`otto-kit` with its `dictation` feature (otto-stt's client, the bars) and
Skia through `otto_kit::skia` for the balloon. `wayland-protocols-misc` for
`zwp_input_method_v2`, and `smithay-client-toolkit` for shared memory and
calloop.

## Going deeper

- Spec: [dictation](../../specs/dictation.md), and the
  [settings app spec](../../specs/settings-app.md) for the Dictation pane.
- [otto-stt](../../components/otto-stt/AGENTS.md), the service that listens.
- Build, run and test notes: [AGENTS.md](../../components/otto-dictate/AGENTS.md).
