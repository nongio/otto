# Top Bar

**Status:** draft
**Related specs:** context-menus.md, dynamic-island.md, notification-daemon.md, localisation.md

## Summary

The Top Bar is a persistent, full-width panel anchored to the top edge of the primary output. It provides three functional zones: a left zone showing the active application name and its global menu, a center zone intentionally kept minimal to leave visual space for the Dynamic Island, and a right zone hosting system tray icons and a clock. The bar is a standalone Wayland client application using standard compositor protocols for placement and window tracking.

## Goals

- Display the focused window's application name and global menu in a macOS-style menu bar on the left.
- Present the bar's own strings and its clock format in the user's language. Application names and menu entries come from the applications themselves and are shown as they arrive.
- Host StatusNotifierItem (SNI) tray icons on the right, with tooltips and context menus.
- Show a system clock on the far right.
- Show the battery as a native element reading UPower, with a menu that reports the CPU's frequency and policy and selects a power profile.
- Coexist with the Dynamic Island by leaving the horizontal center of the bar visually unoccupied.
- Remain compositor-agnostic: use only standard Wayland protocols and D-Bus interfaces.
- Support both native Wayland apps (menu via dbusmenu D-Bus) and XWayland legacy apps.
- Respond to theme changes (light/dark) without restart.

## Non-Goals

- Replacing or competing with the Dynamic Island — the bar and island are independent elements occupying different horizontal regions of the screen.
- Hosting notifications or live activities — those belong to the Dynamic Island.
- Embedding full window management controls (workspace switcher, window list) — those are dock/expose concerns.
- Implementing a custom Wayland menu protocol — dbusmenu over D-Bus is sufficient for both Wayland and XWayland clients.
- Publishing the bar's own status (battery, CPU) through SNI — the tray renders an icon and a tooltip, so a percentage sent that way could not be read without hovering. The bar reads UPower directly, as every other panel does.
- Managing the CPU. The bar selects among profiles something else provides; it never writes to `sysfs` itself.

## Behavior

### Placement & Sizing

1. The bar is anchored to the top edge of the screen, full-width, with a fixed height (default 30 logical points, configurable).
2. The bar declares an exclusive zone equal to its height so that maximized windows and layer-shell clients do not overlap it.
3. On multi-output setups, the bar appears on the primary output only (where the Dynamic Island is also shown). A separate, minimal bar (clock + tray only) may optionally appear on secondary outputs.
4. The bar surface uses the `otto-surface-style-unstable-v1` protocol to apply compositor-composited visual properties:
   - **Background blur**: `set_blend_mode(background_blur)` — the compositor blurs content behind the bar surface, producing a frosted-glass effect.
   - **Rounded corners**: `set_corner_radius` applied to the bottom-left and bottom-right corners only (top corners are flush with the screen edge).
   - **Drop shadow**: `set_shadow` with a soft downward offset to lift the bar off the desktop.
   - **Border**: `set_border` with a subtle 1 logical-point separator at the bottom edge using a theme-adaptive color.
5. The bar's background fill color (drawn by Skia onto the surface before compositing) uses a semi-transparent material color from otto-kit's `Theme`, chosen based on the active color scheme.
6. The bar adapts to system light/dark mode by reading `org.freedesktop.appearance color-scheme` from the XDG Settings portal (`org.freedesktop.portal.Settings`). It listens for `SettingChanged` signals and re-applies theme colors within one second. Color scheme values: `0` = no preference (follow otto-kit `Theme` default), `1` = prefer dark, `2` = prefer light. Bar item highlights (hover and open-menu) follow the same scheme: a dark translucent pill in light mode, a translucent white one in dark mode, so the highlight stays legible against the blurred wallpaper either way. Labels and icons stay white on the pill in both.

### Layout: Three Zones

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ [••] [App Name] [File] [Edit] [View] [Help] ··· [island] ··· [icons] [🔋] [clock]│
└──────────────────────────────────────────────────────────────────────────────┘
  ◄── Left zone ──────────────────►         ◄── Right zone ──────────────────►
                                   ◄Center►
