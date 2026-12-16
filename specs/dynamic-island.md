# Dynamic Island (Otto Islands)

**Status:** draft
**Related specs:** notification-island, notification-daemon, portal-access-dialog, topbar

## Summary

Otto Islands is a morphing UI element anchored to the top-centre of the screen.
It is the session's notification daemon, a surface for arbitrary activities
submitted over D-Bus (`org.otto.Island1`), and the renderer for Access-style
permission dialogs (`org.otto.Dialog1`). It runs as a standalone otto-kit
application on a layer shell surface.

This spec covers the architecture and the D-Bus surface. **How notifications are
presented — modes, layout, decks, arrival, dock badges — lives in
[notification-island](notification-island.md), which is the authority on
presentation.** Implementation milestones are in
[dynamic-island-milestones](dynamic-island-milestones.md).

## Terminology

| Term | Definition |
|------|-----------|
| **Island** | One bubble. Exactly one Wayland subsurface, one notification or activity. |
| **Activity** | The data behind an island: app id, title, body, icon, priority, optional progress, optional timeout. Notifications become activities too. |
| **Deck** | The overlapping stack of islands sharing an `app_id`. |
| **Presentation Mode** | The visual size of an island: Mini, Compact or Expanded. |

## Architecture

### Standalone app

The island is **not** compositor-internal. It is a separate binary
(`otto-islands`) that:

- Uses a `Layer::Overlay` layer shell surface anchored `Anchor::Top`, top margin
  2, exclusive zone 0, `KeyboardInteractivity::OnDemand`. The parent surface is
  a fully transparent container; it is resized to fit the current content and
  carries an input region covering only the visible islands, so clicks pass
  through everywhere else.
- Creates **one subsurface per island**, plus one for a dialog panel. A
  subsurface is never destroyed and recreated to change mode — the same bubble
  grows and shrinks.
- Controls visual appearance (size, position, corner radius, background, blur,
  shadow) via `otto-surface-style-unstable-v1` with spring-animated
  transactions.
- Draws content with Skia via otto-kit, retained-mode: a buffer is redrawn only
  when its content signature changes.
- Accepts activities, notifications and dialog requests over D-Bus.

The compositor has no island-specific knowledge beyond treating it as a regular
layer shell client.

Nothing autostarts it implicitly: it is an `[[exec_once]]` entry, present in the
shipped `otto_config.example.toml`.

### Surface style rendering

