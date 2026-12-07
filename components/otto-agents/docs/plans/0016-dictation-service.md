# 0016: Dictation service on transcribe.cpp

**Status:** In progress: milestones 0 to 4 done
**Revises:** 0012 ("Engines are external", "Whisper sync, fed from PipeWire")
**Spec:** `specs/dictation.md`

## Goal

Dictation that is as accurate as a single pass over what you said, still shows
words while you speak, and is one service every surface shares: the launcher,
the agent chat, otto-dictate in any app, and the island.

## Why change

Today each dictating client captures the microphone itself, sends the last few
seconds to an HTTP server on `:8080` twice a second, and settles a word when
two passes agree. This has three problems:

- **Accuracy.** Each pass sees a short window. Once the buffer passes 6 s it is
  cut at the last settled word, so the model loses the start of the sentence.
  The agreement step settles words a fuller pass would have corrected.
- **Silence goes to the model.** There is no VAD on `main`, so pauses and room
  noise reach the recogniser, and that is where invented words come from.
- **The engines live outside the repo.** They are a patched whisper.cpp
  `parakeet-server`, CrispASR and Whisper behind three systemd units, built by
  `engines/install.sh` into `~/.local/share/otto-voice-poc`. They aren't
  packaged, aren't tested, and only otto-dictate's process knows a dictation
  is running.

Handy (github.com/cjpais/Handy) does better with the same Parakeet model.
It uses VAD, decodes once at a pause or at the end, and uses streaming models
where they exist. Its engine is **transcribe.cpp** (`transcribe-cpp` crate,
MIT, handy-computer), which runs 16 model families as GGUF on ggml with
Vulkan, including Parakeet TDT v3, streaming Parakeet and Nemotron, Silero VAD
and language ID. We take the engine and a few MIT-licensed pieces of Handy's
pipeline, not the app.

## Decisions

- **One user daemon, `otto-stt`, owns speech recognition.** It loads the model
  once and keeps it in memory. It owns the microphone while a dictation runs
  and answers on the session bus. It needs no Wayland connection, so D-Bus
  activation works without the session's environment (see the
  NoCompositor trap with bus-activated helpers).
- **The daemon captures, not the clients.** One PipeWire capture stream feeds
  the VAD, the recogniser and the equaliser levels. Clients get levels and
  words as signals. That gives one place that knows the mic is on, which is
  what the island needs, and a client can't keep the mic open after it dies,
  because the daemon cancels on `NameOwnerChanged`.
