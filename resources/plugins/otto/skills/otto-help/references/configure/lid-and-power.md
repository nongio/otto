# The lid, the power button and idle

Otto handles the laptop lid, the hardware power button and what happens when
the computer is left alone, rather than leaving them to systemd-logind or an
idle daemon, because it knows things they do not: whether an external monitor
is attached, whether someone is watching a remote session, and whether the
machine is plugged in.

All of these settings apply live. All but one are the person's own and change
without a password; `power_management.hibernate_delay` is machine-wide (see
below).

## Exact commands

```sh
# Who handles the lid: true = Otto, false = logind
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.manage_lid_switch b true

# What closing the lid does: "auto" (sleep) or "disable_internal_screen" (keep running)
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.on_lid_close s "auto"

# What the power button does: "lock", "suspend", "shutdown" or "ignore"
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.on_power_button s "suspend"

# How the computer sleeps: "suspend", "suspend_then_hibernate" or "hibernate"
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.sleep s "suspend_then_hibernate"

# Idle, per power source (battery / ac), in seconds; 0 is never
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.ac.screen_off i 900
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.battery.sleep i 600

# How long "suspend_then_hibernate" stays suspended, in seconds. System-wide
# only: it asks for an administrator's password.
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings SetSystem 'a{sv}asas' 1 power_management.hibernate_delay i 3600 0 0
```

## The settings