```

5. **Left zone** (left-aligned): the Otto mark, then the application name (bold), followed by top-level menu entries (File, Edit, …). Clicking a top-level entry opens the corresponding submenu as a popup.
5b. **The application's name** opens Otto's menu for the focused window: *Minimise*, a separator, *Quit ‹App›*. It is the same whatever the application exports, and is there for an application with no menu of its own. Minimise runs `[con_id=<id>] minimize` and Quit `[con_id=<id>] quit` over `org.otto.Shell1`, naming the window that had focus when the menu opened, since the bar holds the keyboard while its menu is open. Quit closes every window of that application, as the dock's Quit does, so each one can still ask to save. With no window focused (the name reads "Otto") clicking the name does nothing. While the menu is open the name wears the open-menu pill.
5a. **The Otto mark** is the logo's two dots, side by side, in the bar's text colour. It is always there, whatever has focus, and the bar's padding before it counts as part of it, so a click in the screen corner lands on it. Clicking it opens the Otto menu: *About Otto*, a separator, *Settings…*, a separator, *Sleep*, *Restart…*, *Shut Down…*, a separator, *Lock Screen* (showing its shortcut, Ctrl+Alt+Esc), *Log Out*. *Lock Screen* asks logind to lock the session (`LockSession("auto")`), which comes back to the compositor as logind's `Lock` and starts the locker, as `loginctl lock-session` does. *Sleep* sleeps the preferred way (`[power_management] sleep`), and holding Cmd swaps it to *Hibernate* (or back) where the machine can hibernate; *Restart…* and *Shut Down…* ask first. The behaviour is in [lid-power](./lid-power.md#sleep-buttons). When a newer Otto has been released, *New Version Available…* and a separator come first; it opens the release page with `xdg-open`, and only a `https://github.com/` page is ever opened. The bar learns about releases from `update_check_url` in `otto-bar.toml` (empty turns it off): a minute after start and every six hours it asks for `{version, url}`, sending the running version, and compares dotted numbers, ignoring any pre-release suffix. The first check of each ISO week (Monday, UTC) also sends `count=1` and an install age bucket (1 first week, 2 first month, 3 first six months, 4 older), Fedora "countme" style; the week last counted and the first-seen date are kept in `$XDG_STATE_HOME/otto/update-check`, and a week is marked counted only once a request has gone through. A newer release raises no notification and draws nothing in the bar. About and Settings start the settings command (`battery.settings_command`), About with `--pane about`; both are left out when no settings command is configured. Log Out asks first, through otto-islands' system dialog (`org.otto.Dialog1.PresentAccess`, modal): "Log out now?", saying apps will be asked to close first, with *Log Out* and *Cancel*. On *Log Out* the bar runs `logout` over `org.otto.Shell1`. The compositor asks every window to close, as its close button does, and ends the session once all are gone. A window that opens meanwhile is an application asking something, usually whether to save, and the logout waits for as long as it stays open. When the last such prompt goes, the application either closes and the logout carries on, or is still open 3 seconds later, which means the person cancelled, and the logout stands down and leaves the session as it is. Without any prompt, windows still open after 10 seconds stand it down too. Logging out again starts over. Without otto-islands (nobody owns `org.otto.Dialog1`: `ServiceUnknown` or `NameHasNoOwner`) there is nobody to ask, and the bar runs `logout` straight away, which still lets every application close the polite way. Any other failure to ask (a timeout, an error reply, no session bus) logs nobody out: the bar logs it and the session stays as it is. While the menu is open the mark wears the open-menu pill. To an assistive technology it is the menu bar's first item, labelled "Otto", with a popup.
6. **Center zone**: reserved empty space. No content is rendered here to leave visual room for the Dynamic Island.
7. **Right zone** (right-aligned): SNI tray icons (rightmost first), then the keyboard layout indicator, then the network indicator, then the battery indicator, then the clock.

### Active Window Tracking

