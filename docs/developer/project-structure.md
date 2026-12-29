# Project Structure

Otto is a Cargo workspace. The root crate is the compositor itself, and
`crates/` holds libraries split out of it (today the render stack,
`otto-render`). `components/` holds the applications and the libraries they
share; each application is a separate binary that talks to the compositor over
Wayland and D-Bus like any other client.

That split is deliberate and worth internalising early: **the top bar, the
launcher, the lock screen and the greeter are not part of the compositor.**
They are ordinary Wayland clients built with `otto-kit`. Only the dock,
exposé, the app switcher and window decorations are drawn server-side.

## The compositor crate

```
src/
├── main.rs              Entry point, backend selection
├── lib.rs               Library exports
├── state/               The big compositor state + most protocol handlers
├── shell/               Window management: xdg-shell, layer-shell, XWayland, decorations
├── workspaces/          Workspaces, window views, dock, app switcher, exposé
│   ├── dock/            The compositor-drawn dock
│   ├── app_switcher/    Cmd-Tab switcher
│   └── window_view/     Per-window rendering and effects (genie minimize)
├── input/               Keyboard and pointer event handling
├── input_handler.rs     Seat wiring, hit-testing, focus routing
├── focus.rs             What currently has keyboard/pointer focus
├── a11y/                AT-SPI adapter for Otto's own chrome
├── config/              TOML parsing, layered config, shortcuts
├── theme/               Colour palettes and text styles
├── render.rs            Builds the per-output render element list
├── udev/                Production backend: DRM/GBM/libinput (see below)
├── winit.rs             Development backend: run inside another compositor
├── x11.rs               X11 client backend (basic, not actively maintained)
├── headless.rs          Headless backend used by the integration tests
├── screenshare/         PipeWire screen capture + org.otto.ScreenCast
├── virtual_output/      Virtual (non-physical) outputs
├── settings/            Setting schema and storage
├── settings_service.rs  org.otto.Settings D-Bus service
├── surface_style/       otto-surface-style-v1: client-driven layer styling
├── otto_dock/           otto-dock-v1: lets clients contribute dock items
├── text_cursor/         otto-text-cursor-v1: where the caret is, for clients
├── audio/               Volume and output device handling
├── lock.rs              ext-session-lock-v1
├── login.rs             greetd session handoff
└── utils/               Shared helpers (natural layout, geometry, …)
```

The render stack is the `otto-render` crate, which `lib.rs` re-exports under
its old paths (`crate::renderer`, `crate::skia_renderer`, …):

```
crates/otto-render/src/
├── skia_renderer.rs     Skia wrapper over Smithay's GlesRenderer
├── renderer/            EGL surfaces, textures, GPU sync; vulkan/ is Skia on Vulkan
├── render_elements/     Render element types handed to the damage tracker
├── drawing.rs           Pointer element, fps counter
├── textures_storage.rs  Texture cache
├── render_phase_stats.rs Per-phase frame timings
└── debug_hooks.rs       File-driven debug toggles
```

Being its own crate, it cannot reach into windows, workspaces, input or the
configuration: the compositor hands it elements and settings.

`src/udev/` is a directory. The interesting parts are `render.rs` (the frame
path, by far the largest), `planes.rs` and `backdrop.rs` (hardware plane
scanout and cross-plane blur), `init.rs` and `device.rs` (DRM setup and
hotplug), and `input.rs` and `edge_swipe.rs` (the libinput event dispatch).

## Components

Each is a crate in `components/`, either an application or a library the
applications share:

| Component | What it is |
|-----------|------------|
| `otto-kit` | The UI toolkit every other component is built on: window/surface plumbing, theme, typography, icons, widgets |
| `otto-bar` | The top bar: clock, tray, global menus |
| `otto-islands` | The dynamic island: notifications, HUD, permission dialogs |
| `otto-launcher` | Keyboard-driven app and window launcher |
| `otto-files` | The file manager |
| `otto-peek` | Press space on a file and see it: the Peek previewer |
| `otto-emoji` | Emoji picker that types the pick into the focused window |
| `otto-settings` | Settings application |
| `otto-mixer` | Mixer: the PipeWire graph as a patchbay, the engine's rate and buffer size, and `otto-mixer-service`, which keeps saved links |
| `otto-lock` | Lock screen, backed by PAM |
| `otto-greeter` | Login screen, backed by greetd |
| `otto-auth-ui` | The password panel shared by the greeter and the lock screen |
| `otto-system-config` | The pkexec helper that writes `/etc/otto/config.toml` when Settings saves something system-wide |
| `otto-msg` | Drives the compositor from a script, the way `i3-msg` and `swaymsg` do, and writes bug reports (`otto-msg doctor`) |
| `otto-setup` | Sets Otto up the first time from a terminal, starting with the agents |
| `otto-network` | The network through NetworkManager: a snapshot model and its actions, shared by the top bar's indicator and Settings' Network pane |
| `otto-search` | File search over the desktop's index: the query language, shared by Files, and the `otto-search` command |
| `otto-audio-graph` | The PipeWire graph followed live: nodes, ports, links, node identity and the saved routing, shared by Audio and its service |
| `otto-agents` | Runs agents, in herdr or over ACP, and serves them over the Agent Host Protocol |
| `otto-foundations` | Library: the UI-free base, XDG directories, `file://` URIs and name matching; see [otto-foundations.md](otto-foundations.md) |
| `otto-agents-client` | Library: talking to `otto-agents`, its socket, session URIs and file URIs, and the harness presets |
| `otto-media-kit` | Library: video playback for Otto apps; a sandboxed GStreamer worker plus the player view that draws its frames |
| `otto-md-kit` | Library: Markdown parsed into the toolkit's block vocabulary |
| `otto-term-kit` | Library: the terminal interfaces of `otto-msg doctor` and `otto-setup` |
| `otto-rdp` | Serves a virtual output over RDP; see [rdp-virtual-output.md](rdp-virtual-output.md) |
| `xdg-desktop-portal-otto` | Portal backend: screencast, screenshot, settings, access dialogs, file chooser |