The island does not draw its own pill shape with Skia. It uses
`otto-surface-style-unstable-v1` (interfaces `otto_surface_style_v1`,
`otto_style_transaction_v1`, `otto_timing_function_v1`) for background colour,
corner radius, `masks_to_bounds`, shadow, `BackgroundBlur` blend mode and
`contents_gravity(TopLeft)`. All size and position transitions are
spring-animated transactions committed by the compositor. See
[notification-island](notification-island.md#subsurface-style) for the exact
per-mode values and the scale/gravity pitfalls.

### D-Bus API — `org.otto.Island1`

Path `/org/otto/Island`.

| Method | Signature | Description |
|--------|-----------|-------------|
| `CreateActivity` | `(s app_id, s title, s icon, d progress, u timeout_ms, s priority, b live, b quiet) -> t` | Create an activity, returning its id. `progress`: 0.0–1.0, negative for none. `priority`: `low`/`normal`/`high`/`critical` (`urgent` is accepted as `critical`). |
| `UpdateActivity` | `(t id, s title, d progress) -> b` | Update title and/or progress. Empty title = no change. Negative progress = clear. |
| `SetActivityQuiet` | `(t id, b quiet) -> b` | Show or hide a running activity's island without ending it. |
| `DismissActivity` | `(t id) -> b` | Dismiss by id. |

Any process can call these. Each mutation wakes the event loop via
`AppContext::request_wakeup()`.

An activity created this way gets an island like any notification.

### Running tasks

A `live` activity is a job rather than something that happened: it does not
expire on a timeout, and it ends when the app that started it says so. Its
`progress` is drawn — a ring around the icon in Mini and Compact, a bar with a
percentage beside it on the open card — and it takes its turn in the row like
anything else, so a job the user is not attending to shrinks to a ring on a
dot.

The same activity is what fills the app's dock icon (see **Dock overlays**),
which is why `quiet` exists: an app whose own window is in front of the user
has already said what it is doing there, and a bubble would only be a second
copy of it. A quiet activity is reported to the dock and not to the row. The
app flips it as its window gains and loses focus; the job is unaffected.

### Dock overlays

otto-islands is the session's notification daemon and the home of its
activities, so it is the one process that knows both what an app has
outstanding and what it is busy with. It publishes both through
`otto_dock_v1`: `set_badge` with the count of unread notifications, and
`set_progress` with how far along that app's live activities are — their mean,
so an app running two jobs gets one honest bar. Quiet counts here; only the
island is quiet. Changes smaller than a percent are not sent.

**Accepted but not yet honoured.** These are part of the interface contract and
callers may pass them, but nothing reads them yet:

- `timeout_ms` — expiry marks the activity `expired` (which stops it announcing
  itself) but never removes it. Removal is `DismissActivity`, a user dismissal,
  or `CloseNotification`.

### D-Bus API — `org.otto.Dialog1`

Path `/org/otto/Dialog`. Mirrors `org.freedesktop.impl.portal.Access` so
`otto-portal` can route both external portal Access requests and internal ones
through the island UI. `PresentAccess` blocks until the user answers or the
caller disappears, returning `(response, results)` with response `0` granted,
`1` denied/cancelled, `2` ended. A modal dialog takes an input region over the
whole layer so clicks cannot fall through while a decision is pending. A
non-modal one takes the keyboard as it opens (a brief exclusive request, then
on-demand), catches clicks only on itself, and shrinks into a Mini-sized circle
at the end of the island row when the user moves on, still pending. Hovering
the circle peeks at the Compact pill size (icon and title), as an island does;
clicking opens it again. Option rows, buttons and the circle show the hand
cursor. `Esc` denies, `Enter` grants, `Up`/`Down`/`Tab` move a focus ring
through the options — the only keyboard interaction in the app; notifications
never take the keyboard. Text wraps and the panel grows, scrolling past a
maximum height; see [portal-access-dialog](portal-access-dialog.md).

When otto-islands is not running the portal falls back to the GTK, GNOME and KDE
Access backends in that order; only with none of them available does the request
resolve to denied. See [portal-access-dialog](portal-access-dialog.md).

### Notification daemon

otto-islands claims `org.freedesktop.Notifications` at startup; failing to claim
it is logged and the app continues without serving notifications. Notification
presentation, click targets, decks, arrival behaviour and dock badges are
specified in [notification-island](notification-island.md); the daemon contract
itself is in [notification-daemon](notification-daemon.md).

### Music activity

While an MPRIS player has a track loaded, the island shows a persistent live
activity for it:
- **Mini**: three bars in a circle, in the accent colour.
- **Compact**: alone in the row, a wide pill with the album art, the title over the artist, and six thin bars. With one or more notifications beside it, the same pill as a notification's peek: the art for its icon and the track title, sized to the title, with the bars at its end. Pointing at the medium pill makes it the wide one, grown to the right so nothing else in the row moves.
- **Expanded**: larger art, title and artist, twelve bars, a progress bar with the
  elapsed and remaining time, and previous/play-pause/next controls.

A track playing on another device shows a cast glyph in place of the bars (see
below).

The accent colour is extracted from the album art and used for the bars and the
progress fill. Art that isn't square, such as a video thumbnail, is cropped to its
centre square rather than stretched.

Players are followed over D-Bus (`mpris.rs`), with no external tool. The island
listens for players appearing and going (`NameOwnerChanged`), and for their
`PropertiesChanged` and `Seeked` signals, and reads every player when one fires. It
wakes only when what it shows changed. `Position` is not signalled, so while a track
plays it is read again once a second for the progress bar; with nothing playing the
island does no work at all.

Browsers publish the same track from two players (an engine player with little
metadata and an integration shim that carries the art), so every player is read and
the entries for one track are merged. A playing player wins over a paused one, and a
paused one over a stopped one. The transport controls call the MPRIS methods on the
player the island shows (`PlayPause`, `Next`, `Previous`, and `SetPosition` for a
seek on the progress bar).

Art comes from the MPRIS `mpris:artUrl` field. The URL is whatever the player
publishes, which for a browser is the web page, so it is loaded with care:
- It is loaded on a worker thread; the island draws the ♪ placeholder until it
  arrives.
- `file://` (optionally `file://localhost/`) is read only if it is a regular file,
  up to 8 MiB.
- `https://` is fetched from public hosts only, never localhost or the local
  network, with a 5 s timeout and an 8 MiB limit. Plain `http://` and other schemes
  are not loaded.
- Images wider or taller than 4096 px are not decoded; the rest are kept at
  256 × 256.

The music island is not news: it arrives as a pill rather than opening to announce
itself, and rests there. It drops to a dot only to make room while another island is
open, and goes back to a pill once that one closes; hovering along the row leaves it be.
Assistive technologies can read it but it is not a live region, so a new track does
not interrupt a screen reader. Clicking the open player outside its controls puts it
back to a pill; nothing about it dismisses the music. It goes as soon as the player
quits, and three seconds after a still-running player stops, so skipping tracks
doesn't close and reopen it. Through those three seconds it keeps showing the last
track.

It is hidden, not dismissed, while the player's own window is focused
(`focus_watcher` in otto-kit): the activity goes quiet and comes back as the same
island. A player goes by its bus name ("spotify", "chromium") and its MPRIS
`DesktopEntry` ("com.spotify.Client"). When a window's app_id matches one of those
names, only such windows are the player's. Otherwise the window whose title holds the
track title is: browsers name their player after the engine whatever the browser's
app_id, but title their window after the active tab, so the island hides only while
the playing tab is showing. Track titles shorter than three characters don't match by
title.

Clicking the album art brings the player forward. The island reads the windows from
`org.otto.Shell1` `GetTree`, which gives each window's process, and picks, in order:
the windows of the player's own process or one it started (its D-Bus peer), those
whose app id is the player's MPRIS `DesktopEntry` (a sandboxed player's peer is a
proxy), then any window titled after the track. Among several, the one titled after
the track wins, since a browser titles each window after its active tab. It focuses
the pick with `[con_id=…] focus`, so a browser playing in a tab that isn't showing
comes forward on whatever tab it shows. With no window it asks the player over
MPRIS `Raise`, which lets a browser that supports it switch to the playing tab.

