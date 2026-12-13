# Notification Island — Spec

**Status:** draft
**Parent:** dynamic-island

## Summary

The island has a fixed notification budget: at most three recent application
bubbles, one history button, and one notification panel. Unread notifications
remain available without keeping a separate bubble alive for every item.
Running activities, music, dictation and permission dialogs retain their own
places and are not charged to the notification budget.

## Behavior

### Resting row

- Each recent app has one pill with its icon and outstanding notification count.
  Counts above 99 read as `99+`.
- At most three apps appear, ordered by their oldest outstanding notification.
- An app is recent for 30 seconds after its latest notification or replacement.
  Older apps leave the row; their notifications remain in history and dock badges.
- A history button is always available, including when history is empty, so
  delivery settings and Do Not Disturb remain reachable.
- When notifications exist outside the visible app pills, the history button
  shows `+N` for those unread items. Otherwise it shows the total unread count.
- Hover never grows or fans out notifications. App slots remain stable while
  the pointer is over the row or a notification panel is open. Dismissed apps
  may leave the row, but arrivals do not move a target under the pointer.
- Clicking an app opens its history directly. Clicking the history button opens
  all apps. Opening history collapses any other user-opened island.

### Announcements and bursts

- Arrivals are batched for 400 milliseconds before announcing. The latest
  eligible app in the batch gets one preview with its latest message and count.
- Only one notification panel is visible. A preview lasts six seconds, held
  open while hovered. Hover also prevents another arrival replacing its message.
- Further arrivals from that app update the preview without extending its
  original deadline. Arrivals from other apps go to history without queuing a
  later banner. An app has a ten-second cooldown from its last preview opening.
- A user-opened history panel or activity is never replaced by an arrival.
  Permission dialogs take precedence over notification panels.
- Notifications skipped while another panel or dialog has attention are not
  replayed later. Their data and counts are retained.
- Previews are announced through an accessibility live region. Critical urgency
  is assertive; normal notifications are polite. History browsing is not live.

### History and actions

- History is grouped by app and scrolls inside one fixed-height panel. Each
  entry has its title, wrapped body, elapsed time, actions and a Close zone.
- Opening history takes a snapshot of the unread items in scope. Arrivals do
  not reorder that snapshot. Reopening or choosing Show all refreshes it.
  Withdrawals and dismissals remove entries immediately. Replacements update
  existing entries once the pointer leaves the panel, preserving what is being
  read while hovered.
- The header Close button hides the panel without dismissing notifications.
- A notification's Close zone dismisses it and emits `NotificationClosed` reason
  2. Clicking an action emits `ActionInvoked` and focuses the sending app;
  clicking the body uses the default action.
- Acting on a non-resident notification also dismisses it with reason 2.
  Resident notifications remain until explicitly dismissed or withdrawn.
- Clear shown dismisses all entries in the current snapshot, including entries
  below the viewport; it does not discard newer arrivals outside that snapshot.
- Wheel scrolling and Page Up/Down navigate the list. Tab/Shift+Tab and Up/Down
  move between visible controls; Enter or Space activates. Escape and keyboard
  focus loss hide the panel. Controls expose labels and actions to accessibility.

### Expiry and replacement

- Ordinary notification expiry ends announcement, not unread lifetime. Unread
  notifications remain in session history until acted on or withdrawn.
- Temporary notifications (`transient` hint), such as screenshot confirmations,
  disappear when their timeout expires and emit `NotificationClosed` reason 1.
  They never enter history or dock badge counts. A zero timeout still means
  explicit closure is required.
- `replaces_id` updates the existing item, including transient/resident hints,
  and restarts its timeout. Zero cancels automatic expiry. It does not reorder
  the app or create another item.
- History does not survive a daemon restart.

### Delivery controls

- Each app header has a delivery control cycling Announce → Silent → Muted.
- Announce allows previews and recent app pills. Silent delivers only to history
  and dock badges. Muted drops new notifications; existing unread items stay
  available until explicitly dismissed.
- Apps with saved preferences remain in the all-app history panel even with no
  unread items, so muting can always be undone.
- Do Not Disturb suppresses announcements except critical-urgency notifications.
  Critical urgency never overrides an app's Silent/Muted choice or a notification
  permission denied in Settings.
- Delivery preferences and Do Not Disturb persist in the user's Otto config;
  changing them does not replay existing notifications.

### Dock badges

- Every outstanding non-transient notification counts toward its app's dock badge,
  including aged and silently delivered items. Counts above 99 read as `99+`.
- Dismissal or withdrawal removes the item from the count. The final one clears
  the badge. Live activities use progress, not unread badges.
- Sender attribution prefers the desktop-entry hint, then app name, then the
  sending executable's desktop entry. The compositor resolves aliases to its
  dock app key. Counts for an app not yet drawn are retained for its icon.
- Badges are diffed; unchanged counts produce no updates. Losing the daemon
  clears the dock items it owns rather than leaving stale counts.

## Rendering and resource limits

- Notification presentation has at most three app surfaces, one history-button
  surface and one panel surface, regardless of unread count. Replacing an app's
  representative reuses its surface. History entries do not own surfaces.
- Only visible history content is painted, clipped and hit-tested. Offscreen
  items remain data. The panel repaints only when its visible state changes.
- Running activities retain their own surfaces. Music's equalizer remains a
  child surface refreshed at about 24 fps while playing.
- The compositor owns movement, resize, blur and shadow animation. Cascade
  delays are capped at 105 ms rather than growing with item count.
- The client sleeps until an arrival-batch, preview, recent-app, focus, activity
  or expiry deadline, or an external wakeup. Expired live-task deadlines do not
  cause a busy loop.
- Geometry uses each surface's output scale and is resent on scale changes.
  Layer size and input regions include only visible controls and panels.

## Rationale

A capped visual stack still retained every notification's surface and animation
work. Grouping the data while bounding presentation keeps both the row and its
surface count predictable. Separating temporary confirmations from unread
messages prevents screenshots and similar status notices accumulating.
