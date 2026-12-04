# Lock Screen

Locking hides your session behind an opaque surface on every monitor and routes
all input to the locker. Everything underneath is untouched and comes back
exactly as you left it: windows, workspaces, focus, running programs.

![The Otto lock screen](images/lock-screen.jpg)

The clock and date sit top left, the panel is centred, and sleep, restart and
power sit bottom right (hold Cmd and sleep hibernates instead; see
[Power Management](power-management.md#sleep-and-hibernate)). The panel carries the account's avatar (or its initials
when there is no avatar file), the account name, and the password field.

## Otto-lock

Otto uses `ext-session-lock-v1`, the Wayland protocol designed for this. Its
key guarantee: if the locker crashes, the screen **stays blank** rather than
revealing what was behind it.

Otto ships `otto-lock` as the default locker, and any `ext-session-lock-v1`
client can be configured in its place. Otto starts the locker itself, and only
the locker it started is allowed to lock the screen. Whatever holds the lock
screen is what you type your password into, so no other program, an app you
installed or a script, can put up a lock screen of its own.

## Setup

### 1. Install the PAM service

`otto-lock` authenticates through PAM using a dedicated service. **The service
file must exist**, otherwise PAM falls through to `other`, which denies
everything.

Arch and Fedora packages install it for you. On Debian and Ubuntu, copy it
yourself:

```sh
sudo cp /usr/share/doc/otto/otto-lock.pam.example /etc/pam.d/otto-lock
```

Then edit it: the shipped file is written for distributions with a `system-auth`
stack (Arch, Fedora, openSUSE). On Debian and Ubuntu, replace `system-auth` with
`common-auth` and `common-account`:

```
auth      sufficient pam_fprintd.so
auth      include    common-auth
account   include    common-account
```

`otto-lock` does notice a missing service file and falls back to `system-auth`,
then `login`. But the fallback is not the configuration anyone reviewed, so
install the file properly.

### 2. Bind the lock action

`Ctrl+Alt+Escape` locks the session. It is handled ahead of the config from the
raw hardware key code, so it works whatever your layout is and whatever holds
the keyboard.

A lock shortcut you bind yourself works even while an app is holding the
keyboard shortcuts for itself, the way a virtual machine or a remote desktop
viewer does. Otto's other shortcuts go to that app; locking and VT switching
never do.

You can bind it elsewhere too:

```toml
[keyboard_shortcuts]
"Logo+L" = "LockSession"
```

### 3. Optionally, choose a different locker

```toml
[lock]
locker_command = "otto-lock"
locker_args = []
```

Any `ext-session-lock-v1` locker fits here: `swaylock`, `hyprlock`, `gtklock`.
Give the program alone, without spaces; its options go in `locker_args`.

Otto hands the locker its own connection (`WAYLAND_SOCKET`) rather than the
session's display. Lockers built on `libwayland` or `wayland-rs` pick that up
without being told.

You can also change the locker and its options in **Settings › Lock &
Login**, and locking when the computer sleeps (**Lock when sleeping**) and the
idle lock timeouts in **Settings › Power**. They are your own settings and save without a password. An
administrator can set them for everyone, or lock them, in
`/etc/otto/config.toml`; see [System-wide settings](system-settings.md).

## Using it

The `otto-lock` panel is a frosted card with your avatar, a password field, and
a fingerprint mark when a fingerprint reader is configured. It shows a clock,
which keeps time however long you are away.

Type your password and press Enter, or touch the reader.

A refused attempt returns you to the field with the error shown and offers
another try. The delay between attempts comes from PAM's own rate limiting, not
from the locker.

The lock screen picks up your Otto configuration, including your own user
config, so it matches the session's theme.

## Fingerprint unlock

The shipped PAM file lists `pam_fprintd` explicitly:

```
auth sufficient pam_fprintd.so
```

It has to be listed explicitly because a distribution's `system-auth` usually
does not include it. A reader configured for `sudo` or polkit is configured in
*those* services, not in the shared stack.

`sufficient` means a recognised finger is enough, and anything else falls
through to the password prompt below. The module holds the conversation open
until it times out, and anything you type meanwhile waits for the prompt that
follows, which is what the panel's "Enter Password" button is for.

Enroll fingers with `fprintd-enroll` first. On a machine with no reader, delete
the line.

## Automatic locking

Locking after a while without input is one of the idle timeouts in
[Power Management](power-management.md#idle), set separately for when the
computer is plugged in and when it runs on battery:

```toml
[power_management.ac]
lock = 600   # seconds; 0 never auto-locks

[power_management.battery]
lock = 300
```

These are the defaults: the session locks as the screens go off, after 10
minutes plugged in and 5 on battery.

Or pick them under **Settings › Power**. The countdown measures the absence of
keyboard, pointer, touch and tablet input. Any input event resets it,
regardless of what the compositor does with it afterwards.

`[lock] auto_lock_timeout`, the setting Otto used before, still works while
neither table sets a `lock` of its own (one other than `0` or the default),
and logs a reminder to move it.

### Idle inhibitors

A client holding an `idle-inhibit-unstable-v1` inhibitor (a video player during
playback, a presentation tool) holds auto-lock off, along with every other idle
stage, and **restarts** the
countdown when it releases the inhibitor. So the timer runs from when the video
stops, not from your last keypress.

Otto only honours an inhibitor while its surface is on screen: a window that is
not minimized, on the workspace its monitor is showing, or a panel (a layer
surface) that is mapped. A surface with no window at all, or a window on
another workspace, does not count. The protocol leaves that judgment to the
compositor precisely because clients forget to drop inhibitors, and one stale
or invisible inhibitor would otherwise disable locking for the whole session.

The check runs when a stage falls due, so an inhibitor released just after
that can delay the lock by up to one further timeout.

## What still works while locked

| | |
|---|---|
| `Ctrl+Alt+F1`…`F12` | VT switching; always available |
| `Ctrl+Alt+Escape` | Lock (already locked, so a no-op) |
| Power button | Runs your `on_power_button` action |
| Everything else | Nothing. The locker owns the keyboard; all configured shortcuts are inactive. |

Multiple monitors are all covered, including ones plugged in, unplugged, or
mode-changed while locked.

The screen goes blank the moment you lock, before the locker has even
started, so nothing of your desktop stays visible while it comes up.

If the locker crashes, Otto restarts it, rate-limited, so a crash is
recoverable without a VT switch, and the screen never uncovers in the meantime.
The same goes for a locker that fails to start: the screen stays blank and Otto
keeps trying.

## Locking from a script

Ask logind, and Otto starts your configured locker:

```sh
loginctl lock-session
```

That is the same thing the shortcut, the lid and the auto-lock timer do. A
suspend hook or an external idle daemon (`swayidle`) should run
`loginctl lock-session` too.

Starting a locker yourself, `otto-lock` or `swaylock` from a terminal or a
script, no longer locks the screen: Otto only accepts the lock from the locker
it started, and refuses the request (the log says "session lock requested by a
client Otto did not start as its locker"). To use a different locker, set it
as `locker_command`.

## Locking on suspend

Every suspend locks first, so the machine wakes to the lock screen: the power
menu, the power button, closing the lid and `systemctl suspend` alike. Otto
asks logind to wait for it (a "delay" inhibitor, listed by
`systemd-inhibit --list` as "Otto: lock before sleep"), so the machine goes to
sleep only once the screen is blank, or after four seconds at most.

This is on by default, as **Lock when sleeping** in **Settings › Power**. To
wake to your desktop instead, set:

```toml
[lock]
on_suspend = false
```

## Locking and the lid

Closing the lid suspends, and `on_suspend` decides whether that suspend
locks first, as for any other. Clamshell and remote sessions deliberately stay
unlocked — the machine does not suspend, and the session is still in use. The
old `on_lid_close = "lock"` is read as `on_suspend = true`. See
[Power Management](power-management.md).

## Troubleshooting

**The screen goes blank when I press `Ctrl+Alt+Escape`, but the password panel
never appears.** The locker failed to launch. Otto keeps the screen blank and
keeps retrying every few seconds. Switch VT with `Ctrl+Alt+F2`, log in, and
check Otto's log for why: "Failed to start the locker" is logged once per
lock, with the reason. Check that `otto-lock` is installed, or that your
`locker_command` names a program that exists. Running the locker by hand from a
terminal will not lock (see
[Locking from a script](#locking-from-a-script)), but it does show whether the
program starts at all.

**My password is rejected even though it is correct.** The PAM service file is
missing or wrong. Check `/etc/pam.d/otto-lock` exists and uses the right stack
for your distribution (`system-auth` vs `common-auth`). The log says which
fallback the locker resorted to.

**The screen is blank but there is no password panel.** The locker died, or is
failing to start. Otto keeps the screen blank and starts a new locker every few
seconds; the panel normally comes back on its own. If it does not, switch VT
with `Ctrl+Alt+F2`, log in, and check the logs.

**The fingerprint reader is not offered.** Confirm `pam_fprintd.so` is in
`/etc/pam.d/otto-lock` and that you have enrolled a finger
(`fprintd-list $USER`).

**The session never auto-locks.** Check `lock` under `[power_management.ac]`
and `[power_management.battery]`: `0` means never. If it is set and still does
not fire, a client is probably holding
an idle inhibitor; check for a paused-but-not-closed video.

## See also

- [Login Greeter](login-greeter.md): the same panel, for logging *in*
- [Power Management](power-management.md): locking on lid close and power button
