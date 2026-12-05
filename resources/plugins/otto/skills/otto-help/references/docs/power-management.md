# Power Management

Otto handles the laptop lid switch, the hardware power button and what happens
when you leave the computer alone, rather than leaving them to systemd-logind
or an idle daemon. This lets it make smarter decisions — it knows whether you
have an external monitor attached, whether someone is watching a remote
session, and whether you are plugged in.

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
| `"auto"` | Turn off the internal panel, then sleep the way [Sleep mode](#sleep-and-hibernate) says **unless** the session is still in use. Shown as **Sleep** in Settings |
| `"disable_internal_screen"` | Turn off the internal panel and keep running. Never sleep, never lock. Shown as **Keep running** |

Whether the machine wakes to the lock screen is `[lock] on_suspend` (on by
default): every sleep locks first, the lid's included. The old value
`"lock"` is still read, as `"auto"` with `on_suspend = true`, which is what
it always did; Otto logs a reminder to change it.

### What "still in use" means

With `"auto"`, Otto does **not** sleep when either is true:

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
sleep comes from: being left [idle](#idle), closing the lid, the power button
set to sleep, and the sleep buttons.

| Sleep mode | `sleep =` | What happens |
|---|---|---|
| **Suspend** | `"suspend"` | Memory stays powered. Waking is instant, but the battery keeps draining. |
| **Suspend, then hibernate** (the default) | `"suspend_then_hibernate"` | Suspends, then hibernates after a while (see below), or sooner when the battery runs low. A laptop left closed for a day still has its battery. |
| **Hibernate** | `"hibernate"` | Writes memory to disk and powers off. Waking takes longer. |

```toml
[power_management]
sleep = "suspend"
```

With **Suspend, then hibernate** picked, a **Hibernate after** slider appears
under it, from 10 minutes to 12 hours. It is systemd's `HibernateDelaySec`,
which logind reads for the whole computer, so it is saved for everyone and
asks for an administrator's password. Otto writes it to
`/etc/systemd/sleep.conf.d/50-otto.conf`, which wins over a delay set in
`/etc/systemd/sleep.conf`, and the slider shows whatever systemd's files say,
whoever set it. In the file it is:

```toml
[power_management]
hibernate_delay = 7200   # seconds; only saved system-wide
```

Hold **Cmd** and a sleep button hibernates straight away: on the login and
lock screens its glyph changes, and in the Otto menu **Sleep** becomes
**Hibernate**. Let go and it changes back. With **Hibernate** picked, Cmd
suspends instead.

Hibernating needs swap at least as large as your memory and a resume device
the kernel knows about. When logind says the machine cannot hibernate (or
suspend then hibernate), Settings doesn't offer that choice, the sleep buttons
suspend, and Cmd does nothing. On such a machine the default suspends, and
**Sleep mode** reads **Suspend** with a note that the computer can't
hibernate. Closing the lid and the power button are
stricter: they hibernate only when logind allows it without asking for a
password, since nobody is there to type one, and suspend otherwise. The login
screen reads only `/etc/otto/config.toml`, so set it there too if you want it
before logging in.

## Idle

When you stop using the computer, Otto can turn the screens off, lock it and
put it to sleep, each after its own number of seconds. There is one set of
timeouts for when you are on battery and another for when you are plugged in:

```toml
[power_management.battery]
screen_off = 300   # seconds; 0 is never
lock = 300
sleep = 900

[power_management.ac]
screen_off = 600
lock = 600
sleep = 0
```

These are the defaults: the screens go off and the session locks after 5
minutes on battery and 10 plugged in, and on battery the computer sleeps after
15 minutes. Plugged in, it never sleeps on its own. A sleep also wakes to the
lock screen (`[lock] on_suspend`). Any value other than `0` that is below 30
seconds is read as 30.

The same settings are at the top of **Settings › Power**, in the *On battery*
and *Plugged in* groups.

### How the count works

- Any keyboard, pointer, touch or tablet input starts the count again, and
  every stage can fire again after it.
- An app that asks not to be interrupted (a video player while it plays, a
  presentation) holds every stage off and restarts the count when it stops.
  See [Lock Screen](lock-screen.md#idle-inhibitors) for which ones count.
- Plugging in or unplugging switches to the other set straight away, *without*
  restarting the count: if you have been away 20 minutes and unplug, a
  15-minute battery sleep happens right away.
- Coming back from sleep starts a new count, with the screens on.

### The stages

| Stage | What happens |
|-------|--------------|
| `screen_off` | Powers every display off. Windows, workspaces and monitor arrangement stay exactly as they are. Any key, click, touch or pointer motion turns them back on. |
| `lock` | Launches the locker, as the lock shortcut does |
| `sleep` | Sleeps the way [Sleep mode](#sleep-and-hibernate) says, through logind |

Sleep waits while someone is watching remotely (a screen share or a connected
[remote desktop](remote-desktop.md) client), the same rule as closing the lid.
Like the lid, it hibernates only when logind allows it without a password, and
suspends otherwise. To hibernate a while after an idle sleep, pick **Suspend,
then hibernate**.

Which set applies comes from UPower. Without UPower running, Otto uses the
plugged-in set. Under `--winit` or `--x11`, `screen_off` does nothing: the
host owns the screens.

`[lock] auto_lock_timeout`, the single timeout Otto had before, is still read
as `lock` for both sets while neither sets a `lock` of its own (one other than
`0` or the default). Otto logs a reminder to move it.

## What is not implemented

- **Dimming** before the screens go off.
- **Hybrid sleep.**
- **Battery-level policies**: no "suspend at 5%". UPower's
  `CriticalPowerAction` handles a nearly flat battery.
- **Moving the dock and top bar to the external monitor** while the internal
  panel is off in clamshell mode. They stay assigned to the primary monitor.

For the missing pieces, `systemd-logind` still works alongside Otto.

## Using your own idle daemon

Otto serves the two protocols idle tools rely on:

- `ext-idle-notify-v1` tells `swayidle`, `hypridle` and the like when you have
  been away for the time they asked about, and when you are back. Apps that
  hold the screen awake hold these off too.
- `wlr-output-power-management-v1` lets `wlopm` (and a daemon's commands)
  turn displays off and on.

To hand idle over to such a daemon, set Otto's own stages to `0` so the two do
not race, for example:

```toml
[power_management.ac]
lock = 0
screen_off = 0
sleep = 0

[power_management.battery]
lock = 0
screen_off = 0
sleep = 0
```

```sh
swayidle -w \
  timeout 300 'otto-lock' \
  timeout 600 "wlopm --off '*'" resume "wlopm --on '*'" \
  before-sleep 'otto-lock'
```

These behave as in sway. A display a tool turns off stays off until something
turns it back on, even after the tool has exited: unlike Otto's own
`screen_off`, a keypress does not wake it. If it is left dark, turn it back on
with sway's command, from a terminal on another display, over SSH, or bound to
a key:

```sh
otto-msg 'output * power on'      # or: output eDP-1 power off|on|toggle
```

One tool at a time controls a display. Only real displays can be switched;
under `--winit` or `--x11` the request fails. Sandboxed (Flatpak) apps are
offered neither protocol.

## A couple of recipes

**Laptop that sleeps and wakes locked:**
```toml
[power_management]
manage_lid_switch = true
on_lid_close = "auto"
on_power_button = "lock"

[power_management.battery]
lock = 300
sleep = 900

[lock]
locker_command = "otto-lock"
on_suspend = true   # the default: every sleep locks first
```

**Machine that should never sleep (media box, always-on server with a display):**
```toml
[power_management]
manage_lid_switch = true
on_lid_close = "disable_internal_screen"
on_power_button = "ignore"

[power_management.ac]
sleep = 0

[power_management.battery]
sleep = 0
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
