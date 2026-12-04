# Lid Switch & Power Management

**Status:** draft
**Related specs:** [multi-output.md](./multi-output.md), [rdp-bridge.md](./rdp-bridge.md), [screenshare.md](./screenshare.md), [lock-screen.md](./lock-screen.md), [settings-app.md](./settings-app.md)

## Summary

Otto owns the laptop lid switch: closing the lid disables the internal panel
(preserving all workspace state) and, when nothing else needs the machine
awake, suspends the system. Reopening the lid restores the panel to its exact
pre-close arrangement. systemd-logind is expected to be configured with
`HandleLidSwitch=ignore` so Otto can gate the suspend decision. How the machine
sleeps (suspend, suspend then hibernate, or hibernate) is one setting, shared
by the idle clock, the lid, the power button and the sleep buttons.

Otto also owns the idle clock: after a stretch without input it turns the
screens off, locks the session and puts the machine to sleep, each after its
own timeout, with one set of timeouts on battery and another on AC power.

## Goals

- Closing the lid on a plain laptop (no external monitor, no remote session)
  suspends the system — the machine must not keep running hot in a bag.
- Closing the lid with an external monitor connected enters clamshell mode:
  internal panel off, session keeps running on the external monitor.
- Closing the lid while a remote client is actively consuming frames (RDP
  bridge or portal screenshare) keeps the session running so the remote user
  is not cut off.
- Reopening the lid restores the internal panel with its previous position,
  primary status, workspaces, windows, and dock — no visual difference from
  before the close.
- An idle session locks, blanks its screens and goes to sleep on timeouts the
  user sets, separately for AC power and for battery, with no idle daemon.
- Plugging in or unplugging switches the set of timeouts at once, without
  restarting the idle count.

## Non-Goals

- Migrating primary-only chrome (dock, app switcher) to another output while
  the panel is suspended.