## Other top-level directories

```
protocols/       Wayland protocol XML (otto-surface-style, otto-dock,
                 otto-text-cursor, wlr-*)
docs/            user/ and developer/ guides
specs/           Behavioural specs — the contract each feature must meet
tests/           Integration tests that drive the headless backend
sample-clients/  Minimal Wayland clients for testing protocol behaviour
examples/        Cargo examples, built with `cargo run --example`
scripts/         Session launchers, packaging, and test helpers
assets/          Screen recordings and press material
resources/       Runtime resources (locales, desktop entries, icons, …)
website/         Hugo site generated from docs/
```

## Build & run

### Prerequisites

Package names vary by distribution. The Debian/Ubuntu names are what CI
installs, so that list is the authoritative one: see the "System dependencies"
step in [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml).

- Wayland and input: `libwayland`, `libxkbcommon`, `libudev`, `libinput`,
  [`libseat`](https://git.sr.ht/~kennylevinsen/seatd)
- Graphics: `libgbm`, `libdrm`, `libEGL`/Mesa, `libpixman`, `libdisplay-info`
- Text: `freetype`, `fontconfig`
- Session and IPC: `libdbus`, `libsystemd`
- Screen sharing and remote desktop: `pipewire`, `gstreamer` and
  `gstreamer-plugins-base` (`otto-rdp`)
- Authentication: `libpam` (`otto-lock`, `otto-greeter`)

On Debian and Ubuntu:

```sh
sudo apt-get install -y libdrm-dev libudev-dev libgbm-dev libxkbcommon-dev \
  libegl1-mesa-dev libwayland-dev libinput-dev libdbus-1-dev libsystemd-dev \
  libseat-dev libpipewire-0.3-dev libfreetype-dev libfontconfig-dev \
  libdisplay-info-dev libpixman-1-dev libgstreamer1.0-dev \
  libgstreamer-plugins-base1.0-dev libpam0g-dev
```

Add `xwayland` to run X11 applications inside Otto.

### Running

With no backend flag, Otto picks `--winit` when `WAYLAND_DISPLAY` is set and
`--tty-udev` otherwise. The check does not look for X11, so on an X11 session
pass `--winit` explicitly, or Otto tries to take the display from the running
desktop.

```sh
cargo run -- --winit          # windowed, inside an existing session — the dev path
cargo run -- --tty-udev       # bare metal DRM/GBM — needs root or libseat
cargo run -- --x11            # as an X11 client
cargo build --release
```

Build a single component with `-p`:

```sh
cargo build -p otto-kit
cargo run -p otto-settings
```

To run a component against a development compositor, point it at the
compositor's socket (Otto takes the next free one, usually `wayland-1` when
you are already inside a session):

```sh
cargo run -- --winit &
WAYLAND_DISPLAY=wayland-1 cargo run -p otto-bar
```

Minimum supported Rust is 1.87.0 for the compositor; building the whole
workspace needs 1.96.0, which `otto-rdp` pins through GStreamer.

## Feature flags

The canonical list is `[features]` in the workspace `Cargo.toml`. The default
build is deliberately lean. Enable developer tooling on demand:

```sh
cargo run --features dev -- --winit
```

| Feature | Effect |
|---------|--------|
| `dev` | Convenience: `debug` + `profile` + `debugger` + `debug-hooks` |
| `debug` | Debug-only functionality, including RenderDoc capture |
| `debug-hooks` | File-driven live toggles and command files under `/tmp` (see `crates/otto-render/src/debug_hooks.rs`) |
| `debugger` | lay-rs scene debugger on `localhost:8000`, needed to inspect the live scene graph |
| `debug-kms` | Extra KMS/plane logging; opt in explicitly |
| `profile` | Puffin profiling (compositor + lay-rs) |
| `profile-with-tracy`, `profile-with-tracy-mem` | Tracy profiling, optionally with memory tracking |
| `perf-counters` | Extra per-frame statistics logging (see [Render Baseline](render-baseline.md)) |
| `ticker` | On-screen FPS counter |
| `metrics` | Render metrics collection |

Backends are features too: `udev`, `winit`, `x11`, plus `xwayland` and `egl`.
`default` is `egl`, `winit`, `udev`, `renderer_sync` and `xwayland`; `x11` and
`headless` are opt-in.
