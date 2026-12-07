# otto-stt

Otto's speech-to-text service. It serves `org.otto.Dictation1` on the session bus, captures the microphone while a dictation runs, keeps only the speech, and turns it into text with one model loaded through transcribe.cpp: live while you speak, finished when you stop. Plan: `components/otto-agents/docs/plans/0016-dictation-service.md`.

- **Layer:** app. Called over D-Bus by otto-kit's `dictation` (proxy: `otto_dbus::dictation`).

## Dependencies
- **External:** `transcribe-cpp` (MIT, handy-computer), which builds transcribe.cpp and ggml from source. The `vulkan` feature (on by default) needs `glslc` and the Vulkan and SPIR-V headers at build time; without it the engine runs on the CPU. A clean release build takes about five minutes. Only this crate links it.
- **Internal:** `otto-dbus` for the bus name and path, `otto-foundations` for logging and XDG paths.
- `pipewire` for the microphone (a wrapper in `deny.toml`), `zbus` on tokio for the bus.
- `ureq` downloads models from Hugging Face; `sha2` checks them; `serde_json` reads the catalogue and `toml` reads `dictation.toml`.
- Models live in `$XDG_DATA_HOME/otto/speech/`, downloaded through the bus (`Download`) from handy-computer's Hugging Face repos at the revisions Handy's catalogue pins. The default is `parakeet-unified-en-0.6b-Q8_0.gguf` (CC-BY-4.0); every dictation also needs `silero-vad-v6.2-F32.gguf`, which comes with the first download.

## Develop
- `cargo run --release -p otto-stt` serves the bus name until stopped. `OTTO_STT_WAV=clip.wav` plays that file in real time in place of the microphone, for trying a client without speaking. `org.otto.Dictation.service` is the activation file the packages will install.
- `cargo run --release -p otto-stt -- --wav clip.wav` dictates a 16 kHz mono 16-bit WAV as if it were the microphone: live text on stderr, final text on stdout. `--model`, `--vad`, `--language` and `--word` (repeatable custom words) override the defaults; without `--model` it runs on the model `dictation.toml` picks, which must be downloaded.
- Logs: `RUST_LOG=otto_stt=debug`. Tests: `cargo test -p otto-stt`.

## Where things are
- `service.rs` serves the interface: one capture and one session object per dictation, signals from the worker's events, and cancelling a caller that leaves the bus. `worker.rs` is the recogniser's thread: it loads the models on first use, runs one dictation at a time and unloads after five minutes idle. `capture.rs` is the PipeWire stream; `levels.rs` the band levels.
- `catalog.rs` is Handy's model catalogue (`catalog.json`, copied as it is): the curated speech models at their declared quantisation, and the VAD. `download.rs` fetches one into the speech folder through a `.part` file, checked by size and SHA-256. `choice.rs` reads `model` from `dictation.toml` as each dictation starts; the worker swaps models when it changes.
- `dictation.rs` runs one dictation: the decode policy, the stream, the decode of the whole recording when the stream fails or ends empty, and the clean-up.
- `gate.rs` keeps the speech (Handy's capture sink); `vad/` is the smoothed Silero detector; `policy.rs` picks streaming, chunking or one run; `text.rs` and `soundex.rs` clean the text; `engine.rs` loads the model.

## Rules
- The pipeline is a port of Handy (github.com/cjpais/Handy, MIT). Each ported file says where it comes from. Keep Handy's timings, thresholds and decode policy; change one only as a deliberate step after parity, and say so in the file.
- To update the models, copy Handy's `src-tauri/src/catalog/catalog.json` over `src/catalog.json` whole; a new `schema` needs `catalog.rs` changed with it.
- Backends are registered once, with the GPU, before any model loads (`engine::init_backends`); Silero loads on the CPU.
