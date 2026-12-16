# Settings App

**Status:** draft — compositor side of the settings interface implemented
**Wire contract:** [docs/developer/settings-dbus-api.md](../docs/developer/settings-dbus-api.md)
**Related specs:** [search-language.md](./search-language.md), [file-browser.md](./file-browser.md#recent-and-find), [multi-output.md](./multi-output.md), [lock-screen.md](./lock-screen.md), [login-mode.md](./login-mode.md), [lid-power.md](./lid-power.md), [topbar.md](./topbar.md), [desktop-widget.md](./desktop-widget.md), [localisation.md](./localisation.md)

## Summary

A graphical settings application for Otto (`otto-settings`) that lets a user
inspect and change compositor configuration without editing TOML. The
compositor remains the sole owner of the configuration file; the app is a
D-Bus client that reads a described schema, sets values, and observes changes.

## Goals

- A user can change any exposed setting from a GUI and see it take effect
  immediately, without restarting the compositor, for every setting the
  compositor can apply live.
- A setting changed in the app survives a compositor restart.
- A setting the compositor *cannot* apply live is still changeable, is clearly
  marked as requiring a restart, and is persisted.
- Hand-editing the configuration file continues to work, and a running app
  reflects such an edit without being restarted.
- Changing a setting never materialises unrelated inherited defaults into the
  user's configuration file.
- A user can arrange multiple displays (position, primary, resolution, refresh
  rate) graphically.
- The app is usable with keyboard alone, and every setting it presents is
  reachable by search.
- The app describes itself to assistive technologies, and what a screen reader
  can reach is what the keyboard can reach — see
  [accessibility](accessibility.md). Tab enters the sidebar, which is one stop:
  the arrows move between panes and the selection follows immediately, Home and
  End go to the ends. Tab again moves on to the pane's own controls, each its
  own stop, where Space activates a switch or a button and the arrows move a
  slider.
- Every row a pane shows is described and, unless it is a row that only
  displays a value, stopped on — whether or not it changes a compositor
  setting. A row that is only part of the pane's own state (a display's
  active or primary switch, its position fields, the buttons that add or
  remove a virtual display) is reached and operated exactly like a row bound
  to a setting.
- A row of push buttons is one stop and one described control *per button*,
  each at the rectangle its button is drawn at, so pointing at a described
  button lands on that button.
- Activating a toggle from the keyboard does what clicking it does, including
  for a toggle the compositor has no setting for. Activating a text row starts
  an in-place edit with the caret at the end of the current text.
- The Keyboard pane's Customise… is an ordinary push button. The shortcuts
  table on its sheet is many controls rather than one, so it is neither
  described nor stopped on yet: announcing it as a single thing would
  misdescribe what is there. A pop-up can be focused but not opened from the
  keyboard, because its menu has no keyboard navigation.
- While a pop-up or a colour picker is open it owns every key until it closes,
  and Escape closes it. Neither shares the keyboard with the pane behind it:
  the picker has no key table of its own, so without this the arrows would move
  the slider it is covering and Escape would never reach it.

## Non-Goals

- Wallpaper management beyond the global settings. `background_color`,
  `background_image`, `background_mode`, `background_position_x`,
  `background_position_y` and `background_zoom` are in scope
  ([wallpaper.md](./wallpaper.md)); `background_image` is chosen through the
  desktop portal's file picker ([file-picker.md](./file-picker.md)) rather
  than by typing a path, and its preview shows the primary screen with the
  layout applied, a click on it setting the position. Per-output and
  per-workspace wallpapers (set through the config file or `otto-msg`) and
  slideshows still have no control here.
