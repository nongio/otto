# Otto User Guide

Otto is a Wayland compositor and desktop system with a Skia-rendered,
animation-first interface. This guide covers everything you can do with it as a
user: what the desktop is made of, how to drive it, and how to configure it.

## Where to start

If you are installing Otto for the first time, start with
[Getting Started](getting-started.md), then take the
[Desktop Tour](desktop-tour.md). Once it runs,
[Recommended Settings](recommended-settings.md) is a config worth stealing from.

## Using the desktop

| Page | What it covers |
|------|----------------|
| [Getting Started](getting-started.md) | Installing, launching, backends, first-run checklist |
| [Desktop Tour](desktop-tour.md) | Every element on screen and what it does |
| [Window Management](window-management.md) | Move, resize, maximize, minimize, tile, fullscreen, placement |
| [Tiling](tiling.md) | Tiled workspaces: keyboard, pointer, gaps, tile decorations, settings |
| [Workspaces](workspaces.md) | Multiple workspaces, per-monitor workspaces, moving windows |
| [Exposé & App Switcher](expose-and-switcher.md) | Overview of all windows, switching between apps |
| [Dock](dock.md) | Running apps, minimized windows, bookmarks, autohide, magnification |
| [Top Bar](topbar.md) | Clock, system tray, global application menus |
| [Dynamic Island](dynamic-island.md) | Notifications, live activities, permission dialogs |
| [Side Canvas](side-canvas.md) | The column that slides in from the right edge |
| [Keyboard Shortcuts](keyboard-shortcuts.md) | Binding syntax and the complete action list |
| [Touchpad Gestures](gestures.md) | Three-finger swipes, four-finger pinch |

## Applications

Otto ships a few applications of its own, built with `otto-kit`. All are early
versions: useful day to day, still filling in.

| Page | What it covers |
|------|----------------|
| [Files](files.md) | Browsing, typing a path, thumbnails, file operations, Peek, the file picker |
| [Files Command Palette](files-command-palette.md) | `Ctrl+P`: running commands by name, selecting and renaming by pattern |
| [Custom Commands in Files](files-custom-commands.md) | Writing scripts that add commands to Files, with a tutorial |
| [PDF from Pictures](files-pdf-command.md) | A longer script tutorial: progress, choices, two commands in one |
| [Settings](settings.md) | Editing the configuration live, display arrangement, shortcuts |
| [System-wide settings](system-settings.md) | Saving settings for everyone on a computer, and locking them |
| [Launcher](launcher.md) | Starting applications and switching windows from the keyboard |
| [Emoji Picker](emoji.md) | Finding an emoji and typing it into the focused window |
| [Ask and Agents](agents.md) | Running a coding agent from the desktop: setup, what each agent can do, modes |

## Configuring Otto

| Page | What it covers |
|------|----------------|
| [Configuration](configuration.md) | Where config files live and how they merge |
| [Recommended Settings](recommended-settings.md) | The config Otto's author runs — a Super-first keyboard and the rest |
| [Display](display.md) | Scaling, monitor arrangement, modes, virtual outputs, panels |
| [Theming](theming.md) | Light/dark, accent color, fonts, wallpaper, cursors, icons |
| [Customization](customization.md) | What the appearance settings do, shown on six configurations |
| [Input](input.md) | Keyboard layout and repeat, touchpad, pointer acceleration |
| [Network](network.md) | Wi-Fi, Ethernet and VPN: the indicator, joining a network, TCP/IP and DNS |
| [Audio](audio.md) | UI sound effects and sound themes |
| [Power Management](power-management.md) | Lid close, power button, suspend, clamshell |
| [Night Shift](night-shift.md) | Color temperature and brightness |
| [Autostart](autostart.md) | `exec_once`, XDG autostart, systemd integration |
| [Clipboard](clipboard.md) | Clipboard persistence and history managers |
| [Desktop Widgets](desktop-widgets.md) | Running layer-shell widgets and dashboards on the desktop |
| [Open Standards](desktop-standards.md) | Every XDG standard and Wayland protocol Otto supports: apps, icons, trash, portals, fonts, panels, clipboard, capture |

## Sessions and remote access

| Page | What it covers |
|------|----------------|
| [Lock Screen](lock-screen.md) | Locking, idle auto-lock, fingerprint unlock, PAM setup |
| [Login Greeter](login-greeter.md) | Using Otto as the login screen with greetd |
| [Screen Sharing](screen-sharing.md) | Portal setup, browsers, OBS, AirPlay, screenshots |
| [Privacy](privacy.md) | What apps were allowed, remembered shares, the password panel |
| [Accessibility](accessibility.md) | Screen readers and keyboard-only use: setup, what is announced, driving Otto's applications from the keyboard |
| [Remote Desktop](remote-desktop.md) | `otto-rdp`, virtual outputs, connecting from RDP clients |
| [Scripting](scripting.md) | `otto-msg`: driving windows and tiling from a script, in i3's command language |

## Getting help

| Page | What it covers |
|------|----------------|
| [Troubleshooting](troubleshooting.md) | Logs, common failures, and how to report a bug |
| [Reporting a Bug](bug-reports.md) | `otto-msg doctor`: gather system details and logs, choose what to share, attach one file |
| [Credits](credits.md) | The wallpapers, icons and fonts in Otto's screenshots, and who they belong to |

## How it works, and helping build it

There is a second guide for people who want to look inside: the
[Developer Guide](../developer/README.md) covers how Otto is put together, from
the scene graph and the render loop to the dock, exposé and the protocols it
speaks. It is worth a read even if you never intend to write any code, since
most of what the pages above describe is explained there.

Otto is open to contributions of every size: running it and saying what broke,
filing a bug, writing a page of documentation, picking up a feature. Start at
the [issue tracker](https://github.com/nongio/otto/issues), or say hello first
in one of the rooms below.

Questions and feedback are welcome on [Discord](https://discord.gg/Mp7cBfaACD) or in the Matrix room
[`#otto-compositor:matrix.org`](https://matrix.to/#/#otto-compositor:matrix.org).