8. The bar tracks the currently focused window using the `zwlr-foreign-toplevel-management-unstable-v1` Wayland protocol. When focus changes, the bar updates the left zone within one frame.
9. If no window is focused, the left zone shows the desktop/compositor name without any menu entries. That covers an empty workspace, the last window closing or being minimised, and the window overview: the compositor announces a `focus` event with a null container whenever it clears the keyboard focus, and the bar drops the menu it was showing.
9a. The name and the menu titles arrive separately (the name from `zwlr_foreign_toplevel_manager_v1`, the menu from `org.otto.Shell1`), in either order. Each replaces only its own part of the left zone, so the name is never left showing the previous application beside the new one's menus.
10. The application name shown is derived from the `app_id` of the focused toplevel (mapped to a human-readable name via the desktop entry database).

### Global Menu (Left Zone)

11. Menu data is sourced via the `com.canonical.dbusmenu` D-Bus interface. The bar looks for the menu at the well-known bus name registered for the focused window.
11a. Registrations with the bar's `com.canonical.AppMenu.Registrar` are keyed by the registering connection and the window id. `UnregisterWindow` removes only the caller's own registration; when two connections register the same window id, the later one is used; and a connection that leaves the bus takes all of its registrations with it, so a crashed app leaves no menu behind.
12. The bar queries the menu structure once per focus change and caches it. It listens for `ItemsPropertiesUpdated` and `LayoutUpdated` signals to refresh the cache incrementally.
13. Clicking a top-level menu entry renders a dropdown popup as a new layer-shell surface (`overlay` layer) positioned below the bar at the correct horizontal offset. The popup is managed by the context menu system (see context-menus.md for detailed menu behavior).
13a. The left zone behaves as one menu bar. Clicking the item whose menu is open (the Otto mark, the application's name or a menu title) closes it. While any of its menus is open, moving the pointer onto another of those items opens that item's menu in its place, without a click.
13b. A click in an application's dropdown goes to the application whose menu the dropdown was built from, never to whichever menu is current when the click lands. A dropdown still being fetched when the bar's menu changes to another window's (or another address) is dropped, and an open one closes.
14. Keyboard navigation within a menu follows standard conventions: arrow keys move selection, Enter activates, Escape closes. The bar requests keyboard grab from the compositor while a menu is open. Submenus do not request a grab; the root menu retains focus throughout the entire menu tree.
15. When a submenu is opened or the pointer moves between menu depths, only one item is selected across the entire menu tree. If a submenu is visible, parent menu items are not highlighted.
16. If no dbusmenu is registered for the focused app, the left zone shows only the application name with no menu entries.
16a. The `topbar.show_app_menu` setting (Settings, Top bar, "Show application menus", on by default) turns the global menu off. While it is false the left zone shows only the application name, an open application menu closes, and the bar releases the `com.canonical.AppMenu.Registrar` name, so applications that look for a registrar keep the menu bar in their own window. The bar reads the setting before it first asks for the name, so a bar starting with the menu off never claims it. Turning the setting back on claims the name again and fetches the focused window's menu.
17. Menu entries support: labels, icons, keyboard shortcuts (displayed right-aligned), separators, checkboxes, radio groups, and submenus. A `checkmark` or `radio` entry (`toggle-type`) that is on (`toggle-state` 1) shows a check before its label; a menu with any such entry keeps room for the check on every row, so the labels stay in line.
17a. Otto's own applications serve their menus with `otto_kit::app_menu`: `com.canonical.dbusmenu` on a session-bus connection of their own, pointed at from the window with `org_kde_kwin_appmenu`, which reaches the bar as `otto_appmenu`. Studio and Files are the first.
18. Disabled menu entries are rendered at reduced opacity and do not respond to activation.

### System Tray — StatusNotifierItem (Right Zone)

19. The bar implements the `org.kde.StatusNotifierHost` D-Bus role and monitors `org.kde.StatusNotifierWatcher` for icon registrations.
20. Each registered SNI item is rendered as an icon in the right zone. Icons are ordered by registration time, newest leftmost.
21. Tray icon images are fetched via the SNI `IconPixmap` or `IconThemePath`/`IconName` properties. A fallback generic icon is shown if none is available.
22. On hover, a tooltip is shown below the tray icon, sourced from the SNI `ToolTip` property.
23. Left-click on a tray icon opens the dbusmenu context menu via `ContextMenu(x, y)` and renders it using the context menu system. Context menu behavior (selection, submenus, keyboard/mouse navigation) follows context-menus.md. Right-click calls the SNI `Activate(x, y)` method (typically raises the application window).
24. Middle-click calls the SNI `SecondaryActivate(x, y)` method.
25. The bar listens for `NewIcon`, `NewStatus`, and `NewToolTip` signals to update icons without polling, and for dbusmenu's `LayoutUpdated` and `ItemsPropertiesUpdated` to keep each item's menu current. A burst of those signals — applets send the two back to back, and nm-applet sends several pairs during a scan — is answered with one `GetLayout`, 100 ms after the first. The refetched layout replaces the cached one, so the next open is current, and an open menu for that item is refreshed in place (see context-menus.md, Live Updates).
25a. An item's watchers (its SNI signals and its menu's) live as long as its registration. When the item's owner leaves the bus they stop, and a property fetch still in flight for it does not bring the icon back. An item that registers again keeps them, except that a changed `Menu` path gets a watcher on the new path and the old one stops. A refetched layout is cached only on the item and menu path it was fetched for.
26. Icons with `Status = Passive` may be hidden by user configuration (hidden icons tray, revealed on click of a chevron button).

