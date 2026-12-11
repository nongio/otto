# Autostarting Applications

Otto supports three complementary approaches for launching applications automatically at startup. Choose the one that best fits your workflow, or combine them.

## Config Reference

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `exec_once` | array of commands | `[]` | Commands to run once at startup |
| `xdg_autostart` | bool | `false` | Scan XDG autostart directories for `.desktop` entries |
| `systemd_notify` | bool | `false` | Send `sd_notify(READY=1)`, for a `Type=notify` unit that runs Otto |

---

## 1. `exec_once` — Run Commands at Startup

The simplest option. Define a list of commands in your Otto config file and they will be spawned once, in order, when the compositor is ready.

```toml
# ~/.config/otto/config.toml

[[exec_once]]
cmd = "waybar"
args = []

[[exec_once]]
cmd = "dunst"
args = []

[[exec_once]]
cmd = "wlsunset"
args = ["-l", "48.8", "-L", "2.3"]
```

Each entry takes:

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `cmd` | string | yes | Executable name (must be on `$PATH`) or absolute path |
| `args` | array of strings | no | Command-line arguments (defaults to `[]`) |
| `enabled` | bool | no | `false` keeps the entry and its place in the list without starting it (defaults to `true`) |

You can also manage this list in **Settings → Lock & Login → Start at login**. The **Startup apps** pop-up sets `xdg_autostart` (*Otto only* or *Otto + XDG*). The list under it shows every entry in launch order: drag one to move it, untick it to keep it without starting it (`enabled = false`), **+** adds an app's `.desktop` file, a program or a typed command, and **−** removes the selected one. Otto's own apps (top bar, dynamic island, dictation, stash, Agents panel) can be unticked but not removed. **Open config file** opens the file itself. Your list replaces the system one in `/etc/otto/config.toml`, so the first change copies the system list into your config before changing it. Changes apply at the next login.

Entries are spawned non-blocking (fire-and-forget) in listed order. Otto calls `spawn()` sequentially but does not wait for any process to become ready before launching the next. There is no startup ordering or readiness guarantee between entries.

### Environment

Each spawned process inherits the compositor's environment with the following additions:

| Variable | Value | When |
|----------|-------|------|
| `WAYLAND_DISPLAY` | Socket name (e.g., `wayland-1`) | Always |
| `DISPLAY` | X11 display (e.g., `:0`) | When XWayland is active |
| `XDG_SESSION_TYPE` | `wayland` | Always |
| `XDG_CURRENT_DESKTOP` | `otto` | Always |

**Best for:** personal dotfiles, simple setups, or apps you always want running.

**Limitation:** Otto does not restart crashed processes. Use a supervisor (systemd, s6, runit) if you need that.

---

## 2. XDG Autostart Entries

Otto can respect the [XDG Autostart specification](https://specifications.freedesktop.org/autostart-spec/latest/), reading `.desktop` files from standard autostart directories.

Enable it in your config:

```toml
xdg_autostart = true
```

### Directory Scan Order

Otto scans directories in this order, with later entries overriding earlier ones by filename:

1. **System dirs**: each directory in `$XDG_CONFIG_DIRS` (defaults to `/etc/xdg`), with `/autostart` appended
   ```
   /etc/xdg/autostart/*.desktop
   ```
2. **User dir**: `$XDG_CONFIG_HOME/autostart` (defaults to `~/.config/autostart`)
   ```
   ~/.config/autostart/*.desktop
   ```

If a user entry has the same filename as a system entry, the user entry takes precedence.

### Filtering Rules

Otto implements the full XDG autostart filtering spec:

| Field | Effect |
|-------|--------|
| `Hidden=true` | Entry is skipped |
| `OnlyShowIn=Otto` | Only launched when running under Otto |
| `NotShowIn=Otto` | Skipped when running under Otto |
| _(neither set)_ | Always launched |

The desktop environment name matched is `Otto` (case-insensitive).

### Example

`~/.config/autostart/mako.desktop`:

```ini
[Desktop Entry]
Type=Application
Name=Mako
Exec=mako
Hidden=false
```

**Best for:** distro-managed or shared configurations, apps that ship their own `.desktop` autostart file.

---

## 3. Systemd User Services

The most robust approach for production setups. When Otto runs as your session (from the login screen or `otto --tty-udev`), it starts `otto-session.target`, which starts `graphical-session.target` and every user service that wants it. When Otto exits, the target stops and those services stop with it. Nothing has to be turned on for this.

A nested Otto (`--winit`, `--x11`) and the login screen (`--login`) start no services.

### What Happens at Startup

After the Wayland socket is listening, Otto:

1. Hands `WAYLAND_DISPLAY`, `XDG_CURRENT_DESKTOP`, `XDG_SESSION_TYPE` and the language to the systemd user manager and to D-Bus activation
2. Starts XWayland and hands over `DISPLAY` the same way
3. Starts `otto-session.target`

### Starting a Service with Otto

A user service that should run with the session wants `graphical-session.target` and is part of it:

```ini
# ~/.config/systemd/user/waybar.service
[Unit]
Description=Waybar status bar
After=graphical-session.target
PartOf=graphical-session.target

[Service]
ExecStart=/usr/bin/waybar

[Install]
WantedBy=graphical-session.target
```

```sh
systemctl --user enable waybar.service
```

It starts at your next login. To run a service only in Otto sessions and not in other desktops you log into, use `WantedBy=otto-session.target` instead.

### Running Otto Itself as a Service

If you start Otto from a systemd unit, make it `Type=notify` and turn on `systemd_notify`, so systemd knows when the compositor is up. Any of these three methods works:

```toml
# Option A: config file
systemd_notify = true
```

```sh
# Option B: CLI flag
otto --tty-udev --systemd-notify
```

```sh
# Option C: environment variable
OTTO_SYSTEMD_NOTIFY=1 otto --tty-udev
```

Otto then sends `READY=1` through `sd_notify` once the Wayland socket is listening. Create `~/.config/systemd/user/otto.service`:

```ini
[Unit]
Description=Otto Wayland Compositor
After=systemd-user-sessions.service

[Service]
Type=notify
ExecStart=/usr/bin/otto --tty-udev --systemd-notify
Restart=on-failure

[Install]
WantedBy=default.target
```

Enable and start:

```sh
systemctl --user enable otto.service
systemctl --user start otto.service
```

**Best for:** production installations, multi-user systems, services that need strict startup ordering or automatic restart.

---

## Combining Approaches

The three methods are not mutually exclusive. A common setup:

| Method | Use for |
|--------|---------|
| **systemd** | Otto itself + critical infrastructure (portals, PipeWire) |
| **`exec_once`** | Personal lightweight utilities (clipboard manager, notification daemon) |
| **`xdg_autostart`** | Desktop apps that ship their own autostart `.desktop` file |

### Execution Order

1. Wayland socket becomes ready
2. The session's environment is exported to systemd and D-Bus
3. `sd_notify(READY=1)` is sent (if enabled)
4. XWayland starts and `DISPLAY` is exported
5. `otto-session.target` is started, and with it `graphical-session.target`
6. `exec_once` entries are spawned in order
7. XDG autostart entries are launched (if enabled)
