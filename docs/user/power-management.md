# Power Management

Otto handles the laptop lid switch and the hardware power button itself, rather
than leaving them to systemd-logind. This lets it make smarter decisions — it
knows whether you have an external monitor attached, or whether someone is
watching a remote session.

## Prerequisite: tell logind to stay out of the way

For any of this to work, logind must be configured not to act first:

```ini
# /etc/systemd/logind.conf
HandleLidSwitch=ignore
HandlePowerKey=ignore
```

Then `sudo systemctl restart systemd-logind` (or reboot).

If you skip this, logind suspends the machine before Otto sees the event, and
Otto's settings have no effect.

## The lid switch

```toml
[power_management]
manage_lid_switch = true
on_lid_close = "auto"
```

### `manage_lid_switch`

`true` (the default) means Otto owns the lid. `false` hands everything back to
logind. Set your policy there instead.

### `on_lid_close`

| Value | Behaviour |
|-------|-----------|
| `"auto"` | Turn off the internal panel, then sleep **unless** the session is still in use |
| `"lock"` | Same as `"auto"`, but lock the session first, so the machine wakes to the lock screen |
| `"disable_internal_screen"` | Turn off the internal panel and keep running. Never suspend, never lock. |

### What "still in use" means

With `"auto"` or `"lock"`, Otto does **not** sleep when either is true:

- **An external monitor is connected** (clamshell mode). The internal panel
  goes dark, the session keeps running on the external screen, and it does *not*
  lock: you are sitting in front of it.
- **A remote client is actively consuming frames**: a portal
  [screenshare](screen-sharing.md) session exists, or a virtual output's
  PipeWire stream is actually streaming (an [RDP](remote-desktop.md) client is
  connected and pulling frames). Closing the lid does not cut off a remote user.

  A stream that merely exists but is paused, with nothing consuming it, does not
  block suspend.

Otherwise the session is out of reach, and Otto puts the machine to sleep the
way [Sleep mode](#sleep-and-hibernate) says, because a laptop that keeps
running in a bag gets hot.

### Reopening

The internal panel comes back exactly as it was: same position in the monitor
layout, same primary status, same workspaces, same windows, same dock. Closing
and reopening the lid is visually a no-op.

This holds for every `on_lid_close` value, `disable_internal_screen` included.

## The power button

```toml
[power_management]
on_power_button = "lock"
```

| Value | Behaviour |
|-------|-----------|
| `"lock"` | Launch the configured locker (the default) |
| `"suspend"` | Sleep the way [Sleep mode](#sleep-and-hibernate) says, via logind |
| `"shutdown"` | Power off via logind |
| `"ignore"` | Otto stays out of it: logind's `HandlePowerKey` decides, and the key reaches the focused application as `XF86PowerOff` |

Anything other than `"ignore"` needs `HandlePowerKey=ignore` in `logind.conf`,
otherwise logind acts first.

Otto reads the power button from its **raw hardware key code**, so it works
whatever your keyboard layout is and whatever has grabbed the keyboard: a
fullscreen game, a lock screen, a greeter. There is no state in which pressing
the power button does nothing.

## Sleep and hibernate

The login screen, the lock screen and the Otto menu (the two dots at the far
left of the top bar) each have a way to send the machine to sleep. The Otto
menu also has **Restart…** and **Shut Down…**, which ask first.

**Settings › Power › Sleep mode** says how the computer sleeps, wherever the
sleep comes from: closing the lid, the power button set to sleep, and the
sleep buttons.

| Sleep mode | `sleep =` | What happens |
|---|---|---|
| **Suspend** (the default) | `"suspend"` | Memory stays powered. Waking is instant, but the battery keeps draining. |
| **Suspend, then hibernate** | `"suspend_then_hibernate"` | Suspends, then hibernates after a while (`HibernateDelaySec` in `/etc/systemd/sleep.conf`), or sooner when the battery runs low. A laptop left closed for a day still has its battery. |
| **Hibernate** | `"hibernate"` | Writes memory to disk and powers off. Waking takes longer. |

```toml
[power_management]
sleep = "suspend_then_hibernate"
```

Hold **Cmd** and a sleep button hibernates straight away: on the login and
lock screens its glyph changes, and in the Otto menu **Sleep** becomes
**Hibernate**. Let go and it changes back. With **Hibernate** picked, Cmd
suspends instead.

Hibernating needs swap at least as large as your memory and a resume device
the kernel knows about. When logind says the machine cannot hibernate (or
suspend then hibernate), Settings doesn't offer that choice, the sleep buttons
suspend, and Cmd does nothing. Closing the lid and the power button are
stricter: they hibernate only when logind allows it without asking for a
password, since nobody is there to type one, and suspend otherwise. The login
screen reads only `/etc/otto/config.toml`, so set it there too if you want it
before logging in.

## Idle locking

Auto-lock after a period of inactivity is configured separately, under `[lock]`:

```toml
[lock]
auto_lock_timeout = 300   # seconds; 0 disables
```

See [Lock Screen](lock-screen.md) for the full picture, including how
`idle-inhibit` clients (video players, presentations) hold the countdown off.

## What is not implemented

- **DPMS blanking on idle.** The screen does not turn off by itself. Only
  auto-lock is timer-driven.
- **Idle suspend.** Otto never suspends on a timer, only on lid close.
- **Hybrid sleep**, and hibernating on a timer or from the lid.
- **Battery-level policies**: no "suspend at 5%".
- **Moving the dock and top bar to the external monitor** while the internal
  panel is off in clamshell mode. They stay assigned to the primary monitor.

For the missing pieces, `systemd-logind` and tools like `swayidle` still work
alongside Otto.

## A couple of recipes

**Laptop that suspends and wakes locked:**
```toml
[power_management]
manage_lid_switch = true
on_lid_close = "lock"
on_power_button = "lock"

[lock]
locker_command = "otto-lock"
auto_lock_timeout = 600
```

**Machine that should never suspend (media box, always-on server with a display):**
```toml
[power_management]
manage_lid_switch = true
on_lid_close = "disable_internal_screen"
on_power_button = "ignore"
```

## Troubleshooting

**The machine suspends on lid close even with an external monitor attached.**
Check that logind is set to `HandleLidSwitch=ignore`. Otherwise it is logind
suspending, not Otto, and clamshell detection never runs.

**Closing the lid cut off my screen share.** Otto only detects an *actively
streaming* PipeWire node. If the consumer had disconnected or paused, the
session counted as unused. Check the log around the lid-close event.

**The power button does nothing.** With `on_power_button = "ignore"` that is
expected: the key goes to the focused application. Any other value requires
`HandlePowerKey=ignore` in `logind.conf`.

**The session does not lock on lid close.** Clamshell and remote sessions
deliberately stay unlocked. The session is still in use. It also needs a
working locker; see [Lock Screen](lock-screen.md).