| Identifier | Type | Apply | Default | Allowed | Example | What it does |
|---|---|---|---|---|---|---|
| `power_management.manage_lid_switch` | bool | live | `true` | `true`, `false` | `b false` | Let Otto act on the lid rather than leaving it to logind. |
| `power_management.on_lid_close` | enum | live | `auto` | `auto`, `disable_internal_screen` | `s "disable_internal_screen"` | What happens when the laptop lid is closed. It sleeps the way Sleep mode says. |
| `power_management.on_power_button` | enum | live | `lock` | `ignore`, `lock`, `suspend`, `shutdown` | `s "suspend"` | What happens when the hardware power button is pressed. Sleep follows Sleep mode. |
| `power_management.sleep` | enum | live | `suspend_then_hibernate` | `suspend`, `suspend_then_hibernate`, `hibernate` | `s "suspend"` | How the computer sleeps: when it is idle, when the lid closes, from the power button and from the sleep buttons. |
| `power_management.hibernate_delay` | int | live | `7200` | 600 – 43200, step 60 | `i 3600` | How long a `suspend_then_hibernate` sleep stays suspended before it hibernates. **System-wide only** (`SetSystem`, administrator's password). |
| `lock.on_suspend` | bool | live | `true` | `true`, `false` | `b false` | Lock the session before every sleep. |
| `power_management.battery.screen_off` | int | live | `300` | 0 – 86400, step 60 | `i 120` | Seconds without input before the displays power off on battery. |
| `power_management.battery.lock` | int | live | `300` | 0 – 86400, step 60 | `i 300` | Seconds without input before the session locks on battery. |
| `power_management.battery.sleep` | int | live | `900` | 0 – 86400, step 60 | `i 600` | Seconds without input before the computer sleeps on battery, the way `sleep` says. |
| `power_management.ac.screen_off` | int | live | `600` | 0 – 86400, step 60 | `i 900` | The same, on AC power. |
| `power_management.ac.lock` | int | live | `600` | 0 – 86400, step 60 | `i 900` | The same, on AC power. |
| `power_management.ac.sleep` | int | live | `0` | 0 – 86400, step 60 | `i 1800` | The same, on AC power. |

0 is never; anything else below 30 is read as 30. Idle sleep follows `sleep`
like the lid does; there is no separate idle hibernate, so to hibernate a while
after sleeping pick `suspend_then_hibernate`. An app that keeps the screen
awake (a playing video) holds every stage off. In Settings these are all on
the Power pane: *On battery*, *Plugged in*, then *Sleep*. The full picture is
in `docs/power-management.md`.

`power_management.hibernate_delay` is systemd's `HibernateDelaySec`, one value
for the whole machine. Saving it writes `/etc/otto/config.toml` and
`/etc/systemd/sleep.conf.d/50-otto.conf`; reading it reports what systemd's
files say. Do not edit `/etc/systemd/sleep.conf` for it.

## First: logind has to stay out of the way

**None of this works until logind is told not to act first.** Otto never sees
the event otherwise, and its settings do nothing.

```ini
# /etc/systemd/logind.conf
HandleLidSwitch=ignore
HandlePowerKey=ignore
```

Then `sudo systemctl restart systemd-logind`, or reboot.

This is a root-owned system file. **Ask the person before editing it**, and tell
them it needs sudo. If they would rather not, set
`power_management.manage_lid_switch` to `false` and let logind keep the job —
their policy then lives in `logind.conf`, not in Otto.

## What each lid value does

| Value | What happens when the lid closes |
|---|---|
| `auto` | Turn off the internal panel, then sleep the way `sleep` says — **unless the session is still in use** (see below) |
| `disable_internal_screen` | Turn off the internal panel and keep running. Never sleeps, never locks |

Whether the sleep locks first is `lock.on_suspend` (on by default), as for
every sleep. `lock` is no longer accepted over the bus; an old config file
that has it loads as `auto` with `lock.on_suspend` on.

**"Still in use" means one of two things**, and under `auto` either one stops
the sleep:

1. **An external monitor is connected** — clamshell mode. The internal panel
   goes dark, the session carries on on the external screen, and it does *not*
   lock: the person is sitting in front of it.
2. **A remote client is actually consuming frames** — a screenshare session, or
   an RDP client pulling from a virtual output. Closing the lid does not cut off
   a remote user. A stream that exists but is paused, with nothing reading it,
   does not count.

Otherwise the session is out of reach and Otto puts the machine to sleep the
way `sleep` says, because a laptop that keeps running in a bag gets hot.

**Reopening restores everything**: same monitor layout, same primary, same
workspaces, windows and dock. Closing and reopening is visually a no-op.
`disable_internal_screen` is the exception — the panel stays off even with the
lid open, which is what a kiosk or a display-manager host wants.

## What each power-button value does

| Value | What happens |
|---|---|
| `lock` | Launch the configured locker — the default |
| `suspend` | Sleep the way `sleep` says, through logind |
| `shutdown` | Power off, through logind |
| `ignore` | Otto stays out of it: logind's `HandlePowerKey` decides, and the key reaches the focused application as `XF86PowerOff` |

Anything other than `ignore` needs `HandlePowerKey=ignore` in `logind.conf`.

The button is read from its **raw hardware key code**, so it works whatever the
keyboard layout is and whatever has grabbed the keyboard — a fullscreen game,
the lock screen, a greeter. There is no state in which pressing it does nothing.

## How it sleeps

| `sleep` | What happens |
|---|---|
| `suspend` | Suspend to RAM. Instant wake, the battery keeps draining. |
| `suspend_then_hibernate` | The default. Suspend, then hibernate after `hibernate_delay` (systemd's `HibernateDelaySec`) or on low battery. A laptop left closed for long keeps its battery. |
| `hibernate` | Write memory to swap and power off. |

Hibernating needs swap at least the size of memory and a resume device. When
logind says the machine cannot (`busctl call org.freedesktop.login1
/org/freedesktop/login1 org.freedesktop.login1.Manager CanSuspendThenHibernate`
answers other than `yes`/`challenge`), Settings refuses the value, except the
default, which there simply suspends: Settings shows it as *Suspend* with a
note that the computer can't hibernate. Idle, the lid and the power button
take a hibernating mode only when logind answers `yes`, and suspend otherwise,
with a log line.

## Two setups to copy

A laptop that sleeps and wakes locked:

```sh
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.manage_lid_switch b true
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.on_lid_close s "auto"
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv lock.on_suspend b true
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.on_power_button s "lock"
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.battery.lock i 600
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.ac.lock i 600
```

A machine that must never sleep — a media box, an always-on machine with a
display:

```sh
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.manage_lid_switch b true
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.on_lid_close s "disable_internal_screen"
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.on_power_button s "ignore"
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.ac.sleep i 0
busctl --user call org.otto.Settings /org/otto/Settings org.otto.Settings Set sv power_management.battery.sleep i 0
```

## What Otto does not do

Do not offer these — there is no setting for them:

- **No dimming** before the screens go off.
- **No hybrid sleep**, and no idle hibernate stage of its own (Sleep mode
  covers it).
- **No battery-level policy** — nothing like "suspend at 5%".
- **The dock and top bar stay on the primary monitor** in clamshell mode; they
  do not move to the external screen.

`systemd-logind` and tools like `swayidle` still work alongside Otto for the
missing pieces.

## If it does not work

**It suspends on lid close even with an external monitor attached.** logind is
still set to handle the lid, so it suspends before Otto's clamshell check ever
runs. Fix `HandleLidSwitch=ignore` and restart logind.

## Read next

- https://nongio.github.io/otto/power-management/
- [lock-screen.md](lock-screen.md) — which locker runs
