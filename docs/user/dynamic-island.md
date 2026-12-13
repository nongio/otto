# Dynamic Island

`otto-islands` draws the notification bubbles that appear at the top-centre of
the screen. It is Otto's notification daemon, live-activity display and
permission-dialog surface, all in one morphing element.

![A notification from the island at the top of the screen, reading "Render finished", with a Close button](images/island-notification.jpg)

## What is Otto islands?

It is a separate program, not part of the compositor. The configuration Otto
ships already starts it:

```toml
[[exec_once]]
cmd = "otto-islands"
args = []
```

Nothing else starts it. Note that a user config's `[[exec_once]]` list
*replaces* the system one rather than adding to it, so if you write your own you
have to repeat this entry.

## At rest

A small history button stays available at the top centre, even when there are
no unread messages. It opens notification history and delivery controls.

## Notifications

Otto Islands implements the standard `org.freedesktop.Notifications` D-Bus
service, so it is a drop-in notification daemon: anything that sends a desktop
notification (`notify-send`, your mail client, a build script) shows up here.

Run only one notification daemon at a time. Starting `otto-islands` alongside
`dunst` or `mako` means whichever claims the bus name first wins. If
`otto-islands` loses the race it still runs, but no notifications reach it.

Try it:

```sh
notify-send "Build finished" "42 tests passed"
```

### A small row, even after a busy day

Up to three recent apps appear as an icon and unread count. Hovering keeps the
row still. After 30 seconds without a new notification, an app leaves the row;
its unread messages remain in history and on its dock badge. The history button
shows `+N` when more notifications are outside those app pills.

New arrivals are briefly batched and shown in one preview for about six seconds.
A burst updates that preview instead of opening many bubbles. Hover holds it
open; arrivals never replace history or an activity you opened yourself.

### Reading and clearing

Click an app pill for that app's unread messages, or the history button for all
apps. The panel groups notifications by app and scrolls with the wheel or
Page Up/Down. Tab or the arrow keys move through visible controls; Enter or
Space activates them. Escape, the header Close button, or clicking another
window closes the panel without clearing your messages.

A notification's own Close zone dismisses it. Its body or action buttons invoke
the app's action. **Clear shown** clears the current list, including items below
the viewport. New messages arriving while you read are kept for the next time
you open history, so the list does not move under your pointer.

Ordinary notifications stay unread until dismissed or withdrawn by their app.
Temporary confirmations, such as screenshots marked transient by their sender,
disappear when their timeout expires and never enter history or dock badges:

```sh
notify-send -h boolean:transient:true -t 5000 "Screenshot saved"
```

### Choosing what interrupts

The button beside each app cycles through **Announce**, **Silent** (history and
dock badge only), and **Muted** (drop new notifications). Saved app choices stay
in the all-app panel even after their messages are cleared, so you can unmute
an app later.

**Do Not Disturb** suppresses previews except critical notifications. An app's
Silent/Muted setting and its permission in Settings still take precedence.
Preferences are saved in `$XDG_CONFIG_HOME/otto/notifications.json` (normally
`~/.config/otto/notifications.json`). Unread history lasts for this daemon session.

### Dock badges

Because `otto-islands` is the session's notification daemon, it is also what
feeds the unread counts badged onto [dock](dock.md) icons. The badge counts an
application's outstanding notifications (including ones that have timed out,
since timing out is not reading) and clears with the last one. Counts above 99
read as `99+`. Notifications marked transient never badge.

A notification that identifies itself no other way is attributed to the process
that sent it, resolved through its executable name. That is why a notification
forwarded by your terminal badges the terminal.

## Live activities

Beyond notifications, any program can push an **activity** into the island over
D-Bus: a long-running thing with a title and an icon. A build, a file transfer,
a backup.

![An activity on the island reading "Rendering lantern-turntable", with a Close button beside it](images/island-activity.gif)

The interface is `org.otto.Island1` at `/org/otto/Island`:

```sh
# Create an activity; prints the activity id
gdbus call --session \
  --dest org.otto.Island \
  --object-path /org/otto/Island \
  --method org.otto.Island1.CreateActivity \
  "my-script" "Syncing photos" "folder-download" 0.0 0 "normal" true
```

| Argument | Meaning |
|----------|---------|
| `app_id` | Who is sending it |
| `title` | The text shown |
| `icon` | An icon name from your theme |
| `progress` | `0.0`–`1.0`, negative for none. Accepted and reported to screen readers, but not yet drawn as a progress bar |
| `timeout_ms` | Accepted, but does not currently dismiss the activity |
| `priority` | `"low"`, `"normal"`, `"high"` or `"critical"` |
| `live` | Accepted, but not yet used |

Then update or dismiss it by id:

```sh
gdbus call --session --dest org.otto.Island \
  --object-path /org/otto/Island \
  --method org.otto.Island1.UpdateActivity 1 "Syncing photos (40%)" 0.4

gdbus call --session --dest org.otto.Island \
  --object-path /org/otto/Island \
  --method org.otto.Island1.DismissActivity 1
```

`UpdateActivity` takes an empty title to leave the text unchanged, and a
negative progress to clear it. Dismissing is currently the only way an activity
goes away, so long-running scripts should call `DismissActivity` when they
finish.

An activity behaves like a notification from then on: it gets its own bubble in
the row.

## Dictation

While you dictate, in any app, the island shows the app that is listening and
bars that move with your voice. Click it to stop: the app types what you said.
It goes away as soon as the microphone is off.

## Permission dialogs

When an application asks to share your screen, the request can surface as an
interactive island panel: what is being requested, by whom, and a list of things
to pick from (which monitor to share, which AirPlay receiver to send to).
`Enter` accepts, `Esc` denies.

This is brokered by the portal and rendered by `otto-islands` over the
`org.otto.Dialog1` interface, which mirrors the freedesktop
`org.freedesktop.impl.portal.Access` contract. See
[Screen Sharing](screen-sharing.md).

If `otto-islands` is not running, the portal falls back to another desktop's
Access backend (GTK, GNOME or KDE, in that order) where one is installed. The
dialog still appears, just without Otto's styling and per-option icons. With no
backend at all, the request is denied rather than left hanging.

## Volume and brightness

Volume and screen brightness changes show a **separate on-screen indicator**
drawn by the compositor itself, not by the island. Pressing
`XF86AudioRaiseVolume` or `XF86MonBrightnessUp` adjusts the level, shows the
indicator, and (for volume) plays a feedback sound if
[audio feedback](audio.md) is enabled.

Volume steps by 5% per press, brightness by 10%.

## Visuals

The island is drawn with the `otto-surface-style-unstable-v1` protocol rather
than as a flat picture: each bubble is its own subsurface whose size, position,
corner radius, blur, shadow and colour are animated by the **compositor** using
springs. That is why it morphs between shapes fluidly instead of cross-fading —
the geometry itself is animated, and the content is redrawn only when what it
says changes.

The row is centred, so a bubble growing pushes its neighbours both ways, and the
push cascades outward island by island so the row ripples rather than moving in
lockstep.

## Troubleshooting

**Nothing appears when I send a notification.** Check that `otto-islands` owns
the bus name:

```sh
busctl --user status org.freedesktop.Notifications
```

If another daemon holds it, stop that one first and restart `otto-islands`.

**The island overlaps my top bar, or sits in the wrong place.** It anchors to the
top-centre as an overlay layer surface and centres its row in a 36-point band. A
custom panel taller than that will overlap it; the two heights are compiled in
separately and cannot be configured.

**Screen sharing is instantly denied.** Either `otto-islands` or another
desktop's portal Access backend has to be running to render the consent dialog.

## Not yet supported

- Persisting notifications across restarts (the daemon advertises the
  `persistence` capability, but does not implement it)
- Configurable position, sizes and timeouts
- Multi-monitor: the island shows on the primary monitor only
- Media player integration: nothing populates the island from MPRIS