- Configuring anything Otto does not already have a configuration key for.
  This app exposes the existing surface; it does not motivate new features.
  The exceptions are services Otto's features stand on that keep their own
  configuration: the agents service ([Agents](#agents)), dictation
  ([Dictation](#dictation)) and the desktop's file indexer ([Search](#search)).
- Application-level settings for other Otto components (bar layout, launcher
  behaviour) unless they are already compositor configuration keys.
- Exposing the whole configuration surface. The app presents a curated set of
  user-facing preferences. Session plumbing (startup commands, layer-shell
  limits, virtual outputs, renderer flags) stays hand-edited, and there is no
  generic catch-all pane for it.
- Editing the system-wide configuration, or any configuration layer other than
  the user's writable one.
- A configuration migration or versioning system.

## Behavior

### Configuration ownership

The compositor owns the writable configuration file. It is the only process
that writes it. The app never reads or writes the compositor's configuration
files. The files it does write belong to components that serve no settings
interface: `agents.toml`, the otto-agents service's (see [Agents](#agents)),
and `dictation.toml` with otto-dictate's autostart entry (see
[Dictation](#dictation)).

The compositor's in-memory configuration is mutable at runtime. When a value
changes — from any source — the compositor must, in this order:

1. Validate the new value against the schema. An invalid value is rejected and
   nothing else happens.
2. Apply the value to the running system, as far as it can.
3. Persist the value to the writable configuration file.
4. Announce the change to all observers.

If applying fails, the value must not be persisted and the caller must be told
why. A value that is valid but cannot be applied live is persisted, announced,
and reported as pending a restart.

"As far as it can" is, for a restart-required setting, not at all: the running
configuration keeps the value the session started with. Writing the new value
into the running configuration would not make it live — nothing reconciles
against it — but it would let whatever happens to re-read the value half-apply
the change (a new display scale reaching each window's next commit while the
outputs, the bar and maximized geometry keep the old one). Reading the setting
back after such a change answers with the persisted value, the one the next
start will use, so the app and a later `Get` agree on what was set.

### The settings interface

The compositor exposes a settings service with these operations (the exact
method names, types and error names are fixed by the wire contract):

- **Describe** — returns the schema: for every setting, its identifier, type,
  default value, allowed range or enumeration, the section it belongs to, a
  human-readable label and description, and whether changing it takes effect
  immediately or requires a restart.
  The label, the description and any enumeration labels are served in the
  user's language; a setting the catalogue has no entry for is served with the
  English written beside it in the schema (see
  [localisation.md](./localisation.md)).
- **Get all** — returns the current effective value of every setting.
- **Set** — sets one setting to one value. Fails with a distinguishable error
  for: unknown identifier, wrong type, value out of range, and apply failure.
- **Reset** — removes a setting from the user's configuration, so its value
  reverts to whatever the lower configuration layers provide: the system-wide
  value when there is one, the built-in default otherwise. This is distinct
  from setting it to its default value: after a reset, a later change to a
  lower layer is again visible.
- **Set system-wide** — saves settings for every user in the system
  configuration, and locks or unlocks them there (see
  [User and system settings](#user-and-system-settings)).
- **Changed signal** — emitted whenever any setting's effective value changes,
  carrying the identifiers and their new values. It is emitted for changes
  originating anywhere: this app, another client, an in-compositor interaction
  such as dragging the dock handle, or an external edit of a configuration
  file.

Two further read operations exist for the app's benefit: **Get**, one value,
and **Get overridden**, the identifiers currently set in the writable file —
what the app needs to decide which settings offer a reset.

A setting identifier is a stable dotted path matching the configuration
structure (for example `dock.size`, `input.pointer_accel_speed`). Identifiers
are part of the contract and must not change once shipped. The path is the path
into the configuration structure itself, so a setting is read and written
generically rather than through per-setting code; a schema row whose identifier
does not resolve in the configuration is a bug, and is caught by a test.

The schema describes a curated set, not the whole configuration. Settings that
are lists rather than scalars — dock bookmarks, keyboard shortcuts, display
profiles — have no identifier and are not settable through this interface.

Whether a setting applies live is a property of the compositor, not of the
setting. Today these are reconciled with a changed configuration:

- all of `dock.*` — size, position, autohide, magnification, magnification
  amount and spread, icon tint, tint colour and tint strength;
- `appswitcher.colorize_icons` and `appswitcher.follow_cursor`;
- the appearance settings: `theme_scheme`, `accent_color`, `rounded_corners`, `frosting`,
  `window_controls_side`, `show_maximize_button`, `cursor_theme`,
  `cursor_size`, `icon_theme`, and the six `background_*` settings;
- all of `input.*` — the touchpad and pointer settings by reconfiguring the
  devices, and the keymap (`input.xkb_layout`, `input.xkb_variant`,
  `input.xkb_options`) by replacing the seat's, which is sent to the clients
  holding keyboard focus;
- `keyboard_repeat_delay` and `keyboard_repeat_rate`, pushed to the seat's
  keyboard, and from there to every client — otto-kit applications repeat a
  held key themselves at the delay and rate the compositor last sent;
- the idle timeouts (`power_management.ac.*`, `power_management.battery.*`),
  by re-arming the idle stages against the new values.
- `search.folders`, `search.skip_code_repositories` and
  `search.index_removable_drives`, by pushing them to LocalSearch (see
  [Search](#search)).

A second group applies live with no reconciliation at all, because the code
acting on them reads the live configuration at the moment it acts: the sound
settings (`audio.*`, read as each interface sound is played), the power
settings other than the idle timeouts (`power_management.*`, read as the lid
closes or the power button is pressed) and the locker command and its arguments (`lock.locker_command`,
`lock.locker_args`, read when something asks for the session to be locked).
These are `live` too. Reporting them as needing a restart would be as wrong as
the opposite mistake: it puts a badge on a change that is already in force, and
a badge the user can catch lying is a badge they stop reading.

Only `screen_scale`, `font_family`, `gtk_theme`, the display language,
`login.greeter_*` and `rendering.renderer` require a restart. The scale reaches
the outputs, the bar and every maximized window's geometry, and nothing
reconciles those; the font is baked into caches shared with the client
toolkits; the language is read before anything is built; the greeter runs
before this session exists; the renderer is created once, when the backend
brings the GPU up. Marking a
setting `live` is a promise that it takes effect, and marking one `restart` is
a promise that a restart is what it takes.

### User and system settings

A change saves to the user's own configuration, with no prompt. The user's
file belongs to the user, and any program running as them can edit it, so a
password in front of it would protect nothing.

Any setting can also be saved system-wide, to `/etc/otto/config.toml`, which
every user's session reads under their own file. Writing it needs an
administrator's password: the compositor runs a small helper,
`/usr/lib/otto/otto-system-config`, through `pkexec` behind the polkit action
`org.otto.settings.system` (`auth_admin_keep`). The helper edits that file,
and systemd-sleep's drop-in for the hibernate delay, and nothing else, keeping its comments, and replaces it in a single rename (0644,
root-owned). There is no daemon.

The schema gives every setting a scope: `any`, or `system` for the few that
only mean something system-wide. The greeter's command and arguments are
`system`: the greeter runs before anyone logs in and never reads a user's
file. So is `power_management.hibernate_delay`, systemd-sleep's
`HibernateDelaySec`, which logind applies to the whole machine; the helper
writes it to `/etc/systemd/sleep.conf.d/50-otto.conf` as well (see
[lid-power](./lid-power.md#hibernate-delay)). `Set` and `Reset` refuse a `system` setting; the app saves a change to
one system-wide straight away, which asks for the password.

The user's file wins over a system-wide value, unless the key is locked. The
system configuration may list keys in a top-level `locked = [...]`; while the
layers merge, a locked key (or anything under a locked table) is dropped from
every layer above the system one, so the system value stands. `Set` and
`Reset` refuse a locked key. A `locked` list in any other file is ignored with
a warning, since a lock the user could write locks nothing.

The schema reports, per setting, the system value when there is one, whether
it is locked, and whether the user's own value overrides it, and its default
is the system value when there is one, since that is what a reset falls back
to.

### Reaching what already holds the value

Applying a setting live means pushing it to whatever is already holding the old
one, and that is different work for each of them:

- **The compositor's own chrome** — the dock, the app switcher, the workspace
  and window selectors, the OSD — reads the palette and the corner radius
  inside its render functions rather than carrying them in view state. An
  unchanged state hash would skip the repaint, so these layer trees are
  rebuilt directly.
- **The dock** is the exception among them: its strip's material, hairline and
  shadow are layer properties set when the dock is built, and its grip, its
  running dots and its label balloons are cached pictures. None of them move
  on a re-render, so each is set again from the palette in force before the
  strip is laid out afresh.
- **Window decorations** are rebuilt from the configuration rather than
  nudged: the scheme and the corner radius live in a titlebar's model, while
  the controls' side and the zoom dot are read while it is drawn, so both a
  model update and a forced repaint are needed.
- **The pointer** drops the loaded XCursor theme and every cursor resolved
  from it. The backend's cursor texture cache is keyed by icon and scale
  rather than by theme, so it is cleared too, and a redraw is asked for —
  nothing else invalidates while the pointer is still.
- **Icons** are decoded once and kept, in the toolkit's own cache and in the
  compositor's resolved-application map. Neither key mentions the theme,
  because a process only ever had one, so both are dropped and the dock's
  applications are looked up again; a bookmark's or a place's user-given label
  survives that.
- **A toolkit window's own frame** — its corner radius and its hairline — is
  surface state the compositor holds, pushed once when the window is built and
  never redrawn by the application. So the toolkit sends every open window's
  style again whenever a watcher reports the appearance changed, and asks each
  for the frame that commits it.
- **Other processes** — the bar, the settings app itself, anything drawing its
  own titlebar — learn from the Settings portal, which relays Otto's `Changed`
  signal. `theme_scheme`, `accent_color` and `icon_theme` have freedesktop
  keys (`color-scheme`, `accent-color`, `icon-theme`). `rounded_corners`,
  `frosting`, `window_controls_side` and `show_maximize_button` have none, so they go out
  under Otto's own namespace, `org.otto.desktop`, beside `locales`.
  `font_family` goes out as `org.gnome.desktop.interface font-name` (and
  `Gtk/FontName` over XSETTINGS), at body size, together with fontconfig's
  rendering; it needs a restart, so it is not relayed live.

  Otto's own applications do not depend on that relay for those three: the
  toolkit also follows `org.otto.Settings` itself, reading each identifier
  back when the compositor says it moved. An otto-kit window is talking to
  Otto by definition, so the shorter path is available to it — and it is the
  one that still works in a session with no portal installed, or with a portal
  older than the compositor it is answering for. Both channels write the same
  values from the same source, so whichever arrives first wins.

  Those three, and the colour scheme, are also published in the session
  environment, which is how a process learns them at startup and the only
  channel that works with no portal running. The environment is a value a
  process was *started* with, so it is what a new window gets and the portal is
  what a window already on screen gets; the compositor updates both, and they
  cannot disagree.

### Choosing a file

A setting whose value is a path is presented as the path plus a **Choose…**
button, not as a text field: a path typed by hand is a path that can be
wrong, and the picker already knows how to browse, filter and validate.

The button opens the file chooser through the **portal frontend**
(`org.freedesktop.portal.Desktop`), the same door any other application uses,
rather than calling Otto's backend directly. That is deliberate: it exercises
the `portals.conf` routing that decides Otto's own picker serves the request
at all, and a misrouted frontend is exactly the failure this would otherwise
hide.

The call blocks for as long as the dialog is up, so it runs on a thread of
its own and wakes the main loop when it is answered — the same arrangement
the `Changed` listener uses, and for the same reason: the draw path and input
both run on the main thread and cannot wait on a user browsing their disk.

Cancelling changes nothing. A request that fails is reported, and the setting
keeps the value it had; the app never writes an empty path because a dialog
went wrong.

### Clearing a file

A file setting can also be emptied, which for the wallpaper is how the desktop
goes back to its background colour. The affordance belongs to the preview, not
to the row: a small round button on the thumbnail's top-right corner, revealed
only while the pointer is over the picture and pressed like any other button —
armed on press, acting on release, taken back by sliding off. Hidden at rest
because a wallpaper is worth seeing whole, and a control parked on it
permanently covers the one thing the row exists to show.

It writes an empty path rather than resetting the setting: a reset restores
whatever the defaults carry, which for a wallpaper may well be another image,
and "none" is what was asked for.

### Showing what a value looks like

Some settings are chosen by eye, and their value — a path, a theme name — is
the one thing about them that shows nothing. Those rows carry a preview under
their control, inside the row rather than beside it, so the row's own height
accounts for it and nothing else has to move out of the way.

Three rows have one:

- **Background image** shows the chosen file as a thumbnail, in the image's own
  aspect, and carries the remove button described above. A row with nothing
  chosen has no preview and reserves no space for one — and so nothing to
  hover, either.
- **Cursor theme** and **icon theme** show a few sample images from the selected
  theme — the pointer, the text cursor, the hand, help and busy; a folder, home,
  a document, a terminal, a browser — on a light card. The card is light rather
  than the pane's own colour because both kinds of theme are drawn to sit on a
  desktop, and a dark card would hide exactly the dark themes being compared.
  Its size is fixed at a set number of slots, so walking the pop-up never
  resizes the pane under the pointer, and a slot the theme has nothing for is
  left empty rather than filled from another theme.

An unset theme previews the desktop's own — what an application actually gets
when the setting says "no preference" — not a guess at a popular theme.

Every preview is resolved once per value and kept: decoding five icons, or a
wallpaper, on every frame is not affordable, and a miss is cached too so a
theme with no folder icon is not re-searched sixty times a second.

### Persistence

Persisting a setting writes only that setting's key. Every other key in its
section, and every other section, is left byte-for-byte alone, including
comments and formatting. Resetting a setting removes exactly that key, and
removes its containing table if that leaves the table empty.

Resetting cannot know what the lower layers hold without asking them, so it
removes the key and then re-reads the whole layered configuration, applying and
announcing everything that moved. An unrelated edit made to a file since the
last read is therefore picked up by a reset, which is the same reconciliation
the file watcher will use.

The same rule runs the other way: nothing removes a key from a user's file
either. Older builds materialised whole tables into it, and those leftovers do
shadow the lower layers — but a copied default is indistinguishable from a
deliberate one, so Otto names the suspect keys in a startup warning and leaves
the file untouched rather than deleting a line somebody meant.

The rule this protects: the writable configuration file is the highest-priority
layer. A default value written into it is indistinguishable from a deliberate
choice, and permanently shadows the same key in every lower layer.

Which file that is follows from the same rule: the writable file is the
highest-priority layer that is actually present, so what is written is what
takes effect. Writing into any lower layer would apply the setting live and let
it revert on the next reload, which reads as a settings app that does not save.
The system-wide layer is never written by a change of the user's own; only a
system-wide save reaches it, through the helper. When no layer above it exists, the user's own config is
created rather than a file in whatever directory the session started from. A
session whose writable file is not the user's own config says so in the log,
since from `~/.config/otto` alone that is invisible.

### External edits

When a configuration file changes on disk, the compositor reloads the layered
configuration, applies every value that differs from the running state, and
emits the changed signal for those values. A value the compositor cannot apply
live is reported as pending a restart rather than being silently ignored.

An edit made by the compositor's own persistence step must not be observed as
an external edit.

The reconciliation this needs — reload the layers, diff against the running
configuration, apply and announce what moved — exists and is what a reset uses.
The file watch that would trigger it does not yet.

### The application

`otto-settings` is a standalone windowed application. On launch it fetches the
schema and current values, and subscribes to the changed signal. A change
arriving over the signal updates the displayed value, whether or not this app
caused it.

The window presents a list of panes and the selected pane's contents, and opens
on the first. The sidebar lists them the system first, then the desktop, input,
and accounts, with About last: General, Appearance, Displays, Network, Sound, Power, Dock,
Top bar, Notifications, Tiling, Search, Agents, Keyboard, Dictation, Trackpad & Mouse, Users,
Lock & Login, Privacy, About. Dictation sits with the keyboard because it is
another way of typing. The sidebar draws them as the toolkit's source list at
its large size; a list taller than the window scrolls under the search field
with the wheel over the sidebar, and a pane picked with the keyboard or from
search is scrolled into view. The panes are:

- **Users** — not Otto settings: everyone who can log in.
  It is a list and a detail. The users list (otto-kit's `selection_list`) sits
  left of the detail — above it when the pane is narrower than 560pt — with
  you first, then the others by name; each row has the account's avatar
  (otto-kit's `avatar`: the picture, else initials on a color picked from the
  name), its name, and its type ("Administrator · You"). Picking one shows it
  at once. Its footer's **+** and **−** are live for an administrator only, and
  − never for yourself.
  The detail opens with a header — the avatar, the name and **Choose…** for the
  picture — in the same card as Full name, Account name and Account type
  (Administrator or Standard), then a Password group. Names and pictures are
  the system's, and are written through AccountsService (`SetRealName`,
  `SetIconFile`) — where the greeter and the lock screen read them back from.
  Your own picture is cut to a centered 256-pixel square, written to `~/.face`
  and handed to the service from there, so display managers that read
  `~/.face` agree; another account's is cut to a scratch file in the runtime
  directory, handed over and removed. Where AccountsService is not running,
  only you are listed, shown but not editable, and the name row says why.
  For another account an administrator may also change its type (a pop-up;
  `SetAccountType` — never your own, so the machine cannot be left without
  one) and its password: **Reset Password…** opens a sheet with New password
  and Confirm, hashed in-process to SHA-512 crypt (`$6$`) and set with
  `SetPassword`.
  **+** opens **Add User**: Full name, Account name (suggested from the full
  name's first word while empty), Password and Confirm; the account name must
  be one `useradd` takes and not already listed. The password is hashed
  first, the account created as Standard with `CreateUser`, given the
  password and selected; if setting the password fails the new account is
  deleted again. **−** asks
  **Delete <name>?** and deletes with `DeleteUser`, keeping the home folder.
  Everything done to another account is user administration, which polkit
  asks an administrator to approve through the session's agent; the sheet says
  it is waiting meanwhile, and a refusal is shown under its fields.
  Your own Password row's **Change Password…** button opens a sheet: a card
  over the dimmed window with Current password, New password and Confirm new
  password, and Cancel / Change Password. Every sheet of the pane has this
  shape — a title, a paragraph or fields, Cancel and a default button (red for
  Delete User). It is modal — the sidebar, the pane
  and the scroll wheel do nothing behind it. It is drawn on a subsurface
  stacked above the pane's, with an empty input region, so the pointer and
  keyboard stay on the window and its fields use the app's ordinary text
  editor in password mode (dots, no copy, no value given to assistive
  technologies). The keyboard starts in the first field; Tab and Shift-Tab
  walk the fields, Enter moves to the next one and from the last one presses
  the default button, Escape cancels.
  Change Password checks that all are filled, that the new ones match and
  differ from the current one, then runs `passwd` on a thread of its own and
  answers its prompts over a pipe — current password, then the new one twice.
  A prompt is recognised by shape (output ending in a colon, ASCII or
  fullwidth, with no line break), not wording, so the user's locale is kept and a refusal comes back
  in their language. The passwords leave the sheet when the attempt starts and
  are never passed as arguments. On success the sheet closes and the row says
  so; otherwise it stays up with the reason under the fields: a wrong current
  password (`passwd` stopping after the first answer), the quality module's
  `BAD PASSWORD: …`, or `passwd`'s own line (also when it stops before
  asking anything). A fourth prompt — a quality module asking again — is not
  answered. `passwd` silent for 20 seconds — waiting on something not
  recognised as a prompt — is killed and the attempt reported as failed.
  Cancel and Escape stay live while the change is underway: they kill
  `passwd` and close the sheet.
- **General** — the app switcher's display, the display language, which is
  what every part of Otto localises itself against, the renderer (see below)
  and where the configuration file is. The language requires a restart to take
  effect, and the app says so like any other; its *System language* entry
  asks Otto to take the language from the environment instead
  ([localisation.md](./localisation.md)).

  The display language is a pop-up button rather than a text field. It lists
  more values than a menu can show at once, so the menu caps its height,
  scrolls, and is walked by typing the start of a name
  ([context-menus.md](./context-menus.md)).
- **Appearance** — sits right after General. Colour scheme (light/dark),
  accent colour, rounded corners, frosting, which end of a title bar the
  window controls sit at, the maximize button, font family and GTK theme; the
  desktop's background colour and image and the desktop widget; the desk; the cursor theme and size
  and the icon theme.

  The Desk group holds *Show files on the desktop* (`desk.enabled`), then
  four rows that are not `org.otto.Settings` settings but the desk's own, in
  the `[desk]` section of `~/.config/otto/files.toml`: *Folder*, whose
  **Choose…** opens the portal's folder picker and writes `folder`; *When
  icons don't fit*, a pop-up offering Scroll and Show in overlay that writes
  `overflow = "scroll"` or `"stack"` (an unset or unknown value shows as
  Scroll, the desk's default); *Icon size*, a slider from 32 to 160 px in
  steps of 4 that writes `icon_size` (64 when unset), once per step while it
  is dragged; and *Size and position*, whose **Edit…** asks
  the running desk for its edit mode over `org.otto.Desk1` and whose
  **Reset** writes `anchor = "fill"`. All are edited in place with
  everything else in the file kept, and the desk follows the file live. *Size and position* is inactive while the desk
  is off ([desk.md](./desk.md)).

  The background widget is a pop-up (`desktop.widget`, live) offering None,
  Calendar, Cross pad and Grid pad, pages ewwii draws behind the
  windows. ewwii is optional: where it is not on `PATH` the pop-up is dimmed
  and cannot be opened, and the row's detail says ewwii is needed. Where it
  is, the detail says ewwii draws the widgets and names the folder that takes
  widgets of one's own, `$XDG_CONFIG_HOME/otto/widgets/ewwii` with the home
  folder as `~`. The pop-up lists the widgets that theme adds after the
  shipped ones ([desktop-widget.md](./desktop-widget.md)).

  The font family is a pop-up that lists every family fontconfig knows of, so
  like the language it caps its height, scrolls and is walked by typing.

  The accent is a `color` setting rather than an enumeration: the colour well
  offers the palette's named accents as swatches, and picking one sends the
  name, so the accent keeps following the light and dark schemes. A colour
  dragged out of the picker that the palette has no name for is sent as
  `#RRGGBB` and is taken as-is under both schemes.
- **Displays** — see below.
- **Network** — tabs for Wi-Fi, Ethernet and VPN. Wi-Fi has the switch, the
  link's signal, band, rate, security and access point, and the saved
  networks with auto-join and Forget. Wi-Fi and Ethernet each have TCP/IP (IPv4 and IPv6 methods,
  addresses, router) and DNS (automatic, servers, search domains), edited as
  a draft and applied with Apply. VPN has a switch and Forget per connection,
  and Import…. Everything but the indicator switch is NetworkManager's, read
  while the pane is on screen. See [network.md](network.md).
- **Dock** — size, position, autohide, magnification, minimise effect, and the
  icon tint: what is tinted — the dock's icons, and whether the app switcher
  joins in — then the colour and strength that govern both. The switcher's
  toggle lives here rather than with the switcher's own settings because it
  says nothing on its own: it borrows the dock's tint, and does nothing while
  that tint is off.
- **Top bar** — right after Dock. What otto-bar shows: the application
  menus, then the network indicator, then the clock.

  The application menu group has one toggle, *Show application menus*
  (`topbar.show_app_menu`, live, on by default). Off, the bar shows only the
  focused application's name and gives up the
  `com.canonical.AppMenu.Registrar` name, so applications opened afterwards
  keep their menu bar in their own window; the row's detail says so.

  The *Clock* group has a toggle, *Show date and time* (`topbar.show_clock`,
  live, on by default), and a *Format* pop-up (`topbar.clock_format`, live).
  The format is a `string` setting; the pop-up offers a fixed set of formats
  (time only, weekday and time, short and long date with time, each on a
  24- and a 12-hour clock), each entry showing the current time in that
  format in the interface's language. The first entry is the empty string,
  the language's own format, shown as a preview marked as the language
  default. A format written by hand in the configuration file that the list
  does not offer is added to the menu so the field always shows what is in
  force. otto-bar reads both settings over `org.otto.Settings` and follows
  `Changed`, so both apply live; the compositor has nothing to reconcile
  ([topbar.md](./topbar.md)).

  The *Network* group has one toggle, *Show network status in the top bar*
  (`topbar.show_network`, live, on by default). It sits here rather than on
  the Network pane so that it is reachable on a machine without Wi-Fi.
  The *Sound* group has one toggle too, *Show sound in the top bar*
  (`topbar.show_sound`, live, on by default), and the *Notifications* group
  *Show in the top bar* (`topbar.show_notifications`, live, off by default),
  the same switch the Notifications pane has.
- **Notifications** — right after Top bar. *Do Not Disturb*
  (`notifications.do_not_disturb`, live, off) and *Show in the top bar*
  (`topbar.show_notifications`), then *Apps*: every app in
  xdg-permission-store's `notifications` entry, sorted by name, each with a
  pop-up of **Banners** (`yes`), **Stack Only** (`yes` and `no-banners`) and
  **Off** (`no`), and a Forget button that drops the app's answer. The pane
  reads the store when it comes on screen and on the store's `Changed`.
  Privacy no longer lists notifications.
- **Keyboard** — repeat delay and rate, the input sources (see below), then
  shortcuts.
- **Trackpad & Mouse** — the pointer and touchpad settings.
- **Sound** — interface sounds enabled and theme, then a mixer laid out
  after pavucontrol, which is its reference. A tab bar holds pavucontrol's
  tabs and the groups under it are that tab's. It sits on the window rather
  than in a card, as wide as the cards below it: a rounded-rect track with
  the open tab a flat dark fill under white text (a lighter grey in dark
  mode), labels at 13pt medium. The arrow keys move between tabs:
  - *Playback* and *Recording* — one group per app stream, titled with the
    app and what it plays: volume, mute, and the device it plays on or
    records from, which moves it.
  - *Output devices* and *Input devices* — one group per device: its port
    (speakers, headphone jack…; a jack with nothing plugged in is still
    listed, marked *(unplugged)*, as pavucontrol marks it),
    volume, mute, and *Use as default*, which like pavucontrol's fallback
    button is switched off only by switching another device on. Monitor
    sources are left out, as pavucontrol leaves them out by default.
  - *Configuration* — one group per card: the profile it runs in, among the
    ones that can run now. HDMI audio is a profile of the same card as the
    laptop's speakers.

  It opens on Output devices. None of it is a setting: it belongs to the
  sound server, which remembers it itself. The pane reads and writes it
  through `pactl`, which speaks to PulseAudio or to PipeWire through
  pipewire-pulse alike. From the first time the pane is shown it follows
  `pactl subscribe` for as long as the app runs, acting on events only
  while the pane is on screen, so an app starting to play or a headset
  plugged in shows up without reopening it. Volume runs to 100 %; something boosted past it shows at the
  end of the track. With no server answering, the pane says so and keeps the
  interface-sound rows.
- **Power** — four groups, top to bottom. *On battery* and *Plugged in* hold
  the idle timeouts (`power_management.{battery,ac}.{screen_off,lock,sleep}`):
  *Turn off screen after*, *Lock after* and *Sleep after*, each a stepped
  slider with ticks: 1, 2, 5, 10, 15 and 30 minutes, 1, 2 and 3 hours, then
  *Never* at the far end. The readout beside it names the stop, and keeps one
  width so the track does not move. A value written by hand shows at the
  nearest stop; the arrow keys move one stop. They are user settings like any
  other: a row overriding the system-wide value says so, naming the system
  value as its stop ("10 minutes"), with Reset beside the slider; a locked one
  shows its value read-only.
- *Sleep* comes next: *Sleep mode*, *When the lid closes*, *Power button*,
  *Lock when sleeping* (`lock.on_suspend`) and, last because it is the
  advanced one, *Handle the lid switch*. Sleep mode
  (`power_management.sleep`) offers *Suspend*, *Suspend, then hibernate* and
  *Hibernate*, and is how the computer sleeps everywhere: when idle, on lid
  close, from the power button's *Sleep* and from the sleep buttons (see
  [lid-power](./lid-power.md#sleep-mode)); its row says so. The compositor
  asks logind once, off its event loop, whether it can hibernate and
  suspend-then-hibernate, and lists the ways it cannot in
  `unavailable_choices`; the menu leaves them out and the compositor refuses
  them, as it does an unavailable renderer. Until logind has answered,
  nothing is listed. The default is *Suspend, then hibernate*; where it is
  unavailable the machine suspends instead, so the row reads *Suspend*, ticked
  as such in the menu, with the detail "This computer can't hibernate, so it
  suspends", and the compositor still accepts the default in a system-wide
  save. The idle defaults are 5 minutes to screen off and lock and 15 to sleep
  on battery, 10 minutes to screen off and lock and never sleep plugged in. With *Suspend, then hibernate* picked, Sleep mode's row
  adds after how long it hibernates, and a *Hibernate after* row appears
  under it (`power_management.hibernate_delay`): a stepped slider over 10 and
  30 minutes, 1, 2, 3, 6 and 12 hours, with no Never. It is system-only, so
  its row says it is saved for everyone, a change goes through `SetSystem`
  and an administrator's password, and a drag moves the knob without asking
  and sends the value once, on release, so a drag is one prompt. *When the
  lid closes* offers *Sleep* and *Keep running* (`auto`,
  `disable_internal_screen`), with a hint that it sleeps the way Sleep mode
  says and that the machine stays awake with an external display or a remote
  viewer.
- The pane ends, as every pane with settings does, in Save System-Wide….
- **Lock & Login** — which locker runs the lock screen, which greeter runs the
  login screen. The lock settings are the user's own; the greeter's are saved
  system-wide only. *Start at login* edits `[[exec_once]]`
  in the writable configuration directly, keeping the rest of the file. A
  *Startup apps* pop-up writes `xdg_autostart` (Otto only, or Otto + XDG).
  Under it a list box (`Control::ListBox`, the users list's card) shows every
  entry in launch order: a checkbox writes `enabled = false` and keeps the
  entry in place, a drag moves it, "+" opens a menu (an app or program
  through the portal, or a typed command), "−" removes the selected entry,
  and the footer's *Open config file* opens the file. Otto's components (top
  bar, dynamic island, dictation, stash, Agents panel) are never removed, only
  unticked; one missing from the list is offered unticked at its end. The
  user's list replaces the system's, so until the file has one the list
  shows the system's and its first change copies it in. Applies at the next
  login, and does not ask for the password: it runs as the user, after
  login.
- **About** — the last pane, and not settings. It opens on a centred band:
  the Otto mark large (the logo's rounded square in the text colour, its two
  dots in the opposite one), "Otto" in large type, and the version under it.
  Below, a card *About this computer* lists the computer's name, operating
  system (`PRETTY_NAME` from `/etc/os-release`), kernel, processor and
  memory, each value on its row's detail line, read from `/proc` when the
  pane is built. A line whose source cannot be read is left out. otto-bar's *About Otto* opens
  the app on it with `--pane about` ([topbar.md](./topbar.md)).

Settings outside these panes are not shown. The schema may describe settings
the app does not present; the app must ignore them rather than render them
generically.

A search field filters the presented settings by label, description, and
identifier, and selecting a result reveals that setting in its pane.

An editable text field takes the usual editing keys while it holds the
keyboard: caret movement, Shift to select, Ctrl+A to select all, and Ctrl+C,
Ctrl+X and Ctrl+V for copy, cut and paste against the system clipboard.

A row's label and description are laid out against the control beside them,
not against the window: the text is measured, given the room that is actually
free once the control, the reset badge and the restart pill have taken theirs,
and cropped with a trailing ellipsis when it does not fit. Which controls give
way first is part of the layout — the file row's path field shrinks so the
label keeps a readable minimum — and a label with no room left is drawn as
nothing rather than as a lone ellipsis. Cropping is presentational only: search
matches, the described tree and every hit test still see the whole string.

Each setting shows whether it currently differs from its inherited value, and
offers a per-setting reset when it does. A setting whose own value differs from
the system-wide one says so under its label, "Overrides the system-wide
setting: <value>", with a Reset button at its trailing edge that drops the
user's value. A locked setting shows its value as text, not as a control, with
"Set by your administrator" under its label. A `system` setting says under its
label that it is saved for everyone and asks for an administrator's password.

Every pane with settings of the compositor's ends in a row, "For everyone on
this computer", with a **Save System-Wide…** button. It opens a sheet listing
the pane's settings with their current values, and a checkbox, "Don't let other
users change these", ticked when any of them is locked already. **Save for
Everyone** sends the values with `SetSystem`, locking all of them when the box
is ticked and unlocking those that were locked when it is not; the sheet shows
it is waiting while the password is asked for, closes when the save succeeds,
and says so when the dialog is dismissed or the save fails.

A setting the compositor reports as requiring a restart is shown with that
status after being changed.

Changes take effect on interaction. There is no apply or save step, and no
confirmation dialog for a user's own settings.

A slider sends the schema's step, not the pixel the pointer landed on, with a
detent at the setting's default so the one value a user is most likely aiming
for can be hit exactly. This holds however the slider is operated: a click on
the track that is never dragged snaps like a drag does, or a single click would
persist a raw float where every other route to the same value persists a clean
one.

The window draws its own title bar: the traffic lights at whichever end the
desktop's `window_controls_side` setting names — over the sidebar at the
leading end, over the far end of the pane at the trailing one — and the app
and pane name beside the sidebar's edge. See
[window-decorations](window-decorations.md).

The sidebar and the titlebar are translucent materials over the compositor's
backdrop blur; the pane's ground is opaque. The sidebar is tinted heavily
enough to read as frost rather than as a hole in the window, and the titlebar
only slightly, so the frost runs across the whole top of the window instead of
stopping at the sidebar's edge. The titlebar casts a light shadow onto the
pane, the same one Files' header casts, from a thin surface stacked over the
pane's so the rows scrolling under it cannot cover it. Without the surface-style protocol both are
painted flat — a tint over an unblurred desktop is not a material.

The selected pane scrolls independently of the window's chrome. The window
surface paints the chrome — titlebar, sidebar, divider and the grounds behind
them, the pane's included — and nothing else; the pane's content and scrollbar
are transparent surfaces the compositor crops and moves, so a frame of scrolling
costs
the app no drawing at all. The content surface is only repainted when a scroll
approaches the edge of what has been drawn, or when something other than the
scroll changes what a row looks like. A configure that repeats the size the
window already has changes nothing about the pane and repaints nothing, so an
idle window draws no frames at all. The pane's surfaces take no input: every
pointer event lands on the window in its own coordinates, a press over the pane
is hit-tested against the pane's rows at the current scroll, and a press
anywhere else goes to the chrome. The window's resize edges along the pane's
right and bottom stay live, a wheel anywhere over the window scrolls the pane,
and a slider or scrollbar drag keeps going when the pointer wanders off the
pane.

### Finding a setting

A search field heads the sidebar, above the panes. Typing into it drops a list
of matches under it — the launcher's list (otto-kit's `item_list`), at most
eight rows, wider than the sidebar and over the pane. Each row is a setting's
name with its place under it ("Dock › Magnification & icons") and its pane's
glyph; a pane is a match of its own, by its name. The list is drawn in the
accent: the selected match is filled with it, the glyphs and the letters each
name was matched by are drawn in it, and the field's magnifier turns it while
the field holds a query.

Matches are found word by word: a row whose name has a word starting with each
word typed comes first, then one whose pane, group, setting identifier or
choices supply the words its name does not ("dock size", "timeout", "dark"),
then one whose help text does. Within each the order is the launcher's ranking
of the name. Only when nothing matches that way do looser matches count —
letters in order, not at a word's start — so "sz" finds Size, but "dock" is
not answered with "Drag lock".

Picking a match — a click, or Enter on the selected one — goes to it: its pane
is selected, the pane scrolls the row a third of the way down, the keyboard
lands on its control (as Tab would have put it there, so Space flips the switch
that was searched for), and the row is lit in the accent and fades out. A pane
picked selects the pane and leaves the keyboard on the sidebar.

The field is the first Tab stop, ahead of the sidebar. Ctrl+F reaches it from
anywhere, and `/` when nothing is being typed into; either selects what it
holds. The arrows walk the list, Escape empties the field and, from an empty
field, moves on to the sidebar. Tab, a press elsewhere or the window losing the
keyboard puts the list away and keeps the query. The field is a text input to
assistive technologies and the list a list of results, with the selected match
the focused one.

`otto-settings --setting <id>` opens on a setting as though it had been picked
— by the identifier the configuration file uses, or a row's label where it has
none. `--pane <name>` still opens on a pane.

### Input sources

The keyboard pane edits `input.xkb_layout`, `input.xkb_variant` and
`input.xkb_options` as a list of layouts rather than as text. The choices come
from the XKB rules registry (`rules/evdev.xml` under `XKB_CONFIG_ROOT` or the
usual prefixes), parsed by the app itself, and each is shown by the
registry's description, never by its XKB name. A name the registry does not
list is still shown as it stands.

- One pop-up per layout, in order, up to four (XKB's group limit). The first
  layout alone may be *System default*, the empty value. Every other layout's
  pop-up ends with *Remove this layout*.
- A Variant pop-up under each layout that has variants, or that has one set.
  *Standard* is the empty variant. Picking a new layout clears its variant.
- **Add** appends a layout: the one the locale names if it is not already in
  the list. A *System default* first layout is named first, as
  `XKB_DEFAULT_LAYOUT` or `us`.
- **Show layout in the bar** (`input.show_layout_in_bar`, live, off by
  default) turns otto-bar's layout indicator on or off. The bar hears it through
  `org.otto.Shell1`'s `InputChanged`, the same event that tells it the layout
  switched.
- **Switch layouts with**, shown only with two or more layouts, replaces every
  `grp:` option in `input.xkb_options` with the one picked, or with none. The
  other options keep their order. The full option list stays editable as text
  under it.

Every change applies live. The layout and variant lists are two settings and
the compositor compiles a keymap after each `Set`, refusing any layout paired
with a variant it does not have. So a change is written as up to three `Set`s:
first the variants cleared wherever a layout changes position, then the
layouts, then the new variants. Writing stops at the first refusal.

Not in the app yet: an indicator of the active layout (in otto-bar, for
example) and translated layout names. The registry's descriptions are English.

### Shortcuts

The keyboard pane's Shortcuts group is one row, "Keyboard shortcuts", with a
**Customise…** button. The button puts up the shortcuts table on a sheet of
its own over the window, as large as the window allows (up to 920 points
wide, 18 points from the window's edges; a short window clips the list of
groups rather than let the table run past the sheet). The sheet holds its title
("Keyboard Shortcuts") over the table, drawn by otto-kit's grouped table
(`otto_kit::components::grouped_table`), master and detail, filling the
sheet (`TableLayout::fill`). At the top of the table is a line on a tinted
band saying how a shortcut is changed ("Click a shortcut, then press the new
keys."), then a search field across the whole table. Under them, on the
left, is the list of groups in the Settings sidebar's style and size, each
with an icon:
Launch, Windows, Tiling, Apps, Workspaces and Exposé, Capture and voice,
Media and brightness, System and Custom. Tiling holds the tiling layout's
commands (TilingToggle, the focus, move, split and resize commands,
EqualizeContainer, FloatingToggle, FocusModeToggle) and is listed with the
Settings sidebar's Tiling glyph; Windows keeps the floating window's
commands (maximise, the half-screen snaps, close) and has a window frame
glyph. A group with nothing in it is not listed. One
group is selected, the first by default, and it stays selected while its
shortcuts are edited. On the right are the selected group's shortcuts in
striped rows: the description at the leading edge and the keys against the
row's far end. Descriptions are set in the body size of a pane row (13
points), one weight up (Medium) so they hold on the stripes; a command's
line under its title is the subheadline size in secondary ink. The rows take
the height the sheet leaves and scroll in a kit scroll pane of their own over
the sheet (`ScrollPane`, as the window's pane scrolls: wheel steps, touchpad
fling, the scrollbar); the window does not commit for a scroll. There is no
column header.

A search matches a shortcut's description, its command, or its keys, as written
(`XF86AudioMute`) or as shown. While it holds something, the list of groups
shows only the groups with a match, the selected group moves to the first of
them when it has none, and the right side shows only the matching rows. A
search that finds nothing says so. Emptying it brings back the group chosen
before.

What a shortcut is called and which group it is in come from a registry of
actions in `otto-settings` (`src/shortcut_actions.rs`): each builtin action
the compositor knows has a label and a group, and a few have a line of
description. Commands the shipped config binds (the launcher, Stash,
dictation) and the roles `open` takes have labels too; any other command
are matched on the program's base name and their arguments, so
`/usr/bin/otto-launcher` is the launcher, in its registry group. Any other
`run` or `open` line is listed under Custom, titled by the application's
desktop entry when the program or id has one ("Open Kitty", looked up through
`otto_kit::desktop_entry` when the table is loaded, never while drawing),
otherwise by "Run" and the program's base name with its arguments ("Run
alacritty --class scratch"). The full command is a second, dimmed line under
the title. Custom is sorted by title. `Workspace N` reads "Go to workspace
N+1". An action the registry does not know is listed under System by its own
name. A shortcut added in the table is listed under Custom by the name it
was given (kept in the app only; see below).

Keys are drawn in the glyphs menus and tooltips use (`otto_kit::app_menu::
Shortcut::glyphs`, reached through `otto_kit::key_combo::glyphs`): ⌃ ⌥ ⇧ ⌘
for Ctrl, Alt, Shift and Super, then the key, with nothing between them
("⌃⇧P", "⌘↩"); ↩ ⇥ ⎋ ⌫ ⌦ ⇞ ⇟ for Return, Tab, Escape, Backspace, Delete, Page
Up and Page Down, and the arrows. Other keys are words or their character:
Space, Home, End, media and brightness keys ("Volume Up"), translated
(`key-name-*`). The pill's text is the menus' shortcut style (Inter Medium,
13 points). Search matches the glyphs and the words ("ctrl" and "⌃" both find
⌃Q).

Each row's keys sit in a quiet pill, the kit's grey button ground, in the
row's own size and weight; a shortcut with no keys reads "none" in its pill, in
secondary ink. The pill is the control: the pointer on it gives it the
button's hover tint, and a press on it puts the line in a listening state.
The pill turns to the accent and reads "Press keys…", then the modifiers held
so far, and the next non-modifier key completes the combination, written the
way the compositor's trigger parser reads it (`Ctrl+Shift+q`,
`Logo+Return`). A second press on the pill stops it. The app holds a
`zwp_keyboard_shortcuts_inhibit_v1` inhibitor on its window while anything
listens, so the compositor's own shortcuts reach it instead of firing, and
otto-kit's Tab focus and Cmd+W close step aside too. Escape on its own backs
out without a change, Backspace on its own clears the line, and a click
anywhere else or the window losing the keyboard stops listening.

A shortcut whose keys differ from the ones Otto ships it with has a small
reset button (an undo arrow) after its pill; the others leave that place
empty, whatever the pointer is doing. It puts back that shortcut's shipped
keys, the same set Restore Defaults uses, going through the same conflict
check as a recording. A shortcut added in the table has no shipped keys, so
it never shows one. There is no context menu on a row.

If the recorded combination is already another line's, nothing changes yet: a
notice under the line, across the row's full width, says which shortcut has
those keys ("⌃Q is used by “Quit app in switcher”."), with Cancel and Replace
under it. Replace moves the keys and leaves the other line unassigned.

Clicking a line selects it. In the footer, at the leading edge, **+** writes
a new line in place, **−** removes the selected line, **Edit…** writes over
the selected line in the form (enabled for a command, an app, or one of
Otto's actions the registry knows), and Restore Defaults
puts back the set the shipped config binds. At the trailing edge, **Done**
(the default button) puts the sheet away; Return does the same. Escape puts
it away too, unless a line is listening or a new line is being written, in
which case it backs out of that first. Changes apply as they are made, so
there is no Cancel.

A double click on a line, anywhere but its keys pill (which records on a
single click), does what Edit… does. Double clicks are counted by
`otto_kit::input::Clicks`, the kit's counter the window's title bar uses too.
Edit puts the form in the line's place, prefilled: its kind, its name (the
title it is listed by), the full command or app, and its keys, with Cancel
and **Save** in place of Add. One of Otto's actions opens with Otto action
chosen and itself on the pop-up button. Save replaces the line (title, action, keys),
taking keys another line has as Add does, and the line keeps its place in
its group's order; a line saved under the title its action already reads as
keeps no name of its own, so it stays in its group. Only one form is open at
a time: **+**, Edit… or a double click drops the one that was open, without
adding or saving it.

**+** selects Custom, scrolls to the top and puts an editable line there, on
an accent tint, in two rows (a grouped-table form line, `Line::Form`). The
first holds a segmented control, Run a command, Open an app or Otto action,
and the name field, which has the keyboard. The second holds the command or
app field, the keys pill (Record; a press listens, as a row's pill does),
then Cancel and Add. For Otto action the first row holds only the kind, and
the command field's place is a pop-up button ("Choose an action…") whose
menu lists every action the registry knows by its label, under a heading per
group (Launch, Windows, Tiling, …), the line's own checked. One menu, made
at startup like every pop-up of the app's (a kit dropdown cannot be made
later), serves whichever form is open. The line is titled by the action's
label, so it has no name field, and once added it is listed in the action's
own group. Add stays dimmed until the line has a title, an
action and keys. Keys another line has are flagged by a notice under the
new line; adding takes them from that line. Add puts the line in Custom,
selected; Cancel or Escape drops it. The three kinds are the config's
`run = { cmd, args }`, `open_default` and `builtin` forms.

The table is read from the compositor once, at startup, through
`ListShortcuts` on `org.otto.Settings`; with no compositor it shows the
shipped set. Edits stay in the app: shortcuts are a keyed collection, which
the settings contract has no identifier for, so nothing is written back yet.

### Agents

The agents pane edits `agents.toml`, the file the otto-agents service reads
when it starts. It shows what runs the sessions (Sessions run in: Automatic,
herdr or Otto, written as `backend`, unset for Automatic, whose detail says
which one Automatic picks, by whether herdr's `hc` is on `PATH`), the default
agent, then one group per configured
agent, titled with its name, holding its harness, command, permission policy,
model, folder and colour. Everything else in an agent's block is edited by hand.

Each group is titled with the agent's id (`id: review`) and opens with a row
labelled with its name, carrying Rename and Remove. The row is keyed by an
identifier rather than its label, since an unsaved agent's id follows its
name. Rename turns that row into a field holding the name until it is
committed or left. New agent, under the list, appends an agent on Claude Code
with permissions `ask` and opens its name. An agent not yet saved takes its id
from its name, kept unique; a saved one keeps its id, since its sessions are
filed under it. Removing the default agent clears `default_agent`, because the
service refuses a default that is not configured. The pane holds at most 32
agents, the number of pop-up menus made when the window opens.

Instructions is a pop-up of the agent files in Otto's plugins, found the way
the service finds them: `$XDG_DATA_HOME/otto/plugins/<plugin>/agents/*.md`
first, then `/usr/share/otto/plugins/`, known by the `name` in each file's
frontmatter. Default comes first and names none, so the harness runs as
itself; then Otto's own, `otto`; then the rest. Picking one rewrites the route
the agent's harness takes to its instructions (see below), and Default writes
no route at all. An agent on a command the pane does not recognise has no
route it knows, and the pick is ignored. When the named file exists, an
Instructions file row shows its path with Open; when it does not, the pop-up's
note says where agent files go. A Configuration file row opens `agents.toml` the same way, handing
both to the application their type opens with by default, resolved through the
same associations Files uses.

The harness is recognised from the command (Claude Code, Codex, OpenCode,
Hermes, pi, or Custom for anything else). Picking another one sets the whole
harness up, not just the command: the command and arguments, the route that
points it at its plugin agent (`skills` and `agent`, or the harness's
environment variable or profile), the `enter` commands and Codex's
`collaboration_mode`. It clears what the old harness left and the model, whose
names differ from one harness to the next, and keeps the plugin agent the block
ran as. The command field underneath edits the command and arguments alone, as
one shell-quoted line.

The pane opens with an Agent service row saying whether the service is
running, stopped, stopped after an error, or not installed, with Start when it
is down and Restart when it is up. The state comes from `systemctl --user
show`, asked every five seconds while the pane is on screen, on a thread of
its own so the draw path never runs a process, and the window is woken when it
changes; a hidden pane asks nothing. Without `systemctl`
the row says it cannot tell, and nothing is asked again; neither that nor a
missing `otto-agents` stops the pane working.

Because the service serves no settings interface and only reads the file at
startup, the pane holds changes rather than applying them as they are made.
Apply writes them, runs `otto-agents plugins install` so every harness
other than Claude Code has its copy of the instructions its agents now name,
then runs `systemctl --user try-restart otto-agents`, so the service reads
them and a stopped service stays stopped. The installer leaves Hermes profiles
for Hermes to make; an agent on Hermes whose profile is missing says so under
its Instructions pop-up, with the `hermes profile create` line to run. Revert throws the held
changes away and reads the files again. Both are dimmed, and take no press,
while nothing is held. One Apply costs one restart however
many values changed, since a restart ends whatever the agents were doing.

The files are read the way the service reads them: `/etc/otto/agents.toml`
then the user's, each top-level key from the last file that sets it and the
agent list from the last file that lists any. Apply always writes the user's
file, and writes only the keys that changed, leaving comments and every other
key as they were. An empty model or folder, or a colour of None, removes the
key. When the agent list came from the system file, the first change to an
agent copies that list into the user's file, since a user file that lists
agents replaces the system list.

### Dictation

The dictation pane edits `$XDG_CONFIG_HOME/otto/dictation.toml`, the file
otto-stt, the launcher and otto-dictate read as each dictation starts (see
[dictation.md](./dictation.md#settings)), so a change applies to the next
dictation and nothing is held for an Apply. Each change writes its one key
with `toml_edit`, leaving comments and keys the pane does not show as they
were; a file that does not parse is left alone. Its intro says that Ctrl+D
dictates in the launcher, and Ctrl+Alt+M (the shipped shortcut for
`otto-dictate toggle`) in other apps, and that with no text field focused
the words go to Ask. `otto-settings --pane dictation` opens on it,
as does `--pane microphone` (its icon), which works in every language.

The models are otto-stt's: `ListModels` on `org.otto.Dictation1` gives Handy's
curated catalogue with what is downloaded, which the pane asks for each time
it is shown (starting otto-stt by bus activation), on a thread of its own. The
first time, that thread stays to follow `DownloadProgress` and
`DownloadFinished`.

- **Model** is a pop-up of the downloaded models, by name, written as
  `model` (a catalogue id), with the model's description as its detail.
  Without one in the file it shows the model otto-stt picks (its `Model`
  property: the recommended one for the language, or one already
  downloaded). When that model isn't on disk the row is a **Download**
  button instead, its detail naming the model and its size; while it
  downloads, the detail says how much of how much and **Cancel** stops it.
  So a first setup is one press.
- **Language** is a pop-up of Automatic (`auto`) and the languages Otto has a
  catalogue for (English, German, Spanish, French, Italian, Japanese, Polish,
  Portuguese, Russian, Ukrainian, Chinese), each by its own name, written as
  `language`. Without one in the file it shows the language a dictation would
  use, the one `LANG` names.
- **Sounds** is a switch for `sounds`: a sound as the microphone opens and
  closes. Off when unset.
- **Dictate with Caps Lock** is the compositor's `input.caps_lock_dictation`,
  on `org.otto.Settings` like any other setting, as the compositor takes the
  key (see [dictation.md](./dictation.md#caps-lock)). Its detail says what
  the key does; when `input.xkb_options` already gives Caps Lock another job
  (`caps:escape`, `ctrl:nocaps`, `grp:caps_toggle`, …) it says the key keeps
  that job instead.
- **Models** lists a short list, in Handy's order: the models downloaded or
  in use, and the first three of at most 1 GB that hear the
  dictation language (any language on Automatic). A last row, "N more models", has **Show**, which
  lists every model on offer, and then **Hide** brings back the short list.
  Each model has its description and download size:
  - not downloaded: **Download**. While it downloads, the detail says how much
    of how much, and **Cancel** stops it. A failed download says why, with
    Download to try again.
  - downloaded: **Use** writes it as `model`, **Remove** deletes it. The one in
    use says so instead.
  - The first model downloaded while the picked one isn't on disk becomes the
    one in use.
  - When otto-stt can't be reached, the group says the speech service isn't
    installed or didn't start, and the Model pop-up is dimmed.
- **Start dictation at login** switches otto-dictate in `[[exec_once]]`, the
  same entry the Lock & Login pane's Start at login list shows, through that
  list's code: off writes `enabled = false` where the entry stands, on drops
  it, or adds the entry when the list has none. It applies at the next login.

### Search

The search pane shows the state of the desktop's file indexer, LocalSearch,
and edits where it looks. Find, Recent and every other file search in Otto are
answered by it (see [search-language.md](./search-language.md)), so this is
where "why doesn't search find my file" gets its answer. The pane is titled
**Search**, after what people want rather than the mechanism behind it, and
`otto-settings --pane search` opens on it.

**File index** comes first: one row saying what the indexer is doing.

- *Up to date*, with the number of files indexed, its digits grouped the way
  the locale groups them (48,210).
- *Indexing*, with how far it has got as a whole percentage (never 100 until
  it is done) and, when the indexer can tell, the time left: whole minutes
  rounded up, or hours from an hour and a half on.
- *Paused*, with a line saying the indexer pauses on low battery or disk
  space, or when an application asks, and carries on by itself.
- *Not running*: installed but not started, with Start, which runs
  `systemctl --user start localsearch-3.service`. The line under it says a
  search starts it too, since its endpoint is D-Bus activatable.
- *Not installed*: the line under it says file search needs the
  `localsearch` package, and every other row of the pane is hidden, since
  there is nothing for them to change.

The status is read from the indexer over D-Bus (`otto_search::index::status`)
every two seconds while the pane is on screen, on a thread of its own so the
draw path never waits on the bus, and the window is woken only when the answer
changes. Polling stops when another pane is selected. The file count is asked
only of an indexer that is already running, since counting would start one
that is not: opening the pane never starts the indexer; Start does. Status,
Start and Re-index are LocalSearch's runtime, asked of it directly; everything
else in the pane is configuration.

Under **What gets indexed**:

- One row per entry of `search.folders`, each with a "−" that sets the list
  without it. `~` and `$HOME` show as Home, LocalSearch's special names
  (`&DESKTOP`, `&DOWNLOAD` and so on) as the folder `user-dirs.dirs` names for
  them, and any other path under the home folder from `~`. Removing the last
  folder is allowed; the list then shows a single Folders row saying nothing
  is indexed, so search will find nothing.
- **Add Folder**, whose Choose… button asks the desktop portal's FileChooser
  for a folder (`directory` set). The folder is appended as `~/…` when it is
  under the home folder and as an absolute path otherwise. A folder already in
  the list, or inside one that is, is not added; the line under the row says
  which listed folder already covers it.
- **Skip code repositories** (`search.skip_code_repositories`) and **Search
  removable drives** (`search.index_removable_drives`), ordinary bound
  switches.
- **Re-index Home** asks the indexer to look at the home folder again
  (`otto_search::index::reindex`), for results that look out of date. It is
  dimmed while the indexer is not running, and the line under it says
  afterwards whether the request reached the indexer.

The three settings are the `[search]` section of Otto's configuration, served
and set through `org.otto.Settings` like any other and applied live. The
compositor pushes them to LocalSearch, whose settings live in the desktop's
settings store under `org.freedesktop.Tracker3.Miner.Files`: `folders` to
`index-recursive-directories` (`~` as `$HOME`, `~/x` made absolute, anything
else as written), `skip_code_repositories` as the presence of `.git` in
`ignored-directories-with-content` (added or removed alone, the rest of the
list kept in order), and `index_removable_drives` to
`index-removable-devices`. It writes with the `gsettings` command on a thread
of its own, so Otto links no GNOME library and the compositor never waits on
it; the tool ships with GLib, which LocalSearch depends on. A push happens at
session start, on a configuration reload that changes one of the keys, and on
each `Set`. Only keys set in some configuration layer are pushed (and the key a
`Set` just changed), and only when LocalSearch holds something different, so a
configuration that never mentions `[search]` never writes the settings store.
When the schema is not installed the push is skipped, with one debug line.

When unset, the schema reports LocalSearch's own defaults (`["~"]`, `true`,
`false`) rather than asking LocalSearch what it holds: a `Get` answered by
spawning a process on the compositor thread would be too dear. A system whose
LocalSearch was configured elsewhere therefore shows the defaults until the
first change from Otto, which then writes the whole list. Folders listed in
`index-single-directories` are LocalSearch's alone and not shown.

### Displays

The displays pane shows every connected output as a proportionally sized
rectangle in a canvas reflecting their arrangement. Dragging a rectangle
changes that output's position; released positions snap to edge alignment with
neighbouring outputs and may not leave an output overlapping another or
disconnected from the arrangement.

Where two rectangles do overlap all the same, a click selects the one on top —
the last one drawn, which is the one the pointer is visibly over. Taking the
first match instead made an overlapped screen unselectable, and since Remove
acts on the selection, unremovable with it.

Selecting an output exposes its resolution, refresh rate, scale, and whether it
is primary. Resolution and refresh rate offer only modes the output actually
advertises: the arrangement and both mode lists are read from `wl_output`,
which carries each output's name, its place in the desktop and every mode its
connector can be driven at. That is the app's display probe — it needs no
privileged access and it follows hotplug. Refresh rates are listed for the
resolution currently selected, since a display does not offer every rate at
every size.

Every change is written to the configuration, keyed by the display, and comes
back next session — the pane is not a set of controls that forget.

Position and primary changes apply immediately. A resolution, refresh rate, or
scale change applies immediately, and must be confirmed by the user within a
short timeout; if it is not confirmed, the previous configuration is restored.
This protects against a mode the display cannot in fact show.

*Today none of them apply immediately: they are persisted and take effect at
the next start, which the app reports. A modeset made from under a running
session cannot be undone if the display does not come back, so the confirm
timeout above has to exist before the live path does.*

A physical display also has a **Subpixel text** pop-up under its refresh rate:
Automatic, RGB, BGR, Vertical RGB, Vertical BGR and Off. It writes the
display profile's `subpixel` key (`displays.named.<connector>.subpixel`) with
`SetOutputSubpixel`: `rgb`, `bgr`, `vrgb`, `vbgr`, or `none` for Off, and
Automatic removes the key, leaving grayscale when fontconfig's `rgba` is
`none` (the user's own switch), else the connector's own report, then
fontconfig's `rgba`, then grayscale. The pop-up shows what the profile sets,
read once at startup with `GetOutputSubpixels`; a value it has no entry for is
shown as written. Its hint says it sharpens text on LCD panels, to try BGR if
letters show coloured edges, and that it applies at the next login. That is
not a placeholder for a live path: an output's subpixel layout is fixed when
the output is created, and Wayland clients learn it only then. The compositor
updates its running configuration as well, so a monitor plugged in later in
the session comes up with the new layout. A virtual display has no such row.

The General pane offers the renderer
(`rendering.renderer`), in a group of its own above Configuration: Vulkan (the default) or OpenGL, the GPU API a login session draws
with. It is a restart setting, and its helper text says it applies to the
login session, that windowed sessions always use OpenGL, and that it takes
effect after the next login. Two cases leave nothing to choose, and the row
then states what Otto draws with instead of offering a menu:

- The compositor serves the setting with `applies_here: false`: this session
  runs on a windowed backend (`--winit`, `--x11`), which always draws with
  OpenGL. The note says so and points to a login session.
- The compositor lists `vulkan` in `unavailable_choices`: either the build
  has no Vulkan renderer, or this session asked for Vulkan and could not bring
  it up on the primary GPU, so it fell back to OpenGL. OpenGL is the only one
  left, and the note says Vulkan isn't available here. A menu never offers an
  unavailable choice, and the compositor refuses one with `Unsupported`: a
  GL-only build asked for Vulkan exits at startup, and a build with it would
  only fall back again.

A login session asked for Vulkan that cannot come up does not exit; it warns
(`otto::udev`) and draws with OpenGL for the whole session, so a wrong choice
here never locks the user out at the greeter.

An output that disconnects while the pane is open disappears from the canvas;
the configuration recorded for it is retained so reconnecting restores it.

A virtual display added from the pane is created on the running compositor and
persisted, so it is a screen the session actually has rather than an entry in
this window that vanishes on quit. It appears in the arrangement straight away
— the compositor's `wl_output` for it arrives asynchronously — and the
placeholder gives way to the probed output once that lands. It is placed clear
of the screens already there rather than over them — the compositor resolves
that, since it is the one that knows where the outputs are.

Removing one takes it away on the compositor too: dropping it from the
arrangement alone would leave it running, and the next probe would put it
straight back. That holds while the entry is still a placeholder as well, the
probe running a frame or two behind the call that created the display: a
display added and removed in the same breath is removed on the compositor,
not just here. Where the
compositor does not serve the settings interface at all, an added display is
local to the window and says so, which is the same bargain the rest of the pane
strikes offline.

The arrangement canvas itself is drawn by the pane rather than as a row, so it
is neither a keyboard stop nor described to assistive technologies: dragging an
output's rectangle is the one thing in the pane that needs a pointer. Every
other control the pane shows — including a display's active and primary
switches, its position fields and the virtual-display buttons — is reachable
from the keyboard.

Per-output settings are stored against a stable identity for that display, so
they follow the display rather than the connector it happens to occupy.

### Where settings are written

Otto's configuration is layered, and the file a change lands in is whichever
layer sits on top — which depends on what exists on the machine rather than on
anything the app can derive. The app shows that path, and offers to open it,
because everything it changes goes there and anything it does not offer is
edited by hand.

## Constraints & Edge Cases

- Two settings clients may set values concurrently; last write wins, and both
  observe the result through the changed signal.
- The app must function when the compositor is running but some settings cannot
  be applied — for example, display settings under a windowed development
  backend. Such settings are shown as unavailable rather than hidden, with the
  reason.
- The app must not require the compositor to be built with development
  features.
- The changed signal must be coalesced: a continuous interaction such as
  dragging a size slider must not produce one persistence write per frame.
  Values apply live during the drag; persistence happens when the interaction
  settles.

  *Partly done: a value the app already holds is never sent, so a drag writes
  once per distinct value rather than once per motion event — and since a
  slider snaps to its schema's step, most of a drag's motions ask for the value
  that is already there. Persistence still happens per accepted set rather than
  on settle, so a drag that crosses many steps still writes many times.*
- Existing in-compositor settings interactions — dragging the dock handle to
  resize, dock context-menu toggles — must go through the same set path, so
  they announce and persist identically. They must not keep private shadow
  copies of configuration state.
- A configuration file that fails to parse must leave the running configuration
  untouched and surface an error, not fall back to defaults.
- Resetting a setting whose value comes from a lower layer must not write an
  empty override.
- Settings that are read once at startup and cannot be re-read (backend
  selection, session-level flags) must be marked restart-required in the schema
  rather than silently failing to apply.
- Display mode changes on the production backend require rebuilding the output's
  scanout surface; the arrangement must survive that rebuild, and windows must
  be re-placed rather than lost when an output's geometry changes.
- Removing the last enabled output must be prevented.
- The locker and greeter are external commands, and a value that does not start
  leaves the user unable to unlock or unable to log in. Both must be validated
  as resolvable executables before being persisted, and offered as a choice
  among detected candidates rather than as free text where possible. A locker
  change takes effect at the next lock rather than needing a restart, so it is
  live; a greeter change takes effect at the next login and is reported as
  requiring a restart.

## Rationale

**The compositor owns the file, the app is a client.** The alternative — the
app writes TOML and the compositor watches for changes — creates two writers
for one file. The compositor already writes it when the dock is resized, so the
race is real rather than hypothetical. Client-only writes also force every
client to re-implement the surgical-merge discipline described under
Persistence, and make "the setting took effect" and "the setting was saved"
independently failable. With a single owner they cannot disagree.

**Reset is distinct from set-to-default.** Otto's configuration is layered.
Writing a default into the top layer permanently pins the value, defeating the
layering. Users expect a reset to mean "stop overriding this".

**Schema is served, not compiled into the app.** The app renders from a
description supplied by the compositor, so labels, ranges, defaults and
restart-required status cannot drift between the two, and a range change needs
no new app build.

**Every pane is bespoke, and the app shows less than the schema does.** A
generic catch-all pane would guarantee nothing is unreachable, but it would put
greeter commands and renderer flags in front of a user looking for their
trackpad settings, and it would grow a new row every time a developer adds a
key. Configuration that only makes sense to someone reading the source is
better served by the TOML file. The cost is accepted deliberately: adding a
user-facing setting means also placing it in a pane.

**Display mode changes are confirmed, position changes are not.** A bad mode
can leave a display showing nothing, and the user cannot then click to undo it.
A bad position is always recoverable.

**Keyboard reach follows the rows, not the settings.** Deriving the focus ring
and the described tree from a row's compositor setting made every row without
one invisible: in Displays, Tab jumped from the refresh-rate pop-up straight to
the scale slider, past the active and primary switches, the position fields and
the virtual-display buttons. A row is now identified by whatever names it — its
setting where it has one, its label otherwise — so what the pane draws and what
the keyboard and a screen reader can reach are the same list.

**A translated label is cropped, not trusted to be short.** Row labels come
from the catalogues, and a translation is as long as its language makes it —
Italian's "Colora le icone come il Dock" against English's "Tint icons like the
dock". Text that overruns its column does not merely look wrong, it draws over
the control beside it, so the layout measures the room rather than assuming the
English fits everywhere. Translators should still keep labels short: an
ellipsis is the floor, not the goal.

**Wallpaper is excluded.** It needs file browsing, thumbnails, per-output
assignment and scaling modes — a different application with a different shape.
The two raw configuration keys are still exposed here so the setting is not
unreachable in the meantime.

## Open Questions

- Should the app be able to change settings for a display that is configured
  but not currently connected?
- Shortcuts are a keyed collection rather than a scalar and do not fit
  `Set(id, value)`; they are excluded from the schema for now and will need
  their own operations. Deferred until the Keyboard pane exists — nothing else
  in the interface depends on the answer.
- Does the schema need to express relationships between settings (one setting
  only meaningful when another is enabled), or is it enough for panes to
  hard-code that?
- Should shortcut bindings be a settings identifier like any other, or their
  own operations on the interface, given they are a keyed collection rather
  than a scalar?
- Is per-output scale a display setting here, given `screen_scale` is currently
  global?
- Search: pausing the indexer lasts only while the process that paused it is
  connected to the bus, so a Pause in the pane would end when the app closes.
  Left out until something can hold a pause for the session.
- Search: the indexer's list of files it failed to read is only available as
  the `localsearch status` command's text. Show it, parsed, or wait for a
  structured source?
- Search: leaving one folder out by writing a `.trackerignore` into it from
  Files, and listing such folders here, needs a way to find them that does not
  walk the whole home directory.