### Battery (Right Zone)

27. The battery indicator is drawn by the bar, from UPower's `DisplayDevice` — the aggregate device, so a machine with two cells reports one figure. Where UPower is not running, the percentage and charge state come from `/sys/class/power_supply`, without a time estimate, which sysfs does not carry.
28. It draws as an outline that fills left to right in proportion to the charge, with a cap on the positive terminal, a bolt over the middle while charging, and a plug while on the charger but not charging — full, or held at a charge limit (UPower's pending-charge, sysfs `Not charging`). The fill is green above the low level, amber below it, red below the critical level; all three levels and colours are configurable, as is whether the fill is coloured at all.
29. The percentage is written inside the glyph by default, beside it or not at all. When written inside it carries a halo in the background colour, because the digits cross the boundary between the fill and the empty track.
30. On a machine with no battery the indicator is not drawn. `show` overrides this in both directions.
31. Readings are taken on UPower's property-change signals and on an interval; a reading that would draw the same glyph does not repaint. The percentage is compared as a whole number, which is the precision the indicator shows.
32. Clicking the indicator opens a menu reporting the battery's percentage and its state: time remaining on battery, time until full while charging (or just "charging" until UPower has an estimate), fully charged, or plugged in but not charging. It also reports the CPU's average and peak frequency across all cores, and its governor. Each of the three is individually configurable. The CPU figures are read when the menu opens, not polled: `scaling_cur_freq` changes faster than a menu could usefully show.
33. The menu lists selectable power profiles from the first backend that applies: commands configured as `[[battery.profiles]]` when there are any (unless `profile_backend` asks for power-profiles), then power-profiles-daemon over D-Bus (under either of its two names), then the kernel's governors read-only. A configured entry is check-marked when its stated `governor` or `epp` matches the live one; an entry stating neither is never check-marked. The read-only listing is shown disabled, so the menu still reports what the CPU is set to on a machine where nothing can change it. While the menu is open it follows changes: the tick moves when a profile switch lands and the charge line updates; the frequencies keep the values read when it opened.
34. To an assistive technology the indicator is a button with a popup, labelled with the percentage and time remaining, and announced politely as it changes.

### Keyboard Layout (Right Zone)

35. The keyboard layout indicator is drawn by the bar from what the compositor reports on `org.otto.Shell1`: `GetInputs` when the bar starts, or when the compositor's bus name appears, and the `InputChanged` signal for every switch and every change to the configured layouts. The shapes are sway's `GET_INPUTS` and `input` event; the bar reads the keyboard entry's `xkb_layout_names`, `xkb_active_layout_index`, and two Otto fields, `otto_layout_codes` and `otto_show_in_bar`. Nothing is polled.
36. It is drawn only while `otto_show_in_bar` is true, which is the `input.show_layout_in_bar` setting (Settings, Keyboard, "Show in the bar", off by default), and there are at least two layouts. Turning the setting off hides it at once, and closes its menu if open.
37. It draws as a keycap: a rounded outline, the height of the battery glyph, holding the active layout's XKB name in capitals, at most three characters (`US`, `IT`). A compositor that sends no codes gets the first letters of the full name instead. It is never a flag: a layout is a language, not a country.
38. Clicking it opens a menu listing every layout by its full name, the active one check-marked, then a separator and "Keyboard Settings…", which starts the settings command (`battery.settings_command`) with `--pane keyboard`. Picking a layout runs `input type:keyboard xkb_switch_layout <index>`; the tick moves when the compositor announces the switch, not before. While open the menu follows changes the same way.
39. To an assistive technology the indicator is a button with a popup, labelled with the active layout's full name, and announced politely as it changes: a switch made with a key combination is otherwise silent.

### Network (Right Zone)

39a. The network indicator, its menu and the Network pane behind it are specified in [network.md](network.md). It is shown while the `topbar.show_network` setting (Settings, Top bar, "Show network status in the top bar", on by default) is true and NetworkManager reports a Wi-Fi or Ethernet device; otherwise it takes no room. It opens Settings with `--pane network` through the settings command (`battery.settings_command`).

### Sound (Right Zone)

39b. The sound indicator and its menu are specified in [audio-routing.md](audio-routing.md#the-top-bar-sound-menu). It sits before the network indicator. It is shown while the `topbar.show_sound` setting (Settings, Top bar, "Show sound in the top bar", on by default) is true and a PipeWire server answers; otherwise it takes no room. While any app records from a microphone it is a red microphone instead, shown whatever the setting says, and the menu opens on a Recording section naming the apps. Its last row, "Open Mixer…", opens the Mixer app (`otto-mixer`), which starts on its Mixer section. Each app row has an output picker; choosing an output moves the app's streams at once. The state comes from the PipeWire graph through `otto-audio-graph`, followed live on a thread of its own; the bar redraws only when what the indicator or the open menu shows changes. Clicking it opens the menu, scrolling over it changes the default output's volume in 5 % steps, and a middle click mutes and unmutes it. While the menu is open it follows the graph in place, and is shown again at its new size when rows come or go.
39c. To an assistive technology the sound indicator is a button with a popup, labelled with the default output's volume and name ("Sound, 45%, Built-in Audio Analog Stereo", or "Sound muted, …"), or, while apps record, with who records ("Microphone in use by Firefox"), and announced politely as it changes.

### Clock (Right Zone)

39c. The notifications bell sits before the sound indicator. It is shown while the `topbar.show_notifications` setting (Settings, Notifications or Top bar, "Show in the top bar", off by default) is true; otherwise it takes no room. While `notifications.do_not_disturb` is on it is dimmed and struck through. Its menu has **Do Not Disturb**, ticked while on, which writes the setting through `org.otto.Settings`, and, when a settings command is configured, **Notification Settings…**, which opens Settings on the Notifications pane. The bar follows both settings through `Changed`, and an open menu moves its tick in place. To an assistive technology it is a button with a popup, labelled "Notifications" or "Notifications, Do Not Disturb on".

40. The clock displays the current local time. Its format is, in order: the `topbar.clock_format` setting (Settings, Top bar, "Format") when it is not empty; else `clock_format` in the bar's own configuration file; else the one the active locale's catalogue carries — weekday, day, month and a 24-hour time in most locales, a 12-hour time with the month first in `en-US` (see localisation.md). A format chrono cannot render is skipped for the next one, and `%H:%M` is the last resort, so a typo never takes the clock down. Whether seconds are shown follows from the format, and it changes how often the bar redraws.
40a. The clock is drawn only while the `topbar.show_clock` setting (Settings, Top bar, "Show date and time", on by default) is true. Hidden, it takes no room: the battery, or whatever comes next, moves up to the bar's edge padding with no gap left behind, the panel shrinks to fit, and the clock leaves the accessibility tree.
40b. The bar reads both settings from `org.otto.Settings` when it starts, or when the compositor's bus name appears, and reads them back whenever the `Changed` signal names either one. A change applies at once. Without a compositor serving the interface, the clock is shown in the file's or the locale's format.
41. Clicking the clock opens a calendar popup (future milestone; not in initial implementation).

### Animations & Visual Behavior

42. When a new SNI icon registers, it slides in from the right with a spring animation.
43. When an SNI icon deregisters, it fades out and the remaining icons slide to close the gap.
44. Menu entry highlight uses a rounded-rect fill with spring-based scale feedback on press.
45. Menus open with a fade-in + slight upward slide. Menus close with a fade-out.
46. The right panel width animates smoothly when tray icons are added or removed, using an exponential ease-out interpolation. On the first frame after creation, the width snaps to the content-driven target without animating.

## Constraints & Edge Cases

- **No focused window:** Show compositor/desktop name, no menu entries. Tray and clock remain visible.
- **App has no dbusmenu:** Show only app name, no menu entries. Do not show an empty menu bar.
- **SNI watcher absent:** Tray section is hidden. The bar must not crash — re-probe every 30 seconds.
- **Menu root changes while open:** Close the current open menu and re-fetch before re-opening.
- **User clicks away while a menu is open:** Whether the click lands on a window, the desktop, or the dock, the compositor takes the keyboard from the bar and the bar closes every open menu on `wl_keyboard.leave`, releasing its keyboard grab. A click on the open menu itself does not count as clicking away, even where the menu overlaps a window.
- **HiDPI / fractional scaling:** The bar must render at the output's native scale. All sizes are in logical points; the bar converts to physical pixels using the output's *fractional* scale (`wp_fractional_scale_v1`), not the integer buffer scale — on a 1.5x output the integer scale is 2, and sizing by it pushes the panels past their exclusive zone and over the window below. Until the surface's preferred scale arrives, the scale is the first output's, read at startup; when the preferred scale lands and differs, the panels' surface-style geometry is re-applied at it.
- **Theme change:** Re-apply colors within one second without restarting. Use the color-scheme D-Bus portal (`org.freedesktop.portal.Settings`) to track system theme.
- **Language change:** Unlike the colour scheme, the language is fixed for the life of the process and takes effect at the next start of the bar (see localisation.md).
- **Multiple monitors:** Primary-output bar shows all three zones. Secondary-output bars (if enabled) show only tray + clock.
- **Right-to-left locales:** Zone order reverses (right zone on left, left zone on right). Menu popup alignment mirrors accordingly.

## Rationale

- **External Wayland client (not embedded in compositor):** Makes the bar replaceable, testable in isolation, and free of compositor coupling. Standard protocols (layer-shell, foreign-toplevel, dbusmenu, SNI) provide all necessary integration surface.
- **dbusmenu over a custom Wayland protocol:** dbusmenu is already implemented by GTK, Qt, and Electron apps on Linux. A custom Wayland menu protocol would require patching all toolkits.
- **Compositor-side focus tracking via zwlr-foreign-toplevel-management:** This protocol provides reliable, race-free focus events and app_id without requiring any cooperation from the client app.
- **Center zone reserved for Dynamic Island:** The Dynamic Island spec places a pill in the top-center. Keeping the bar center empty avoids visual clutter and text-behind-pill rendering artifacts.
- **SNI over Wayland tray protocols:** No stable Wayland tray protocol exists. SNI (via D-Bus) is the de-facto standard supported by virtually all Linux desktop apps.
- **Context menu system:** Both global menus (left zone) and tray icon context menus (right zone) use the shared context menu component, which ensures consistent keyboard and mouse behavior, submenu handling, and focus management across the topbar.

## Open Questions

- Should the bar appear on secondary outputs at all, and if so what content?
- Should "passive" SNI icons be hidden by default or shown? What triggers the reveal chevron?
- How should the bar coordinate its exclusive zone with the Dynamic Island's vertical offset? The island floats on top of the bar; the bar's exclusive zone height may need to be taller than the bar itself to account for the island's expanded state.
- Should the clock include a calendar popup in the initial implementation or defer to a later milestone?
- How should the bar handle apps that register a dbusmenu but the bus name goes away while the menu is open?