- Hybrid sleep, and a hibernate stage of the idle clock's own: hibernation is
  a Sleep mode. With `sleep = "suspend_then_hibernate"`, the suspend turns
  into hibernation after systemd-sleep's `HibernateDelaySec`, or sooner on a
  low battery; Otto sets the delay (see [Hibernate delay](#hibernate-delay))
  but systemd-sleep decides.
- Battery-level policies ("hibernate at 5 %"): UPower's `CriticalPowerAction`
  owns those.
- Idle detection beyond input and `idle-inhibit-unstable-v1`: a client that
  plays video without taking an inhibitor is not detected.
- A separate idle daemon of Otto's own (see [Rationale](#rationale)).
- Arbitrating between Otto's stages and an external daemon: whoever uses one
  sets Otto's stages to never.
- Dimming before the screens go off.

## Behavior

Configuration (`[power_management]`):

- `manage_lid_switch` (default `true`) — when `false`, Otto ignores the lid
  switch entirely and all handling is delegated to systemd-logind.
- `on_lid_close` — `"auto"` (default) or `"disable_internal_screen"`.
  Whether the suspend locks first is `lock.on_suspend`, as for every suspend
  (see [lock-screen.md](./lock-screen.md)). The value `"lock"`, which only
  ever amounted to `"auto"` with `lock.on_suspend` on, is no longer offered:
  a configuration that has it loads as exactly that, with a warning in the
  log, and it is refused over `org.otto.Settings`.
- `on_power_button` — `"lock"` (default), `"suspend"`, `"shutdown"` or
  `"ignore"`. `"suspend"` sleeps the way `sleep` says; Settings labels it
  *Sleep*.
- `sleep` — `"suspend"`, `"suspend_then_hibernate"` (default) or
  `"hibernate"`: how the computer sleeps, when idle, on lid close, from the
  power button and from the sleep buttons (see [Sleep mode](#sleep-mode)). The clients read
  it from the config files themselves.
- `hibernate_delay` — seconds a `"suspend_then_hibernate"` sleep stays
  suspended (default `7200`). Machine-wide, saved only system-wide; see
  [Hibernate delay](#hibernate-delay).
- `[power_management.ac]` and `[power_management.battery]` — the idle
  timeouts, see [Idle](#idle).

On lid close (`manage_lid_switch = true`):

1. Every internal (laptop-panel) output is suspended: its DRM surface and
   Wayland output global are torn down, but workspaces, windows, and scene
   layers are kept intact. The output's position and primary status are
   recorded.
2. If no external monitor is connected and no remote client is actively
   consuming frames — i.e. the session is out of reach — `"auto"` puts the
   machine to sleep the way `sleep` says (via logind, see
   [Sleep mode](#sleep-mode)), which locks first under `lock.on_suspend`, so
   the machine wakes to the lock screen. Otherwise the system keeps running,
   and does not lock: a clamshell or remote session is still in use.
3. In `"disable_internal_screen"` mode the system never suspends and never
   locks; the panel only turns off, and comes back when the lid opens.

"Remote client actively consuming frames" means: at least one portal
screenshare session exists, or at least one virtual output's PipeWire stream
is in `Streaming` state (a consumer such as the RDP bridge is linked and
pulling frames). A stream that is merely created but `Paused` (no consumer)
does not block suspend.

On lid open:

1. The internal panel is reconnected as a new DRM surface/output.
2. If the connector was previously suspended, its recorded position and
   primary status are restored — it must NOT be auto-placed after outputs
   (e.g. virtual outputs) that kept running while it was suspended, and it
   must reclaim primary if it was primary before, so the dock and window
   positions return exactly to their pre-close state.
3. If the recorded position now overlaps another output, it falls back to
   auto-placement (outputs never overlap).

The lock and suspend decisions are edge-triggered on the panel teardown: a repeated
power-state evaluation with the lid still closed (e.g. wake with the lid
shut) does not immediately re-suspend.

On power button press:

- With `on_power_button = "ignore"` Otto does not touch the key: it goes
  through the normal keyboard path and is delivered to the focused client as
  `XF86PowerOff`, leaving the policy to systemd-logind's `HandlePowerKey`.
- Otherwise — including the `"lock"` default — the key is intercepted from its
  raw keycode (evdev `KEY_POWER`),
  before lock-screen / greeter / exclusive-layer keyboard grabs, so it works
  from a locked session or a fullscreen client — the same treatment VT
  switching and Ctrl+Alt+Escape get. The key is then not delivered to any
  client.
- `"lock"` takes the same path as the `LockSession` action: it launches the
  configured locker (no-op if the session is already locked).
- `"suspend"` sleeps the way `sleep` says and `"shutdown"` powers off, both
  through logind (`otto_kit::power`), non-interactively, on a thread of their
  own.

## Sleep mode

`sleep` is how the computer sleeps, wherever the sleep comes from. Each value
is one logind call on `org.freedesktop.login1.Manager`:

| `sleep` | logind | |
|---|---|---|
| `"suspend"` | `Suspend` | Suspend to RAM. |
| `"suspend_then_hibernate"` | `SuspendThenHibernate` | Suspend, then hibernate after `HibernateDelaySec` (see [Hibernate delay](#hibernate-delay)), or sooner on low battery. |
| `"hibernate"` | `Hibernate` | Write memory to swap and power off. |

The verb mapping lives in one place, `otto_kit::power`; the compositor maps
its `SleepAction` to `otto_kit::power::PowerAction` and calls
`otto_kit::power::sleep_unattended` for the idle clock, the lid and the power
button.

Capability decides what actually happens. logind is asked `CanHibernate` and
`CanSuspendThenHibernate` once per process, off the compositor's event loop
and off the clients' draw threads:

- Idle, lid close and power button (nobody at the keyboard): the preferred way is
  taken only when logind answers `yes`. Anything else (`challenge`, `no`,
  `na`, no answer) falls back to a plain suspend, with an `info` log line:
  an unanswered polkit prompt would leave the machine awake in a bag. The call
  is non-interactive.
- Sleep buttons (someone is there): `yes` and `challenge` both count, since
  polkit can ask them. Otherwise the button suspends.
- Settings: the compositor lists the ways logind says no to (neither `yes` nor
  `challenge`) in the setting's `unavailable_choices`, so the menu does not
  offer them and a write of one is refused. The default,
  `"suspend_then_hibernate"`, is the exception: it is a suspend on a machine
  that cannot hibernate, so a write of it (a system-wide save carrying the
  value in force) is accepted, and Settings shows the row as *Suspend* with a
  note that the computer can't hibernate.

logind emits `PrepareForSleep` for every one of these, so locking on sleep
(`lock.on_suspend`) holds the same way for all three.

### Hibernate delay

`power_management.hibernate_delay` is systemd-sleep's `HibernateDelaySec`:
logind's `SuspendThenHibernate` reads it, for every user of the machine. So it
is a system-only setting (`Scope::System`): `SetSystem` writes it, through
`otto-system-config` behind polkit's `org.otto.settings.system`
(`auth_admin_keep`), which also writes `/etc/systemd/sleep.conf.d/50-otto.conf`
with `[Sleep]` / `HibernateDelaySec=<n>s`, atomically and mode 0644, creating
the directory 0755. Removing the setting removes the drop-in. A drop-in is
read after `sleep.conf`, so it wins over a delay set there; a later-named
drop-in of someone else's still wins over Otto's.

The value the schema serves is the one in force, read back from systemd's
files rather than Otto's: the first `sleep.conf` of `/etc/systemd`,
`/run/systemd`, `/usr/local/lib/systemd` and `/usr/lib/systemd`, then every
`sleep.conf.d/*.conf` in those directories in name order, a name in a more
important directory hiding the same name in a less important one; the last
assignment wins and an empty one unsets it. The compositor reads them once at
start, off its event loop, and again after a `SetSystem` that carries the
setting. When no file sets the delay, the configuration's value (`7200` by
default) is served.

## Idle

Configuration, in seconds; `0` is never, and any other value below `30` is
read as `30`:

```toml
[power_management.battery]
screen_off = 300
lock = 300
sleep = 900

[power_management.ac]
screen_off = 600
lock = 600
sleep = 0
```

The session locks when the screens go off, and only on battery does the
machine sleep on its own. A key left out of a table takes the default above. The `ac` table applies on
AC power, on a machine with no battery, and whenever the power source cannot
be told; `battery` applies when UPower reports `OnBattery`.

### The idle clock

- The session is idle from the last keyboard, pointer, touch, tablet, switch or
  gesture input, whatever the compositor goes on to do with it. Every stage
  measures from that one moment.
- A client holding an `idle-inhibit-unstable-v1` inhibitor holds off every
  stage and restarts the clock, so the countdown runs from when it lets go.
  Inhibitors count only while their surface is alive and on screen (see
  [lock-screen.md](./lock-screen.md)).
- Each stage fires once per idle stretch, at its timeout, in the order its
  timeout falls. Input starts a new stretch.
- Waking from sleep starts a new stretch: the machine does not lock, blank or
  sleep again the moment it wakes.
- While Otto's session is not the active one (another VT, another user's
  session), the clock is stopped: no input can reach it, and a machine in use
  elsewhere must not be put to sleep from here. Becoming active again starts a
  new stretch.
- Plugging in or unplugging switches to the other table at once without
  restarting the clock: a stage whose new timeout has already passed fires
  right away, unless it fired already in this stretch. Changing a timeout in
  the configuration or in Settings re-arms the stages and does restart the
  clock, so a value the user just shortened runs from the change.
- The idle clock keeps no state that wakes the CPU more than once per stage:
  between stages nothing runs.

### The stages

- **lock** launches the locker, the same path as the `lock` action (see
  [lock-screen.md](./lock-screen.md)). Off in login mode: the greeter is the
  screen.
- **screen_off** powers every display off. Outputs stay advertised to clients
  with their modes, positions and workspaces; nothing is torn down, and no
  frame is drawn while they are off. The first input after it powers them back
  on, and is delivered like any other input, as other compositors (niri,
  GNOME) deliver it. It is held off, and tried again a minute later, while the
  screen is being captured (a portal screenshare, a remote client consuming a
  virtual output, a pending screencopy): a dark display would freeze it. An
  internal panel already off because the lid is closed stays off. Nested
  backends (winit, x11) have no displays of their own, and the stage does
  nothing there.
- **sleep** sleeps the way `sleep` says (see [Sleep mode](#sleep-mode)), the
  same call as lid close, through `otto_kit::power` on a thread of its own:
  unattended, so a hibernate logind does not allow without a password falls
  back to a suspend. It does not fire while a remote client is consuming
  frames (the same rule as lid close, below), nor in login mode, where
  logind's own idle policy applies. A refused call is logged and the stage
  does nothing more for this stretch.
- Lock before sleep still follows `lock.on_suspend` (see
  [lock-screen.md](./lock-screen.md)), so an idle sleep wakes to the lock
  screen without a separate lock timeout.

### Migration

`lock.auto_lock_timeout`, the single idle timeout Otto had before, is no
longer documented or offered in Settings. A configuration that still sets it
to a non-zero value, and sets no `lock` of its own in either table (one
other than never or that table's default), has it used as `lock` in both, with a warning in the log naming the new keys.

## Protocols

Other tools take part through two protocols. Neither is offered to sandboxed
clients.

- **`ext-idle-notify-v1`** (v2). A notification is `idled` after its timeout
  without input and `resumed` on the next input, counting from the same input
  events as the idle clock. Inhibitors hold notifications off by the same rule
  as the idle stages (alive and on screen); `get_input_idle_notification`
  ignores them, as the protocol says. The protocol's timeouts are the client's
  and know nothing of power sources.
- **`wlr-output-power-management-v1`** (v1), behaving as wlroots (sway) does.
  `set_mode(off)` powers that display off like the `screen_off` stage, and it
  stays off until it is set `on` again — by a client, or by the command below
  — including after the client that turned it off has gone; input does not
  wake it. A display is lit only when neither that nor the `screen_off` stage
  holds it off, and its control receives `mode` with the result, at creation
  and on each change. One control per display at a time: a second one
  `failed`s while the first lives. A control also `failed`s when its output is
  gone, is virtual, or the backend has no displays of its own (winit, x11,
  headless). A display plugged in while the `screen_off` stage holds is dark
  too.
- **`output <name>|* power on|off|toggle`** (and sway's older `dpms`), through
  `otto-msg` and `org.otto.Shell.RunCommand`: sway's command, the same request
  as a client's `set_mode`, and the way back for a display a tool left off. It
  fails, saying so, where no display matches or none can be powered.

## Sleep buttons

The login screen and the lock screen have a sleep button among their power
buttons, and the bar's Otto menu has *Sleep*, *Restart…* and *Shut Down…*
above *Log Out*. All of them ask logind (`org.freedesktop.login1.Manager`)
through `otto_kit::power`, interactively, so polkit decides and may ask.

- The sleep button sleeps the way `sleep` says. Holding Cmd (the Logo
  modifier) swaps it, in place, to the other way: its glyph on the login and
  lock screens, its label and action in the Otto menu. Letting go swaps it
  back. A menu sizes itself for both labels, so it does not change width.
- The other way is *Hibernate* (hibernate now) when `sleep` is `"suspend"` or
  `"suspend_then_hibernate"`, and a plain suspend when `sleep` is
  `"hibernate"`. A suspend and a suspend-then-hibernate are both labelled
  *Sleep* and drawn with the suspend glyph: until the delay runs out, one is
  the other. A refusal or failure of a suspend-then-hibernate is worded as a
  suspend's.
- Hibernate is offered only when logind's `CanHibernate` answers `yes` or
  `challenge`, and suspend-then-hibernate only when `CanSuspendThenHibernate`
  does. A preference the machine cannot take is a suspend; with no hibernate
  at all, Cmd changes nothing. The answers are asked once per process, off the
  draw thread; until they arrive the button suspends.
- The config is read system first (`/etc/otto/config.toml`), then the user's,
  which wins. The greeter runs as the greeter user, so it follows only the
  system file. The bar reads it again each time the Otto menu opens; the lock
  screen when it starts.
- *Sleep* in the Otto menu acts at once. *Restart…* and *Shut Down…* ask first
  through otto-islands' system dialog, the way *Log Out* does, and go ahead
  unasked only when nobody serves `org.otto.Dialog1`. They do not close the
  applications first: anything unsaved is lost, and the question says so.

## Constraints & Edge Cases

- Sleeping is delegated to logind (`otto_kit::power`); Otto does not
  freeze itself. On resume the session pause/activate path revalidates DRM
  state.
- Locking is launching the locker, which then asks for the lock; the suspend
  is held on logind's delay inhibitor until the blank is on screen, for at
  most a few seconds. A locker that fails to come up leaves the session
  unlocked, as everywhere else.
- The saved suspend record is keyed by connector name and consumed on
  reconnect; a real disconnect (`unmap_output`) discards it.
- While the panel is suspended, another output (often a virtual one) becomes
  primary and the flattened model follows it; primary-only chrome does not
  migrate (see Non-Goals) and simply reappears with the panel.
- systemd-logind must be configured with `HandleLidSwitch=ignore` (and
  variants); otherwise logind suspends unconditionally before Otto can gate
  the decision. The same applies to `HandlePowerKey`, which must be `ignore`
  for the default `on_power_button = "lock"` to be reached — otherwise logind
  powers the machine off first.

## Rationale

- Otto gates suspend (GNOME/KWin model) instead of logind, because the
  compositor is the only component that knows whether a virtual output is
  being consumed remotely — the primary use case for keeping a closed laptop
  awake.
- Suspend-on-lid-close is the default because leaving the machine running in
  a closed bag is a thermal hazard; remote workflows that need the machine
  awake keep it awake automatically (active client) or explicitly
  (`disable_internal_screen`).
- The idle clock lives in the compositor rather than in an idle daemon: the
  compositor already sees every input event and every inhibitor, and only it
  can switch timeouts on a power change without restarting the count (an
  external daemon has to be re-armed, which resets it).
- Locking stays off by default, as it was; screen-off is on everywhere, and
  sleep on battery only, so an unattended laptop does not drain flat.
- Idle sleep follows Sleep mode, like the lid and the power button, so there
  is one answer to "how does this machine sleep". A separate hibernate stage
  could never fire after the sleep stage (the idle clock stops while the
  machine sleeps), so hibernating later is Sleep mode's *Suspend, then
  hibernate* instead.
- Idle sleep uses the same notion of "a remote client is consuming frames"
  as lid close, so a session being watched remotely never sleeps on a timer.
- The timer stays in the compositor rather than in an `otto-idle` daemon of
  its own, or in a component that already runs (otto-bar, otto-islands). The
  compositor has to hold input, inhibitors, the screens and the remote-session
  state anyway; a daemon would only hold the timeouts, and would have to learn
  everything else over IPC. It would also lose the unbroken count across a
  power change: an `ext-idle-notify-v1` notification counts from when it is
  made, so a daemon switching tables restarts the count. And policy that
  stops when the bar is restarted or not running is not policy. The two
  protocols are the seam for whoever wants a different daemon.

## Open Questions

- Should an *expected* remote session (RDP bridge running but no client
  connected yet) block suspend, so one can close the lid first and connect
  later? Today it does not — use `disable_internal_screen` for that.