An island is music by its `app_id` (`org.otto.music`), not by coming from inside
otto-islands.

The bars come from `audio_viz`: a PipeWire meter that splits the stream into twelve
bands (50 Hz to 12 kHz) with one band-pass filter each, an animator that turns
the bands into bar heights, and the bar drawing. The meter holds each band's loudest
reading between redraws, so a beat between two frames still shows. The animator reads
each band against its own recent peak rather than full scale, so a player at low
volume or a quietly mastered video still fills the bars, and a band that is nearly
empty beside the others stays low. Bars rise on the frame a hit lands and fall back
within a few frames. Compact and mini islands draw an evenly spread subset of the
bands. The bars sit on a
child subsurface of the island, redrawn at ~24 fps only while a track plays and the
island is on screen, so the island buffer itself stays retained. The capture stream is
open only for as long as the bars move: a connected stream keeps the output running,
so leaving it open would stop the sound card from suspending.

The meter listens to the player's own stream, so the bars move on whichever output
the track plays: a Bluetooth or USB speaker that is not the default one included.
`audio_route` follows every `Stream/Output/Audio` node in the PipeWire graph (its
`application.*` properties and whether it is running) and matches the playing player
against them:
- By process: the stream's `application.process.id` is the player's D-Bus peer or a
  descendant of it, as a browser's audio service is. A Flatpak's D-Bus peer is
  `xdg-dbus-proxy`, not the app, so its PID is not used.
- By name: the stream's application name, binary or app id equals one of the player's
  names, or the last part of its reverse-DNS desktop entry.

The newest running stream that matches is captured by `object.serial`
(`target.object`), and never the default output's monitor: other sounds on the
machine don't move the bars. With none of the player's streams running, a player that
still has a stream, or a PipeWire client of its own (by `application.process.id`, same
process rule), is local but silent: a muted video opens no stream while the browser's
audio service stays connected. The bars stay still and no capture stream is open.
Only a player with no presence in the graph plays on another device: a phone or a
network speaker (Spotify Connect, a cast), even while other apps play locally. After a second
like that (a player reports Playing a moment before its stream runs) the bars give way
to a still cast glyph in the accent colour, and the open island adds "Playing on
another device". No capture stream is open then. A paused track keeps what it showed.

### Dictation activity

While otto-stt (`org.otto.Dictation1`) is listening for an app that has nowhere
to show the words (`ActiveInIsland`: a field with no caret to point at, or a
request to Ask), the island shows a live activity for it (`dictation.rs`). A
dictation into a field with a caret shows its words in the field or the balloon,
and the island stays out of it; the top bar's microphone shows either.
- **Mini**: three bars in a circle, in the recording red.
- **Compact**: a first line with the receiving app's icon (for Ask, which has
  no desktop entry, the Otto mark in white), "Listening…"
  ("Sending…" while a request to Ask is held up), five thin bars, one per
  speech band, and a round cancel button. The words go underneath as they
  come, at the full width the words get; past it they wrap onto a second line
  and the island grows taller; past two lines it keeps the latest, the first
  line starting with an ellipsis. The corners keep the first line's radius.

