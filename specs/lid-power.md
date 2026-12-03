# Lid Switch & Power Management

**Status:** draft
**Related specs:** [multi-output.md](./multi-output.md), [rdp-bridge.md](./rdp-bridge.md), [screenshare.md](./screenshare.md)

## Summary

Otto owns the laptop lid switch: closing the lid disables the internal panel
(preserving all workspace state) and, when nothing else needs the machine
awake, suspends the system. Reopening the lid restores the panel to its exact
pre-close arrangement. systemd-logind is expected to be configured with
`HandleLidSwitch=ignore` so Otto can gate the suspend decision. How the machine
sleeps (suspend, suspend then hibernate, or hibernate) is one setting, shared
by the lid, the power button and the sleep buttons.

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

## Non-Goals

- Idle-timeout suspend / DPMS blanking (not implemented).
- Migrating primary-only chrome (dock, app switcher) to another output while
  the panel is suspended.
- Hybrid sleep, or battery-level policies of Otto's own. With
  `sleep = "suspend_then_hibernate"`, when the suspend turns into hibernation
  is systemd-sleep's call (`HibernateDelaySec`, and the battery level).

## Behavior

Configuration (`[power_management]`):

- `manage_lid_switch` (default `true`) — when `false`, Otto ignores the lid
  switch entirely and all handling is delegated to systemd-logind.
- `on_lid_close` — `"auto"` (default), `"lock"` or `"disable_internal_screen"`.
  `"lock"` is `"auto"` plus a session lock, the same lock
  `on_power_button = "lock"` performs.
- `on_power_button` — `"lock"` (default), `"suspend"`, `"shutdown"` or
  `"ignore"`. `"suspend"` sleeps the way `sleep` says; Settings labels it
  *Sleep*.
- `sleep` — `"suspend"` (default), `"suspend_then_hibernate"` or
  `"hibernate"`: how the computer sleeps, on lid close, from the power button
  and from the sleep buttons (see [Sleep mode](#sleep-mode)). The clients read
  it from the config files themselves.

On lid close (`manage_lid_switch = true`):

1. Every internal (laptop-panel) output is suspended: its DRM surface and
   Wayland output global are torn down, but workspaces, windows, and scene
   layers are kept intact. The output's position and primary status are
   recorded.
2. If no external monitor is connected and no remote client is actively
   consuming frames — i.e. the session is out of reach — Otto acts on the
   close: in `"lock"` mode it launches the locker first, and both `"auto"` and
   `"lock"` then put the machine to sleep the way `sleep` says (via logind,
   see [Sleep mode](#sleep-mode)), so the machine wakes to the lock screen. Otherwise the system keeps running, and does not lock: a
   clamshell or remote session is still in use.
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
| `"suspend_then_hibernate"` | `SuspendThenHibernate` | Suspend, then hibernate after `HibernateDelaySec` (`systemd-sleep.conf`), or sooner on low battery. |
| `"hibernate"` | `Hibernate` | Write memory to swap and power off. |

The verb mapping lives in one place, `otto_kit::power`; the compositor maps
its `SleepAction` to `otto_kit::power::PowerAction` and calls
`otto_kit::power::sleep_unattended` for the lid and the power button.

Capability decides what actually happens. logind is asked `CanHibernate` and
`CanSuspendThenHibernate` once per process, off the compositor's event loop
and off the clients' draw threads:

- Lid close and power button (nobody at the keyboard): the preferred way is
  taken only when logind answers `yes`. Anything else (`challenge`, `no`,
  `na`, no answer) falls back to a plain suspend, with an `info` log line:
  an unanswered polkit prompt would leave the machine awake in a bag. The call
  is non-interactive.
- Sleep buttons (someone is there): `yes` and `challenge` both count, since
  polkit can ask them. Otherwise the button suspends.
- Settings: the compositor lists the ways logind says no to (neither `yes` nor
  `challenge`) in the setting's `unavailable_choices`, so the menu does not
  offer them and a write of one is refused.

logind emits `PrepareForSleep` for every one of these, so locking on sleep
(`lock.on_suspend`, `on_lid_close = "lock"`) holds the same way for all three.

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
- Locking is launching the locker, which then asks for the lock — so in
  `"lock"` mode the suspend request may go out before the lock is confirmed. That is harmless: the panel is already torn down, and the lock
  raises the blank on the output that comes back on lid open. A locker that
  fails to come up leaves the session unlocked, as everywhere else.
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

## Open Questions

- Should an *expected* remote session (RDP bridge running but no client
  connected yet) block suspend, so one can close the lid first and connect
  later? Today it does not — use `disable_internal_screen` for that.
