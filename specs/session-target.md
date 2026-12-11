# Session Target (systemd user session)

**Status:** draft
**Related specs:** [login-mode.md](./login-mode.md), [audio-routing.md](./audio-routing.md)

## Summary

When Otto runs as the user's session, it starts the systemd user units that
belong to a graphical session (the Mixer's routing service, the agent
service, portals) and stops them when it exits. It does so through a target
of its own, `otto-session.target`, which binds `graphical-session.target`,
the way systemd.special(7) asks a desktop to.

## Goals

- A user unit `WantedBy=graphical-session.target` starts at every Otto login
  with no flag, config or script.
- A user unit `WantedBy=otto-session.target` starts at every Otto login and
  in no other desktop's session. Otto's own session services (the Mixer's
  routing service) are of this kind, and packages turn them on with a link
  in `/usr/lib/systemd/user/otto-session.target.wants/`.
- A unit started this way sees the session's environment: `WAYLAND_DISPLAY`,
  `DISPLAY` when XWayland runs, `XDG_CURRENT_DESKTOP`, `XDG_SESSION_TYPE`.
- A clean exit of Otto stops the units that are `PartOf=graphical-session.target`
  or `PartOf=otto-session.target`.
- A nested Otto (winit, X11, headless) and the greeter host never start or
  stop them.

## Non-Goals

- Running Otto itself as a systemd unit. A user who does so still can, with
  `Type=notify` and `--systemd-notify`; nothing here requires it.
- Supervising the session's units: systemd restarts them as their units say.

## Behavior

- Packages install `otto-session.target` as a user unit. It
  `BindsTo=graphical-session.target`, `Wants=graphical-session-pre.target`
  and is ordered `After=graphical-session-pre.target`.
- On the backend that drives the hardware (udev), outside login mode, Otto:
  1. hands `WAYLAND_DISPLAY`, `XDG_SESSION_CLASS`, `XDG_CURRENT_DESKTOP`,
     `XDG_SESSION_TYPE`, the locale and Otto's own toolkit variables to the
     user manager and to the D-Bus activation environment, before any
     autostart entry runs;
  2. once XWayland's display is known, hands `DISPLAY` over the same way;
  3. starts `otto-session.target`, which starts `graphical-session.target`
     and the units it wants.
- Starting the target never blocks the compositor: it is queued on the user
  manager from a helper thread, and a failure (no user manager, no session
  bus) is logged and changes nothing else.
- When Otto leaves its main loop, it stops `otto-session.target`, waiting at
  most two seconds for the manager to take the request.
  The units `PartOf=otto-session.target` stop with it;
  `graphical-session.target` then stops for want of anything needing it, and
  the units `PartOf=` it stop too.
- `systemd_notify = true` (or `--systemd-notify`, or
  `OTTO_SYSTEMD_NOTIFY=1`) sends `READY=1` once the Wayland socket listens,
  for a `Type=notify` unit that runs Otto. It does not affect the target.
- Nested backends export nothing to the user manager and start nothing.
- In login mode (`--login`) the environment is exported as for a session,
  but no target is started: the greeter user has no graphical session.

## Constraints & Edge Cases

- `graphical-session.target` has `RefuseManualStart=yes`: it can only be
  started as a dependency, which is why Otto starts a target that binds it.
- If Otto crashes, the target stays active until the user manager stops (the
  last session of the user ends) or the next Otto start; the units keep the
  environment of the crashed session until then.
- Another desktop session of the same user on the same manager shares
  `graphical-session.target`; stopping Otto's target stops its units too.
  Units tied to `otto-session.target` never start for that other session.

## Rationale

- *A target of Otto's own rather than `graphical-session.target`*: systemd
  refuses a direct start, and a desktop-specific target is the convention
  sway and other compositors follow, so units can also be tied to Otto alone
  with `WantedBy=otto-session.target`.
- *Otto's own services on `otto-session.target`*: the Mixer's routing service
  sets links and engine settings Otto's Mixer manages; started by
  `graphical-session.target` it would also run, unasked, under another
  desktop the user logs into.
- *On by default for udev*: the udev backend is the session; requiring a flag
  left every enabled user unit stopped at login.
- *Not nested*: a nested Otto shares the host session's user manager, so
  starting the target there would start the host's services with the nested
  compositor's socket, which vanishes when the dev run ends.
- *D-Bus, not `systemctl`*: the user manager's API is what `systemctl` calls,
  without a process per call.

## Open Questions

- Should a crashed session's target be restarted (stop, then start) on the
  next Otto start so its units pick up the new environment?
