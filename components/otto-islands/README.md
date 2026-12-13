# otto-islands

Otto's notification daemon, live-activity row and permission-dialog renderer.
It is an Otto Kit Wayland client; the compositor owns its spring animations,
blur and shadows through `otto-surface-style-v1`.

## Notifications

The row has at most three recent application pills and a history button. An
application's pill includes its unread count. After 30 seconds it leaves the
row; its unread messages remain in history and dock badges. Hover never fans
out the row. Running activities, music and dictation have independent slots.

A 400 ms batch collects arrivals into a single six-second preview. Further
same-app arrivals update it without extending its deadline. User-opened history
and activities are never replaced. There is no queue of stale announcements.

Click an app for its history, or the history button for all apps. One retained
panel surface paints the visible portion of the grouped list, with notification
actions and dismissal. Tab/arrow keys navigate visible controls, Page Up/Down
scroll, Enter/Space activate and Escape closes. The same controls are exposed
through AccessKit.

Per-app Announce/Silent/Muted choices and Do Not Disturb are available in history
and saved to `$XDG_CONFIG_HOME/otto/notifications.json`. Critical notifications
may bypass Do Not Disturb, but never per-app preferences or denied permission.
Temporary (`transient`) notifications disappear on expiry and never badge or
enter history. Ordinary unread history remains until dismissed or withdrawn,
for this daemon session.

## Development

```sh
cargo build -p otto-islands
cargo test -p otto-islands
# In a development compositor session with no other notification daemon:
WAYLAND_DISPLAY=wayland-1 cargo run -p otto-islands
notify-send -a Test "Build finished" "42 tests passed"
notify-send -h boolean:transient:true -t 5000 "Screenshot saved"
```

Do not start a second copy on a live session bus: it cannot take the daemon's
bus names. For isolated runtime tests use a separate compositor and session bus.

## Code

- `main.rs`: visible row surfaces, layout, input and application lifecycle.
- `notification_center.rs`: bounded projection, arrival scheduling, delivery
  preferences, grouped history panel and its interaction.
- `state.rs`: unread activities and dialogs; expiry and replacement lifecycle.
- `notifications.rs`: `org.freedesktop.Notifications`, hints and permission check.
- `renderer.rs`: retained notification/activity content and compositor geometry.
- `dock_overlays.rs`: unread badges and task progress.
- `music.rs`, `dictation.rs`: independently running activities.
- `dialog.rs`: permission/question UI shared with portals and agents.

See the [user guide](../../docs/user/dynamic-island.md),
[architecture](../../docs/developer/otto-islands.md), and
[notification specification](../../specs/notification-island.md).