- **Interface `org.otto.Dictation1`** at `/org/otto/Dictation`, bus name
  `org.otto.Dictation`. The proxy lives in `otto-dbus`, per the
  `dbus-proxies-in-otto-dbus` rule.
  - `Start(a{sv} options) -> o session`. Options are `vocabulary` (`as`, in
    priority order), `language` (`s`, ISO 639-1 or `auto`) and `app` (`s`,
    the caller's desktop id). otto-dictate passes the id of the focused app
    it is typing into, not its own.
  - On the session: `Stop()`, `Cancel()`, and the signals
    `Levels(ad bands)` at about 24 Hz, `Words(s settled, s tentative)` and
    `Finished(s text)`. Settled text only grows; tentative text is replaced on
    each update.
  - On the manager: a `State` property (`idle` | `listening` |
    `finishing`), `Model`, `Error`, `ActiveSession` (`o`) and `ActiveApp`
    (`s`, the desktop id of the app that started it). The island follows
    and ends the current dictation through these, and the top bar stops it.
  - One dictation at a time. A `Start` while one runs ends the old one with
    `Finished` and its text so far.
- **Start from Handy as it is, then add.** The first working version is a
  port of Handy's pipeline with Handy's crate version, model, timings and
  policy, so it should give the same text Handy gives on the same audio.
  Otto's own changes come after that, each on its own.
- **The engine is linked, in its own process.** This reverses 0012's "no models
  linked into Otto". `transcribe-cpp` 0.5.2 (Handy's version) is built with
  `vulkan` and linked only by `otto-stt`; `cargo build` at the root doesn't
  build it. Handy runs the engine in a worker process under a supervisor; here
  `otto-stt` is that process for its clients, and systemd restarts it.
- **The baseline model is the one used in Handy here:** Parakeet Unified
  English 0.6B, Q8_0, from `handy-computer/parakeet-unified-en-0.6b-gguf` at
  the revision in Handy's catalogue. VAD is Silero v6.2 (F32 GGUF). Like Handy,
  the model is unloaded after 5 minutes idle.
- **Decoding is Handy's policy** (`managers/transcription/policy.rs`):
  - A streaming model (the baseline) is fed as audio arrives, with
    `StreamOptions::default()` (`CommitPolicy::Auto`). The stream's committed
    and tentative text are the settled and tentative words. On stop the stream
    is finalized and its full text is the result; if it is empty, the whole
    recording is decoded once instead.
  - A model that doesn't stream and isn't long-form is decoded in chunks cut
    at pauses while recording (`chunked.rs`, `chunking.rs`); otherwise once at
    stop.
- **Only speech reaches the model,** as in Handy's capture sink: Silero at
  threshold 0.3 on 32 ms frames, smoothed with 450 ms of audio kept before
  speech, 60 ms onset, and a hangover of 1650 ms for streaming models (450 ms
  otherwise). Frames judged noise are dropped.
- **Text clean-up is Handy's** (`audio_toolkit/text.rs`): custom words matched
  at threshold 0.18, stutter collapse, and filler removal for the languages it
  knows. Our `vocabulary.rs` matching comes back later as an addition.
- **The daemon's code stays in `otto-stt`.** Once the daemon owns the
  microphone, it is the only user of capture, VAD and clean-up, so there is no
  shared `otto-voice` crate. Ported from Handy (MIT, credited in each file
  header): the smoothed VAD and capture sink, the decode policy, the text
  clean-up, and later the pause cutter for models that don't stream.
  `deny.toml` gains `otto-stt` as a `pipewire` wrapper when capture moves in.
- **Models are downloaded, not shipped.** The Settings app's Dictation pane
  lists Handy's recommended set, starting with Parakeet Unified English. The daemon's `InstallModel(s id)` downloads from
  handy-computer's Hugging Face repos into `$XDG_DATA_HOME/otto/speech/`,
  at the pinned revisions in Handy's catalogue, with progress signals, and
  checks the catalogue's SHA-256 (`sha2` is already in the lockfile). The licences (CC-BY-4.0 for Parakeet) are shown in the
  pane.
- **`dictation.toml` keeps its file and drops the engine keys.** `model` and
  `language` stay. `engine`, `url` and `hotwords_boost` are ignored once the
  HTTP path is removed. The daemon reads the file at each `Start`, so a
  change in Settings applies to the next dictation without a restart.

## What the clients become

- **otto-kit `dictation`**: `Engine` becomes the D-Bus client. `Capture`,
  `agreement.rs`, the multipart/WAV encoder and the VTT/JSON parsers go away.
  `Dictation::update` maps `Words` onto the field's settled and dimmed text and
  `Levels` onto the bars, so the field's behaviour and keys are unchanged.
- **otto-agents-kit, the launcher and Studio's chat**: no change beyond
  otto-kit.
- **otto-dictate**: the same client, behind its input method. Its balloon
  stays.
- **otto-bar**: a microphone indicator among the right-hand indicators
  (`src/dictation.rs`). It follows the manager's `State`, and it is the mic-on
  indicator for every dictation, whichever app started it.
  *Superseded by #434:* the sound indicator turns into a red microphone while
  any app records, otto-stt included, and its menu stops a dictation. The
  dictation-only indicator was dropped.
  - `idle`: hidden.
  - `listening`: a filled microphone glyph in the recording colour.
  - `finishing`: the same glyph, dimmed, until `Finished`.
  - `Error` set: the glyph with a warning badge, which clears at the next
    `Start`.
  - Clicking it opens a menu: which app is listening, Stop dictation, and
    Dictation Settings….

  The bar draws it itself, like the battery; it is not a StatusNotifierItem.
  It doesn't animate. The live levels belong to the island and the field.
- **otto-islands**: a "Dictation" live activity while `State` is
  `listening`. It shows the bars from `Levels` and the app that is listening,
  and a tap calls `Stop` on `ActiveSession`. Words stay in the field or
  balloon, where they can be corrected.

## Milestones

Each merges on its own.

0. **Handy parity, headless.** `otto-stt --wav <file>` runs the ported
   pipeline (VAD frames into the stream, finalize, clean-up) on a WAV and
   prints the text. On the recordings Handy kept here, it must give the text
   Handy stored for them in its history.
1. **The daemon over D-Bus.** Capture from PipeWire, levels, and the
   `org.otto.Dictation1` interface with live `Words`, plus the otto-dbus
   proxy. otto-kit gains the D-Bus engine next to the HTTP one, chosen by
   `dictation.toml` (`engine = "otto-stt"`).
2. **Switch the clients.** The field shows the stream's committed and
   tentative text. The spec's settling rule changes from "two passes agree" to
   "the model committed it". The agreement code goes with the HTTP path in 4,
   which still needs it.
3. **The top bar indicator and the island activity.** The bar indicator comes
   first: it needs only `State`, `Error` and `ActiveSession`.
4. **Models in Settings,** and the HTTP path removed: `engines/`, the
   `otto-stt-*` units, `install.sh` and the `ureq`/`serde_json` parts of
   otto-kit's `dictation` feature. otto-dictate moves into the packages.
5. **Packaging.** Add `otto-stt` and its D-Bus activation file to the pacman
   package, the AUR PKGBUILDs and the Nix flake, built with Vulkan
   (`spirv-headers`, `glslc`).

## Tests

- Unit tests in `otto-stt`: the VAD smoothing (onset, hangover, the audio
  kept before speech), the pause cutter on synthetic probabilities, and the
  text clean-up.
- Handy's own unit tests, ported with the code they test.
- A WER check on a few short checked-in clips, run by `cargo test -p otto-stt`
  only when the model file is present. It must not fail because the model
  is missing (no flaky tests).
- The daemon's D-Bus contract: start, words, stop, cancel, the owner
  vanishing, and a second `Start`.

## Spec sync

- `specs/dictation.md`: settling by the model's commit; the service; the island as the
  mic indicator; the engine list is now models.
- `specs/settings-app.md`, Dictation pane: models and downloads instead of
  engines and units.
- `specs/topbar.md`: nothing; #434's recording indicator covers dictation.
- `specs/dynamic-island.md`: the Dictation activity.
- 0012: mark the two revised decisions as revised by this plan.

## Open questions

- Should the daemon also serve one-shot transcription of a file
  (`TranscribeFile`), for Files or Studio? It's cheap once the model is
  loaded.
- Should the microphone go through a permission like the portal's, so a
  session-bus client can't start dictation silently? The island makes it
  visible either way.
- Italian: the baseline model is English only. Which of Handy's
  multilingual models becomes the second choice is decided after parity.

## Milestone 4b: the island as the dictation's surface (agreed 2026-12-05, done)

One indicator per job: the top bar's microphone says the mic is on; the words
show where they go.

- **With a caret** (otto-dictate, and Otto apps' own fields): the balloon under
  the caret, or the field, shows the words. The island shows nothing.
- **Without a caret** (a field that never reports its cursor rectangle): the
  island shows the receiver's icon, the equaliser and the live words. otto-dictate
  learns whether there is a caret from `otto_text_cursor_v1` (answered at once:
  `position` or `unavailable`), as otto-emoji does, and opens no balloon then.
- **Ask by voice**: its own shortcut runs `otto-dictate ask`. The island shows
  the Ask icon, the equaliser and the live words; the same shortcut or a tap on
  the island stops it, and the text starts a new Ask session through
  `otto-launcher --ask --send -- <text>`.
- **Plumbing**: a `Start` option `island` (b, default false) and a manager
  property `ActiveInIsland`; the island follows `Words` for the active session as
  it follows `Levels`. otto-kit's `Client::start` takes the flag.
- Open: the icon for Ask (there is no Ask desktop entry yet).
