# Dictation

**Status:** draft
**Related specs:** [launcher.md](./launcher.md), [preview-app.md](./preview-app.md#chat), [localisation.md](./localisation.md), [settings-app.md](./settings-app.md#dictation)

## Summary

Speech typed into a text field. While the user speaks, the words heard so far
appear at the caret and settle into the field as the model commits to them.
Recognition runs in otto-stt, Otto's speech service on the session bus, so
audio never leaves the machine. An otto-kit app opts in for its own fields; a standalone input method
offers the same in any field that supports input methods.

## Goals

- Words appear at the caret within about a second of being said, and settled
  words never change once typed.
- The field shows plainly that it is listening, and that it hears the user.
- Stopping loses nothing: the last words said before the stop are typed in.
- Cancelling leaves the field as it was before dictation started.
- Names the field expects, such as the launcher's apps, come out spelled as
  those names.
- Recognition is local, and the model can be swapped without touching the
  apps.

## Non-Goals

- Speech output (reading answers aloud).
- Cloud recognition services.
- Settings for dictation in the compositor's `config.toml` or on
  `org.otto.Settings`. Dictation has a file of its own (see
  [Settings](#settings)). The one exception is the Caps Lock key, which the
  compositor takes (see [Caps Lock](#caps-lock)).
- Voice commands. What is said is text, never an instruction to the app.
- Shipping speech models in the packages. They are downloaded on request
  from the Settings app (see [Models](#models)).

## Behavior

### Dictating into a text field

Dictation is a feature of otto-kit's text field that an app switches on. The
app decides which keys start, stop and cancel it; the field handles the rest.

**Starting.** When dictation starts, any selection in the field is removed, as
typing would, and the text is inserted at the caret from then on. The
microphone is the system's default source.

**Listening.** While listening:

- The caret is replaced by an equaliser: a row of five bars in the caret's
  colour, as tall as the line, one per band of the speech range from voice
  pitch up to sibilants. Each bar rises quickly with sound in its band and
  falls back more slowly.
- Words heard but not yet settled are drawn dimmed, in the placeholder's
  colour, at the caret and before the equaliser. They are not part of the
  field's value.
- Text after the caret is pushed along to make room, and the field scrolls so
  the equaliser stays in view.
- The placeholder and any completion hint are hidden, even while the field is
  still empty.

**Settling.** otto-stt opens the microphone, not the app, and sends back the
band levels for the equaliser and the words its model commits as you speak.
Only streaming models commit words while you speak; with any other model the
words all come when the dictation stops.
Committed words are settled: they are typed into the field at the caret,
exactly as if typed on the keyboard, as they arrive. The words after them are
drawn dimmed. Settled text only grows; a space is put in front of it when the
character before the caret is not a space, unless it starts with punctuation.

**The noise floor.** Each bar measures its band against the room's background
level, not against silence. The background level drops at once to anything
quieter and creeps up towards a steady sound at about 10 dB a second, so within
a few seconds a humming fan or a noisy room rests the bars at their minimum
height, while speech, which comes and goes, stays above it and moves them. A
sound starts to show 6 dB above the background and fills a bar at about 46 dB
above it. Digital silence at the start of a capture does not pull the floor
down so far that the bars jump to full height when the room's sound arrives.

**Stopping.** When dictation stops, the microphone closes and otto-stt works
out the last words. The equaliser rests at its minimum height meanwhile. Its
final text, cleaned of filler words and stutters, then replaces what was typed
while listening if the two differ; the dimmed words and the equaliser
disappear, and the ordinary caret comes back.

**Stopping after a pause.** Once something was said, two seconds without
speech stop the dictation as the stop key would: otto-stt's voice detector
decides what is speech, so room noise doesn't keep it going. Nothing stops a
dictation in which nothing was said yet. A client can pass
`stop_after_silence` (milliseconds, `u`) to `Start`; 0 turns it off.

**Cancelling.** When dictation is cancelled, the microphone closes and every
character the dictation typed is removed. The rest of the field is left as it
was, with the caret where dictation started. The selection removed at the start
is not restored.

**Long dictation.** A dictation listens for at most five minutes; then it
stops as the stop key would, and the text so far is kept. This also closes a
microphone left on with nothing said, or with `stop_after_silence` off. With
a streaming model words do not come slower as it goes on; any other model
decodes the whole recording when it stops, which takes longer the longer it
ran.

### Dictation in the launcher

The launcher is the first app with dictation.

| Key | While not dictating | While dictating |
|---|---|---|
| Ctrl+D | Starts dictating into the query field | Stops |
| Escape, Backspace | As usual | Cancels, removing what was dictated |
| Return, keypad Enter | As usual | Stops, then acts once the last words are in |
| Ctrl, Alt, Super, Meta, Caps Lock alone | As usual | Ignored |
| Any other key | As usual | Stops; the key does nothing else |

- While dictating, keys are taken by dictation and are not also typed or
  acted on.
- After Return, the launcher does what Return does with the field as it then
  reads (launch the selected item, or send the request in ask mode), once the
  final text is in. Cancelling before then also cancels
  the send.
- The list refilters whenever dictation types into the field, just as it does
  for typing.
- When the launcher loses the keyboard, dictation stops as if a key had been
  pressed. The launcher normally closes on losing the keyboard as well.

### Dictation in an agent chat

Every app that hosts the Ask chat from otto-agents-kit dictates into its
field with the same keys as the launcher, from the same code: the launcher's
ask mode and Preview's chat panel (Studio). Return sends the request once
the last words are in. A request to an agent is free speech, so no
vocabulary is given. When the field loses the keyboard, dictation stops as
if a key had been pressed, and nothing is sent.

### Vocabulary

When the launcher is picking from a list, the titles of the items listed when
dictation starts are its vocabulary. In ask mode the request is free speech and
there is no vocabulary.

- The vocabulary goes to otto-stt once, when the dictation starts: at most 100
  names. otto-stt gives them to a model that takes custom words, and otherwise
  corrects the final text to them the way Handy does: a heard word close to a
  name, by spelling or by sound, is written as that name.
- Names shorter than four letters and digits, or longer than four words, are
  not in the vocabulary, since short names match too much ordinary speech.
- The words shown while listening are the model's own; the correction applies
  to the final text.

### Language

- The language is `language` in `dictation.toml`: an ISO 639-1 code, or
  `auto` to let the model detect it.
- Without one, it is taken from the system locale, the first of `LC_ALL`,
  `LC_MESSAGES`, `LANG` and `LANGUAGE` that names a language:
  `it_IT.UTF-8` means Italian. When none does (unset, or `C`), the model
  detects the language.
- `OTTO_DICTATE_LANGUAGE` overrides both with an ISO 639-1 code, or `auto`.
- The language goes to otto-stt when the dictation starts. A model that knows
  one language, or detects it itself, ignores it.

### Models

Recognition runs in otto-stt (`org.otto.Dictation1` on the session bus),
started by D-Bus activation on the first dictation. Its models are Handy's
curated catalogue, each at the quantisation the catalogue declares. They are downloaded from the Settings
app's Dictation pane into `$XDG_DATA_HOME/otto/speech/`, with the Silero voice
activity detector they all need, and checked against the catalogue's size and
SHA-256 before use.

- `model` in `dictation.toml` names the catalogue id to use. otto-stt reads it
  at each `Start`, so a change applies to the next dictation.
- Without `model`, the recommended model is the first in Handy's order that
  hears the language (`language` in the file, else the locale's
  `LC_ALL`/`LC_MESSAGES`/`LANG`) and is at most 1 GB to download: Parakeet
  Unified English 0.6B (Handy's default) for English or an unknown language,
  Nemotron Streaming 3.5 for the European and Asian languages Otto has a
  catalogue for. otto-stt uses it when it is downloaded, else the first
  downloaded model in Handy's order, so the first download works without
  being picked too. The `Model` property says which, and changes when a
  download finishes or a model is removed.
- A dictation whose model isn't downloaded fails at once, with the reason in
  otto-stt's `Error` ("X isn't downloaded"), and otto-stt emits
  `ModelMissing(id)` with the model it would have run on. Downloading that id
  also fetches the voice activity detector when it is missing. The island
  shows a card for it (see below).
- Cancelling drops the text and closes the microphone. If the app leaves the
  bus, otto-stt cancels its dictation.
- While otto-stt listens, whichever app asked, the top bar's sound indicator
  is a red microphone, as for any app recording, and its menu has Stop
  Dictation and Dictation Settings…. An app with nowhere to show
  the words passes `island` to `Start`, and the island then shows the app's
  icon, the words and the bars; clicking it stops the dictation too (see the
  top bar and dynamic island specs).

**When otto-stt fails.** When otto-stt can't be reached, has no model, or the
dictation fails, dictation ends and the field keeps whatever had already been
typed. Without a model, the island shows "Dictation needs a model" for eight
seconds, and a click on it opens Settings ▸ Dictation (`otto-settings --pane
microphone`), where the Model row downloads it in one press. Otherwise
nothing else is shown; otto-stt's `Error` says why.

### Settings

Dictation's settings are a file of its own,
`$XDG_CONFIG_HOME/otto/dictation.toml`:

```toml
model = "parakeet-unified-en-0.6b"   # a catalogue id
language = "auto"                    # auto, or an ISO 639-1 code
sounds = true                        # a sound as the microphone opens and closes
```

- Every key is optional. `OTTO_DICTATE_LANGUAGE` overrides `language`; without
  either, the language comes from the system locale. Without `model`, otto-stt
  uses the recommended model, or a downloaded one (see [Models](#models)). `sounds` is off unless set: then otto-stt plays Handy's
  marimba sounds (bundled) as the microphone opens, and as it closes on a stop
  or a pause. A cancel closes it silently.
- The file is read as each dictation starts, by otto-stt and the apps alike,
  so a change applies to the next dictation without restarting anything.
- A file that does not parse, or a key of the wrong type, sets nothing.
- Keys from earlier versions (`engine`, `url`, `hotwords_boost`) are ignored.

The Settings app's Dictation pane writes the file and downloads and removes
models (see [settings-app.md](./settings-app.md#dictation)).

### The otto-dictate input method

otto-dictate brings dictation to any field whose app supports input methods.
It runs for the whole session as the seat's input method, started from
`[[exec_once]]` like the top bar; Settings switches that entry from the
Dictation pane or the Start at login list.

- `otto-dictate toggle` starts dictating, and stops it again. The shipped
  configuration binds it to Ctrl+Alt+m. Where the words go is decided when
  it starts:
  - into the focused text field, when otto-dictate holds the seat's input
    method and the field has it active (its app enabled text input on it);
  - otherwise, with no text field focused or another input method holding
    the seat, to Ask, exactly as `otto-dictate ask`.

  otto-dictate decides, not the compositor: it is the one that knows whether
  its input method is active, from the protocol's `activate` and
  `deactivate`.
- The toggle travels over `otto-dictate.sock` in the user's runtime directory
  (`$XDG_RUNTIME_DIR`, else `/run/user/<uid>`). There is no `/tmp` fallback:
  without a runtime directory otto-dictate exits with an error. Each
  connection gets one second to send one line (`toggle`); a client that stays
  silent is dropped instead of blocking the next.
- `otto-dictate ask` dictates a request to Ask, and stops it again, whatever
  is focused. Nothing binds it by default; it stays for people who bound it
  themselves. A request to Ask needs no field and
  needs no keys of its own: the island shows the words, and when the dictation
  stops it shows what was said for two seconds, then starts an Ask session
  with it (`otto-launcher --ask --send`). Meanwhile the island holds the
  keyboard: Escape or its cancel button drops the request, Enter or a click
  sends it at once. The app given to otto-stt is `org.otto.Ask`.
- When the focused field has no caret Otto knows the place of
  (`otto_text_cursor_v1` says `unavailable`, as for most terminals), there is
  no balloon: the island shows the words, and the keys work as below.
- While listening, a balloon under the caret shows an equaliser and the words
  heard so far, settled words bright and the rest dimmed. It grows to three
  lines, then shows the latest. It is the dock label's balloon, arrow up at
  the caret, in the label's material, following the light or dark scheme.
- The field is not touched while listening. When dictation stops, the whole
  text goes into the field at once, with a space in front when the character
  before the caret is not a space.
- While listening, the keyboard belongs to otto-dictate and no key reaches the
  app:
  - Escape discards everything; the field is left untouched.
  - Backspace drops the last settled phrase and what is still pending, and
    keeps listening.
  - Return, keypad Enter or any other key stops, like the toggle. The key is
    not passed on.
  - Modifier and lock keys are ignored, so the shortcut that toggled it does
    not stop it.
- When the field loses focus while listening, the dictation is dropped and
  nothing is typed.
- Caps Lock is ignored while listening, as a lock key; with Caps Lock as the
  dictation key, the compositor takes it first (see below).
- The seat has one input method, and one set up for typing keeps it:
  otto-dictate doesn't take the seat when `GTK_IM_MODULE`, `QT_IM_MODULE`,
  `XMODIFIERS`, `SDL_IM_MODULE` or `INPUT_METHOD` names IBus, fcitx or
  another known input method, and it gives the seat up for good when another
  input method asks for it later. Dictation in apps is then off;
  `otto-dictate ask` still works, as it needs no field.
- It has no vocabulary: no names are sent and nothing is corrected. Language
  and model are chosen as above.
- The balloon shows the words otto-stt's model committed, bright, and the
  rest dimmed, and the equaliser follows otto-stt's levels. The app
  given to otto-stt is the one with the focused window when the dictation
  starts, as the compositor's tree reports it, so `ActiveApp` names the app
  being typed into.
  - On stopping, otto-stt's final text is what goes into the field.
  - Backspace drops what the model last committed. Once it has, the field gets
    what is left in the balloon and whatever the final text adds after the
    committed words, rather than the final text whole.
  - When the dictation fails, the committed words still go into the field.

### Caps Lock

Caps Lock can be the dictation key: `caps_lock_dictation` under `[input]` in
the compositor's configuration (`input.caps_lock_dictation` on
`org.otto.Settings`, the Dictation pane's **Dictate with Caps Lock**). Off by
default.

- A Caps Lock press runs `otto-dictate toggle`, as Ctrl+Alt+m does: the
  first press starts dictating (into the focused field, or to Ask with none),
  the next stops it. The release does nothing.
- The compositor drops the key before xkb sees it, so it never locks
  capitals and no client is sent it. (Smithay updates the xkb state before
  its input filter runs, so the key is matched by its code ahead of
  `KeyboardHandle::input`.) Capitals left locked from before the option was
  turned on are unlocked at the first press, or when it is turned on.
- The Caps Lock light shows dictation: on while otto-stt listens (its
  `State` is `listening`), off otherwise, on every keyboard, including ones
  plugged in later. It follows otto-stt, not the key, so it goes out however
  the dictation ends: a pause, the five-minute limit, the island's cancel,
  the top bar's Stop Dictation, or otto-stt leaving the bus. The Num Lock and
  Scroll Lock lights are left as they are.
- The compositor follows otto-stt's properties on a thread of its own (the
  same watch as the island's) and never blocks its loop on the bus. Only
  the udev backend does: nested in another compositor, the host owns the
  lights.
- Keyboard options win. The key is the dictation key only while the active
  layout still makes it Caps Lock; with `caps:escape`, `ctrl:nocaps`,
  `grp:caps_toggle` and the like it does what the option says and its light
  is the keyboard's own. The Settings switch says so in its detail.
- On the lock screen Caps Lock is ordinary Caps Lock: it locks capitals and
  its light shows them, from the moment the lock starts. The unlock makes it
  the dictation key again: capitals locked on the lock screen are unlocked
  and the light shows dictation. A press and its release are always handled
  the same way: the release of a press taken before the lock is taken on the
  lock screen, and a press made on the lock screen and released after the
  unlock is left to xkb (the next press unlocks capitals). A greeter
  (`--login`) never takes the key.
- With the option off Caps Lock behaves exactly as before, and its light
  shows capitals again at once.
- Only keyboards the compositor reads take part; a virtual keyboard's Caps
  Lock locks capitals as usual.

## Constraints & Edge Cases

- Recognition never blocks the app. A slow or hung otto-stt delays words,
  never typing, drawing or input.
- The dimmed words and the equaliser take room at the caret without becoming
  part of the value: the value, the caret offset and copy and paste see only
  settled text.
- In the launcher, Return with nothing heard acts on the field unchanged, which
  with an empty query means the first listed item.

## Rationale

- **Settle on the model's commit.** A streaming model knows which words it
  won't revise. Typing only those keeps the field free of words that would
  have to be taken back, while the dimmed words show that speech is being
  heard.
- **The equaliser stands in for the caret.** It says where the words will go
  and that the microphone hears the user, without a separate indicator.
- **A noise floor, not a fixed scale.** Against a fixed scale, a noisy room
  keeps the bars up the whole time and they stop saying anything about the
  voice. Measuring against the room's own background means only speech moves
  them.
- **Correcting to the vocabulary in otto-stt.** Handy's custom-word
  correction works with every model, and a model that takes custom words gets
  them instead. One place does it for every app.
- **No vocabulary in ask mode.** A request to an agent is free text; forcing
  it towards app names would corrupt ordinary words.
- **Cancelling removes what was dictated.** Escape and Backspace are the keys
  that already mean "undo that"; the user should not have to delete dictated
  text by hand.
- **Any other key stops.** Starting to type means the user has finished
  speaking. Modifiers are exempt because the start shortcut uses one.
- **One service on the bus.** otto-stt owns the microphone, the model and
  the clean-up, so the launcher, the chat and otto-dictate behave the same,
  and the top bar and the island can show any dictation, whichever app
  started it.
- **A file of its own, not `config.toml`.** Dictation runs inside otto-kit
  clients and otto-dictate, not in the compositor, so nothing in the
  compositor would use its settings, and serving them over `org.otto.Settings`
  would only relay a file the clients can read themselves. It follows
  `agents.toml` and `files.toml`, which belong to their components the same
  way. Reading it at each start replaces a change listener.
- **otto-dictate commits once.** Fields in other apps may not handle text that
  arrives piece by piece and is later corrected, so the text is committed only
  when the user stops.
- **otto-dictate retries.** The seat takes one input method. Retrying lets it
  take over after another one exits, without the user restarting it.

## Open Questions

- Where should a failed dictation be reported: in the field, for example in
  the placeholder, or in the island?
- Without a language in `dictation.toml`, should it follow Otto's own
  `locales` setting rather than the locale variables?
- Should the standalone input method and in-app dictation share one
  shortcut? Ctrl+Alt+m and Caps Lock already cover the launcher, but there
  Ctrl+D dictates through the launcher's own field.
- Should Backspace in the launcher drop the last phrase, as otto-dictate does,
  rather than cancel the whole dictation?