A request to Ask (`ActiveApp` is `org.otto.Ask`) is the island's to send: when
its dictation finishes, the final text stays up for two seconds so it can be read,
then starts an Ask session (`otto-launcher --ask --send`). A new dictation drops
it. While a request to Ask is dictated or held up, the island's layer holds the
keyboard (exclusive interactivity): Escape does what the cancel button does,
Enter what a click does.

It never opens. A click on it, at any size, calls `Stop` on the manager's
`ActiveSession`, and the app takes what was said; on a request held up, it sends
it at once. The cancel button calls `Cancel` instead, or drops the request held
up. It stays up while the last words
are worked out for a dictation it shows. Like music, it arrives as a pill rather than
announcing itself, rests as one, and drops to a dot only to make room. It goes when
`State` leaves `listening`: the last words being worked out don't keep it up.

The status comes from `otto_kit::dictation_status`, shared with the top bar's
microphone: it follows the manager's properties through `PropertiesChanged` and
the service's owner, and reads them only while otto-stt is on the bus, so the
island never starts it. The bars follow the current session's `Levels` signal
(about 24 a second) through otto-kit's dictation `Bars`, the same equaliser the
field and the balloon draw, on the same child subsurface as the music bars. They
redraw only when a reading arrives. An island is dictation by its `app_id`
(`org.otto.dictation`).

When otto-stt emits `ModelMissing` (a dictation couldn't start because its model
isn't downloaded), the island shows a card, "Dictation needs a model" with "Click
to download one in Settings", with the microphone icon, for eight seconds
(`org.otto.dictation.setup`). A click on it, at any size, dismisses it and opens
Settings on the Dictation pane (`otto-settings --pane microphone`). A second
failed start while it is up keeps the one there.

## Constraints & Edge Cases

- **Multi-output:** the island appears on the primary output. Layer-shell scene
  containers are primary-only chrome — see
  [multi-output](multi-output.md).
- **Sizing:** the island centres its row in a 36pt band while otto-bar is 30pt.
  The two constants live in different crates and are not shared; a taller custom
  panel overlaps the island.
- **Configuration:** none. Every dimension and timeout is compiled in.
- **Scaling:** layout is in logical pixels; geometry pushed to the surface-style
  protocol is physical and must use the surface's own scale
  (`AppContext::surface_scale`), the one its buffer is rasterised at, and be
  re-sent when it changes.
- **D-Bus name collision:** a second instance fails to claim `org.otto.Island` —
  single instance by design.
- **Fullscreen windows:** the island is on the Overlay layer. Behaviour with
  fullscreen windows is TBD.

## Rationale

- **Standalone app vs compositor-internal:** faster iteration, cleaner
  separation. The compositor needs no island-specific code, and layer shell
  gives correct z-ordering.
- **D-Bus vs a Wayland protocol:** a data-driven D-Bus API covers every
  identified use case (notifications, timers, recordings, downloads, system
  alerts) without any client rendering its own surface inside the island, and is
  callable from any language.
- **Surface style for chrome:** the compositor owns the shape, blur, shadow and
  spring animations; the island app only draws flat content. Smooth
  compositor-level motion without client-side chrome rendering — and, with
  retained-mode drawing, without the client pushing frames at all.
- **One subsurface per notification:** grouping notifications into a single
  representative loses which one you are looking at. Overlapping them into a deck
  keeps each addressable while still reading as one object.

## Superseded designs

Recorded so they are not re-proposed:

- **Idle "O o" circles.** The island once drew a large `O` and small `o` at rest,
  echoing the Otto logo. It draws nothing at rest now: an empty island list
  short-circuits layout and the parent surface is cleared transparent.
- **Two fixed slots** (active left, secondary right), with activities shifting
  between them. Replaced by the centred row of per-notification islands.
- **Banner mode** as a fourth presentation above Expanded, and the
  `ActivityRenderer` trait with per-type `GenericActivityRenderer` /
  `MusicActivityRenderer` implementations. The trait and `PresentationMode` enum
  survive in `activity.rs` as dead code.

## Open Questions

1. **Keyboard navigation:** should there be a global shortcut to focus the
   island, and keyboard traversal of the row?
2. **Theming:** inherit from a global theme, or keep its own style overrides?
3. **Multi-output:** how should the island behave across multiple outputs?
4. **Persistence:** should notification state survive an island restart? The
   daemon currently advertises the `persistence` capability without implementing
   it.
5. **History and do-not-disturb:** where does a dismissed notification go?
6. **Activity limits:** should there be a per-client and global cap on
   concurrent activities?
