# Otto — British English
#
# This is the source catalogue: the only file guaranteed to carry every key.
# Every other locale mirrors it, except en-US, which is a sparse overlay
# holding only the spellings and formats that differ.
#
# Conventions the translations follow:
#   - Menu items and commands are in macOS-style title case in English. Most
#     other languages use sentence case; follow local practice, not English's.
#   - Settings rows and group headings are in sentence case.
#   - Short labels and `detail` lines carry no terminal full stop.
#   - Otto states facts. It does not instruct, apologise or exclaim.


## Shared
##
## Buttons and commands that appear in more than one place. Keep them short —
## several sit in fixed-width buttons.

common-open = Open
common-save = Save
common-cancel = Cancel
common-add = Add
common-remove = Remove
common-quit = Quit
common-cut = Cut
common-copy = Copy
common-paste = Paste
common-rename = Rename
common-delete = Delete
common-replace = Replace
common-move = Move


## Dock
##
## The dock's context menus. "Dock" is a product noun and stays untranslated.
## A tick prefixes the label when the setting is on; it is part of the string
## so the tick and the text can be reordered together if a language needs it.

dock-auto-hide = Auto-hide
dock-auto-hide-on = ✓ Auto-hide
dock-magnification = Magnification
dock-magnification-on = ✓ Magnification
dock-position-bottom = Bottom
dock-position-bottom-on = ✓ Bottom
dock-position-left = Left
dock-position-left-on = ✓ Left
dock-position-right = Right
dock-position-right-on = ✓ Right

# Shown on an app's icon when the app is not running.
dock-open = Open
# Pins an application to the dock so it stays after it quits.
dock-keep-in-dock = Keep in Dock
dock-keep-in-dock-on = ✓ Keep in Dock
dock-quit = Quit


## Settings — pane names
##
## The sidebar of the settings application. These are short by necessity: the
## sidebar does not grow to fit them.

settings-pane-general = General
settings-pane-appearance = Appearance
settings-pane-displays = Displays
settings-pane-network = Network
settings-pane-dock = Dock
settings-pane-top-bar = Top bar
settings-pane-tiling = Tiling
settings-pane-keyboard = Keyboard
settings-pane-pointing = Trackpad & Mouse
settings-pane-sound = Sound
settings-pane-power = Power
settings-pane-lock-and-login = Lock & Login
settings-pane-search = Search
settings-pane-agents = Agents
settings-pane-about = About
# The search field over the sidebar, and the line its list shows when
# nothing matches. $query is what was typed.
settings-sidebar-search = Search
settings-sidebar-search-none = No settings match “{ $query }”
settings-group-about-machine = About this computer
settings-about-version-line = Version { $version }
settings-about-computer-name = Computer name
settings-about-os = Operating system
settings-about-kernel = Kernel
settings-about-processor = Processor
settings-about-memory = Memory
settings-about-memory-gb = { $size } GB


## Settings — General

settings-group-appearance = Appearance
settings-colour-scheme = Colour scheme
settings-accent-colour = Accent colour
settings-rounded-corners = Rounded corners
settings-frosting = Frosting
settings-frosting-detail = The translucent, blurred material behind the dock, the bar and the desktop's panels
settings-window-controls = Window controls
settings-maximize-button = Maximize button
settings-maximize-button-detail = Show the zoom dot; a double click on the titlebar zooms either way
settings-font = System font
settings-gtk-theme = GTK theme

settings-group-desktop = Desktop
settings-background-colour = Background colour
settings-background-image = Background image
settings-background-image-detail = Chosen through the desktop portal's file picker
settings-background-layout = Layout
settings-background-zoom = Zoom
settings-background-position-x = Position across
settings-background-position-y = Position down
settings-background-position-detail = Or click the part of the picture to keep in view
settings-desktop-widget = Background widget
settings-desktop-widget-needs-ewwii = Needs ewwii, which isn't installed
# { $folder } is a path such as ~/.config/otto/widgets/ewwii.
settings-desktop-widget-detail = Drawn by ewwii. Add your own widgets in { $folder }
# Stands in for the wallpaper thumbnail when the file cannot be decoded.
settings-background-image-unavailable = Cannot be shown
settings-show-desk = Show files on the desktop
settings-show-desk-detail = The files in your Desktop folder, behind the windows

settings-group-desk = Desk
settings-group-side-canvas = Side canvas
settings-canvas-show-in-expose = Show in Exposé
settings-canvas-show-in-expose-detail = The side canvas stays at the right of Exposé. Off, it fades out while Exposé is open
settings-desk-folder = Folder
settings-desk-folder-default = Your Desktop folder
settings-desk-choose-folder-title = Choose a Folder for the Desk
settings-desk-layout = Size and position
settings-desk-layout-edit = Edit…
settings-desk-layout-reset = Reset
settings-desk-layout-fill = Fills the screen. Edit shows handles on the desk to drag it into place
settings-desk-layout-placed = Placed by hand. Reset makes it fill the screen again
settings-desk-icon-size = Icon size
settings-desk-arrange = Arrangement
settings-desk-arrange-grid = Sorted grid
# Icons stay where they are dragged, snapped to the grid.
settings-desk-arrange-free = Free
settings-desk-arrange-detail = Sorted grid keeps the icons in order. Free leaves each one where you drop it, snapped to the grid
settings-desk-overflow = When icons don’t fit
settings-desk-overflow-scroll = Scroll
# A tile in the last cell that opens the rest in a panel above the windows.
settings-desk-overflow-stack = Show in overlay
settings-desk-overflow-detail = Scroll moves the grid. Show in overlay keeps the rest in the last cell and opens them above the windows

settings-group-pointer-and-icons = Pointer & icons
settings-cursor-theme = Cursor theme
settings-cursor-size = Cursor size
settings-icon-theme = Icon theme

settings-group-app-menu = Application menus
settings-show-app-menu = Show application menus
settings-show-app-menu-detail = Beside the name of the application in use. Applications opened while this is off keep the menu in their own window

settings-group-clock = Clock
settings-show-clock = Show date and time
settings-show-clock-detail = At the right end of the top bar
settings-clock-format = Format
settings-clock-format-detail = Any strftime format works too, as clock_format under [topbar] in the configuration file
settings-clock-format-automatic = { $preview } (language default)

settings-group-window-switcher = Window switcher
settings-follow-cursor = Show on the pointer's display

settings-group-language = Language
settings-display-language = Display language

settings-group-configuration = Configuration
settings-configuration-file = Configuration file
# Shown in place of the file's path when the compositor does not answer.
settings-configuration-file-unknown = not known — the compositor is not answering


## Settings — Displays

settings-display-active = Active
settings-display-active-detail = An inactive display keeps its place in the arrangement
settings-display-primary = Use as primary
settings-display-primary-detail = The dock and the bar live on the primary display
settings-display-x-position = X position
settings-display-y-position = Y position
settings-display-x-position-detail = Top-left corner in the desktop's coordinate space
settings-display-width = Width
settings-display-width-detail = Pixels. A headless output can be any size
settings-display-height = Height
settings-display-refresh = Refresh rate
settings-display-refresh-detail = Hertz — how often the stream is fed a frame
settings-display-resolution = Resolution
settings-display-scale = Display scale
settings-display-scale-detail = Applies at the next login. The desktop does not reflow live
# Per display: whether text is antialiased along the panel's red, green and blue
# stripes. BGR is the fix most often needed, so the hint names it.
settings-display-subpixel = Subpixel text
settings-display-subpixel-detail = Sharpens text on LCD panels. If letters show coloured edges, try BGR. Applies at the next login
settings-display-subpixel-vrgb = Vertical RGB
settings-display-subpixel-vbgr = Vertical BGR
settings-display-subpixel-off = Off
settings-renderer = Renderer
settings-renderer-detail = Applies to the login session. Windowed sessions always use OpenGL. Takes effect after you log in again.
settings-renderer-no-vulkan-detail = Vulkan isn't available here, so Otto draws with OpenGL.
settings-renderer-windowed-detail = Windowed sessions always use OpenGL. Change this from a login session.

# Shown when the compositor reports no outputs at all.
settings-display-none = No displays
settings-display-none-detail = The compositor is not driving any output
# Under the display arrangement canvas, explaining what clicking one does.
settings-arrangement-hint = Click a display to change its settings below

settings-virtual-displays = Virtual displays
# $count is how many headless outputs exist. These are streamed to other
# machines rather than shown on a panel.
settings-virtual-displays-detail =
    { $count ->
        [one] { $count } headless output, streamed over PipeWire. Remove takes away the selected one
       *[other] { $count } headless outputs, streamed over PipeWire. Remove takes away the selected one
    }
# Pill on a row whose setting the compositor cannot apply until it restarts.
# Kept short: it is drawn inside a badge beside the row's label.
settings-restart-required = Restart required


## Settings — Dock

settings-dock-size = Size
settings-dock-position = Position on screen
settings-dock-autohide = Automatically hide
settings-dock-magnification = Magnification
settings-group-magnification-and-icons = Magnification & icons
settings-dock-magnification-amount = Magnification amount
settings-dock-tint-icons = Tint icons
settings-switcher-colorize-icons = Tint switcher icons
settings-dock-icon-tint = Icon tint
settings-dock-icon-tint-strength = Icon tint strength


## Settings — Tiling

settings-tiling-intro = A tiled workspace fills the screen with its windows, side by side. These are the defaults; a workspace can override its gaps.
settings-tiling-decoration = Tiled window decoration
settings-group-tiling-gaps = Gaps
settings-tiling-inner-gap = Between tiles
settings-tiling-outer-gap = Around the tiles
settings-tiling-smart-gaps = Drop the gaps for a lone tile
settings-group-tiling-keyboard = Keyboard
settings-tiling-resize-step = Resize step
settings-group-tiling-animation = Animation
settings-tiling-layout-duration = Layout change
settings-tiling-layout-bounce = Layout bounce
settings-tiling-mode-duration = Entering tiling mode
settings-tiling-mode-bounce = Tiling mode bounce


## Settings — Keyboard

settings-key-repeat-delay = Key repeat delay
settings-key-repeat-rate = Key repeat rate
settings-press-and-hold-accents = Accents on hold
settings-group-input-source = Input source
settings-xkb-layout-nth = Layout { $n }
settings-xkb-layout-default = System default
settings-xkb-layout-remove = Remove this layout
settings-xkb-layouts = Layouts
settings-xkb-layouts-detail = Up to four, in order. The first is the one a session starts on.
settings-xkb-variant = Variant
settings-xkb-variant-standard = Standard
settings-xkb-switch = Switch layouts with
settings-xkb-switch-detail = The keys that move to the next layout.
settings-xkb-switch-none = Nothing
settings-xkb-show-in-bar = Show in the bar
settings-xkb-options = Options
settings-group-shortcuts = Shortcuts
# Names of keys in a shortcut, shown after the modifier symbols.
key-name-ctrl = Ctrl
key-name-alt = Alt
key-name-shift = Shift
key-name-super = Super
key-name-return = Return
key-name-tab = Tab
key-name-page-up = Page Up
key-name-page-down = Page Down
key-name-backspace = Backspace
key-name-delete = Delete
key-name-home = Home
key-name-end = End
key-name-space = Space
key-name-escape = Esc
key-name-brightness-up = Brightness Up
key-name-brightness-down = Brightness Down
key-name-volume-up = Volume Up
key-name-volume-down = Volume Down
key-name-mute = Mute
key-name-mic-mute = Mic Mute
key-name-play = Play
key-name-pause = Pause
key-name-next-track = Next Track
key-name-previous-track = Previous Track
key-name-stop = Stop
# The shortcuts table in the Keyboard pane and its New Shortcut sheet.
settings-shortcuts-title = Keyboard Shortcuts
settings-shortcuts-done = Done
settings-shortcuts-row = Keyboard shortcuts
settings-shortcuts-row-detail = The keys that launch apps, move windows and more.
settings-shortcuts-customise = Customise…
settings-shortcuts-search = Search shortcuts
# Above the shortcuts table: how a shortcut is changed.
# Where a shortcut has no keys. Lower case: it reads as a value.
settings-shortcuts-unset = none
settings-shortcuts-listening = Press keys…
settings-shortcuts-none = No shortcuts yet
settings-shortcuts-no-match = Nothing matches that search
settings-shortcuts-restore = Restore Defaults
# $keys is a combination drawn as symbols, $action the label of the
# shortcut that has it now.
settings-shortcuts-conflict = { $keys } is used by “{ $action }”.
settings-shortcuts-replace = Replace
settings-shortcuts-name = Name
settings-shortcuts-kind-run = Run a command
settings-shortcuts-kind-open = Open an app
settings-shortcuts-kind-action = Otto action
settings-shortcuts-command = Command
settings-shortcuts-app = App
settings-shortcuts-record = Record
settings-shortcuts-add-line = Add
settings-shortcuts-edit = Edit…
settings-shortcuts-choose-action = Choose an action…
settings-shortcuts-draft-conflict = { $keys } is used by “{ $action }”. Adding this shortcut takes it over.
# browser, terminal, files and firefox.desktop are literal values: keep them.
# The groups the shortcuts table lists actions under.
settings-shortcuts-group-launch = Launch
settings-shortcuts-group-windows = Windows
settings-shortcuts-group-tiling = Tiling
settings-shortcuts-group-apps = Apps
settings-shortcuts-group-workspaces = Workspaces and Exposé
settings-shortcuts-group-capture = Capture and voice
settings-shortcuts-group-media = Media and brightness
settings-shortcuts-group-system = System
settings-shortcuts-group-custom = Custom
# What each shortcut does, as the shortcuts table lists it.
settings-shortcut-canvas-toggle = Show or hide the side canvas
settings-shortcut-close-window = Close window
settings-shortcut-maximize-window = Maximise window
settings-shortcut-tile-left = Tile window left
settings-shortcut-tile-right = Tile window right
settings-shortcut-tiling-toggle = Turn tiling on or off
settings-shortcut-focus-left = Focus the tile on the left
settings-shortcut-focus-right = Focus the tile on the right
settings-shortcut-focus-up = Focus the tile above
settings-shortcut-focus-down = Focus the tile below
settings-shortcut-move-left = Move window left
settings-shortcut-move-right = Move window right
settings-shortcut-move-up = Move window up
settings-shortcut-move-down = Move window down
settings-shortcut-split-horizontal = Split the next window side by side
settings-shortcut-split-vertical = Split the next window top and bottom
settings-shortcut-grow-width = Make tile wider
settings-shortcut-shrink-width = Make tile narrower
settings-shortcut-grow-height = Make tile taller
settings-shortcut-shrink-height = Make tile shorter
settings-shortcut-equalize = Make tiles the same size
settings-shortcut-floating-toggle = Float or tile window
settings-shortcut-focus-mode-toggle = Switch between floating and tiled windows
settings-shortcut-focus-mode-toggle-detail = Moves the keyboard between the floating windows and the tiled ones
settings-shortcut-next-app = Next app
settings-shortcut-previous-app = Previous app
settings-shortcut-next-window = Next window of this app
settings-shortcut-quit-app = Quit app in switcher
settings-shortcut-quit-app-detail = Quits the app highlighted in the app switcher
settings-shortcut-show-all = Show all windows
settings-shortcut-show-desktop = Show the desktop
settings-shortcut-brightness-up = Brightness up
settings-shortcut-brightness-down = Brightness down
settings-shortcut-volume-up = Volume up
settings-shortcut-volume-down = Volume down
settings-shortcut-mute = Mute
settings-shortcut-play-pause = Play or pause
settings-shortcut-next-track = Next track
settings-shortcut-previous-track = Previous track
settings-shortcut-stop = Stop playback
settings-shortcut-quit = Quit Otto
settings-shortcut-lock = Lock the screen
settings-shortcut-scale-up = Make everything bigger
settings-shortcut-scale-down = Make everything smaller
settings-shortcut-rotate = Rotate the display
settings-shortcut-decorations = Switch who draws title bars
settings-shortcut-decorations-detail = Flips every window between drawing its own title bar and Otto drawing it
settings-shortcut-scene-snapshot = Save a scene snapshot
settings-shortcut-skp-snapshot = Save a render snapshot
settings-shortcut-launcher = Open the launcher
settings-shortcut-find-window = Find a window
settings-shortcut-emoji = Emoji picker
settings-shortcut-stash-add = Add the selection to Stash
settings-shortcut-stash-region = Add a screen region to Stash
settings-shortcut-stash-send = Send Stash to Ask
settings-shortcut-stash-cancel = Clear Stash
settings-shortcut-dictate = Dictate
settings-shortcut-dictate-ask = Ask by voice
settings-shortcut-open-terminal = Open the terminal
settings-shortcut-open-browser = Open the browser
settings-shortcut-open-files = Open Files
# A command or app with no label of its own. $command and $app are
# literal, as the config writes them.
settings-shortcut-run = Run { $command }
settings-shortcut-open = Open { $app }
# $number counts from 1.
settings-shortcut-workspace = Go to workspace { $number }
settings-shortcut-screen = Move the pointer to screen { $number }


## Settings — Trackpad & Mouse

settings-group-trackpad = Trackpad
settings-tap-to-click = Tap to click
settings-tap-and-drag = Tap and drag
settings-drag-lock = Drag lock
settings-click-method = Click method
settings-ignore-while-typing = Ignore while typing
settings-natural-scrolling = Natural scrolling
settings-left-handed = Left-handed
settings-middle-click-emulation = Middle-click emulation
settings-group-pointer = Pointer
settings-tracking-speed = Tracking speed
settings-pointer-acceleration = Acceleration
settings-scrolling-speed = Scrolling speed


## Settings — Sound

settings-interface-sounds = Interface sounds
settings-sound-theme = Sound theme
settings-group-sound-output = Output devices
settings-group-sound-input = Input devices
settings-sound-output-device = Output device
settings-sound-input-device = Input device
settings-sound-volume = Volume
settings-sound-mute = Mute
settings-sound-no-outputs = No output devices
settings-sound-no-inputs = No input devices
settings-sound-unavailable = No sound server answered. Sound needs PipeWire with pipewire-pulse, or PulseAudio, and pactl.
settings-sound-show = Show
settings-sound-view-playback = Playback
settings-sound-view-recording = Recording
settings-sound-view-configuration = Configuration
settings-sound-port = Port
settings-sound-unplugged = unplugged
settings-sound-default = Use as default
settings-sound-profile = Profile
settings-sound-no-playback = No app is playing sound
settings-sound-no-recording = No app is recording sound
settings-sound-no-cards = No sound cards


## Settings — Network

settings-network-reading = Reading the network…
settings-network-unavailable = NetworkManager is not running
settings-network-unavailable-detail = Otto shows and changes the network through NetworkManager. Start it, or use the tools of the network service you run.
settings-network-wifi = Wi-Fi
settings-network-wifi-hard-blocked = Off with the wireless switch on the computer
settings-network-wifi-soft-blocked = Off with airplane mode. Turning Wi-Fi on ends it.
settings-network-current = Network
settings-network-not-connected = Not connected
settings-show-network = Show network status in the top bar
settings-show-sound = Show sound in the top bar
settings-group-network-status = Status
settings-group-network-known = Known networks
settings-network-kind-wifi = Wi-Fi
settings-network-kind-ethernet = Ethernet
settings-network-kind-vpn = VPN
settings-network-state-connected = Connected
settings-network-state-connecting = Connecting…
settings-network-state-disconnecting = Disconnecting…
settings-network-state-disconnected = Not connected
settings-network-state-unplugged = Cable unplugged
settings-network-state-off = Off
settings-network-state-failed = Failed to connect
settings-network-ipv4 = IPv4 address
settings-network-router = Router
settings-network-dns = DNS servers
settings-network-ipv6 = IPv6 address
settings-network-hardware-address = Hardware address
settings-network-limited = Connected, but the internet cannot be reached. A sign-in page may be waiting in your browser.
settings-network-known-none = No saved networks
# Under a saved network's name; the switch beside it is auto-join.
settings-network-known-detail = Join automatically
settings-network-known-in-use = In use · Join automatically
# The button that deletes a saved network.
settings-network-forget = Forget
# The groups and rows of the Wi-Fi tab's link details.
settings-group-network-connection = Connection
settings-network-signal = Signal
settings-network-signal-weak = Weak
settings-network-signal-fair = Fair
settings-network-signal-good = Good
settings-network-signal-excellent = Excellent
settings-network-band = Band
# $band is e.g. "5 GHz", $channel a number.
settings-network-band-value = { $band }, channel { $channel }
settings-network-link-rate = Link rate
settings-network-security = Security
settings-network-security-open = None
settings-network-security-wpa2 = WPA2 Personal
settings-network-security-wpa3 = WPA3 Personal
settings-network-security-enterprise = WPA Enterprise
# The access point's hardware address.
settings-network-bssid = Access point
# $name is the connection's name.
settings-group-network-tcpip = TCP/IP — { $name }
settings-group-network-options = Options — { $name }
settings-network-mac-wifi = Private Wi-Fi address
settings-network-mac-wired = Private address
settings-network-mac-off = Off
settings-network-mac-stable = Fixed for this network
settings-network-mac-random = Changes over time
settings-network-mac-unset = Default
settings-network-mac-preserve = As the device has it
settings-network-mac-detail = Takes effect the next time it connects
settings-network-metered = Metered connection
settings-network-metered-detail = Apps that check it hold back on large downloads
settings-network-metered-auto = Automatic
settings-network-metered-on = On
settings-network-metered-off = Off
settings-network-metered-now = Metered
settings-network-metered-yes = Yes
settings-network-metered-guessed = Yes (guessed)
settings-network-password = Password
settings-network-password-show = Show…
settings-network-password-detail = See it, or share it with a QR code
settings-network-password-reading = Reading the password…
settings-network-password-not-stored = The password isn't stored with this network, so it can't be shown
settings-network-password-enterprise = This network signs in with an account, so there's no password to share
settings-network-password-denied = Not allowed to read this network's password
settings-network-share-body = Point a phone's camera at the code to join this network.
settings-network-share-open = This network has no password. Point a phone's camera at the code to join it.
settings-network-share-too-long = The name and password are too long to fit in a code.
settings-network-share-done = Done
# The pop-up choosing which saved network the TCP/IP rows edit.
settings-network-settings-for = Settings for
settings-network-configure-ipv4 = Configure IPv4
settings-network-configure-ipv6 = Configure IPv6
settings-network-method-dhcp = Automatic (DHCP)
settings-network-method-auto = Automatic
settings-network-method-dhcp-only = Automatic, DHCP only
settings-network-method-manual = Manually
settings-network-method-link-local = Link-local only
settings-network-method-shared = Share this connection
settings-network-method-off = Off
settings-network-router-v6 = IPv6 router
settings-network-address-detail-v4 = With its prefix, such as 192.168.1.20/24
settings-network-address-detail-v6 = With its prefix, such as fd00::20/64
settings-group-network-dns = DNS
settings-network-dns-auto = Automatic DNS
settings-network-dns-auto-detail = Also ask the servers the network offers
settings-network-dns-detail = Asked first. Separate several with commas.
settings-network-dns-search = Search domains
settings-network-dns-search-detail = Added to names without a dot. ~domain only routes it.
settings-network-dns-in-use = Servers in use
# The row holding Revert and Apply.
settings-network-changes = Changes
settings-network-revert = Revert
settings-network-apply = Apply
settings-network-unsaved = Not applied yet
settings-network-applying = Applying…
# $reason is NetworkManager's own message.
settings-network-apply-failed = NetworkManager refused the change: { $reason }
# $family is IPv4 or IPv6.
settings-network-error-no-address = { $family } is set to Manually but has no address.
settings-network-error-bad-address = { $family }: “{ $value }” is not an address with a prefix.
settings-network-error-bad-router = { $family }: “{ $value }” is not a router address.
settings-network-error-address-v4 = An IPv4 address is not complete yet.
settings-network-error-address-v6 = An IPv6 address is not complete yet.
settings-network-error-bad-dns = “{ $value }” is not a DNS server address.
settings-network-error-bad-domain = “{ $value }” is not a domain name.
settings-network-ethernet-no-profile = No wired connection is saved yet. Plug in a cable and NetworkManager makes one.
settings-group-network-vpn = VPN
settings-network-vpn-none = No VPN connections
settings-network-vpn-add = Add a VPN
settings-network-vpn-add-detail = A WireGuard .conf or an OpenVPN .ovpn file
settings-network-vpn-import = Import…
settings-network-vpn-import-title = Import a VPN
settings-network-vpn-import-filter = VPN configurations
settings-network-vpn-import-unknown = Only WireGuard .conf and OpenVPN .ovpn files can be imported
# $reason is nmcli's own message.
settings-network-vpn-import-failed = Not imported: { $reason }
settings-network-vpn-import-no-nmcli = Not imported: nmcli is not installed

## Settings — Power

settings-manage-lid-switch = Handle the lid switch
settings-manage-lid-switch-detail = Otto puts the computer to sleep on lid close instead of logind
settings-on-lid-close = When the lid closes
settings-on-lid-close-detail = Stays awake with an external display or a remote viewer
settings-on-power-button = Power button
settings-sleep = Sleep mode
settings-sleep-detail = For idle, the lid, the power button and the Sleep menu items
settings-sleep-detail-hibernate = Hibernates after { $duration } asleep
settings-sleep-detail-hibernate-unknown = Hibernates after a while asleep, set by the system
settings-sleep-detail-no-hibernate = This computer can't hibernate, so it suspends
settings-group-plugged-in = Plugged in
settings-group-on-battery = On battery
settings-group-sleep = Sleep
settings-screen-off-after = Turn off screen after
settings-sleep-after = Sleep after
settings-hibernate-after = Hibernate after


## Settings — Lock & Login

settings-group-lock = Lock
settings-lock-after = Lock after
settings-lock-screen = Lock screen
settings-lock-screen-detail = Applies the next time the screen locks
settings-lock-screen-arguments = Lock screen arguments
settings-lock-on-suspend = Lock when sleeping
settings-group-login = Login
settings-greeter = Greeter
settings-greeter-detail = Applies at the next login
settings-greeter-arguments = Greeter arguments
settings-group-start-at-login = Start at login
settings-startup-bar = Top bar
settings-startup-bar-detail = The bar along the top of the screen
settings-startup-islands = Dynamic island
settings-startup-islands-detail = Notifications, activities and system dialogs
settings-startup-dictate = Dictation
settings-startup-dictate-detail = Speech to text in any text field
settings-startup-stash = Stash
settings-startup-stash-detail = The card that collects things to ask about in Ask
settings-startup-canvas = Agents panel
settings-startup-canvas-detail = The side canvas a swipe from the right edge brings in
settings-startup-add = Add command
settings-startup-add-detail = Type a command and press Return. Applies at the next login
settings-startup-choose-title = Choose an App or Program
settings-startup-filter-apps = Applications
settings-startup-filter-all = All files
settings-startup-xdg-detail = The entries in ~/.config/autostart and /etc/xdg/autostart. Applies at the next login
settings-startup-apps = Startup apps
settings-startup-apps-otto = Otto only
settings-startup-apps-xdg = Otto + XDG
settings-startup-list = Apps started at login
settings-startup-menu-app = App or program…
settings-startup-menu-command = Command…
settings-startup-open-config = Open config file
settings-lock-never = Never
# A setting's value in text, where a row shows it rather than a control.
settings-value-on = On
settings-value-off = Off
settings-value-empty = None
# Under a row the administrator has locked; the row can't be changed.
settings-locked-by-admin = Set by your administrator
# Under a row that is only ever saved for everyone (the greeter).
settings-saved-for-everyone = Saved for everyone, with an administrator's password
# Under a row whose value differs from the system-wide one. $value is the system-wide value.
settings-overrides-system = Overrides the system-wide setting: { $value }
# The button on such a row: drops your own value so the system-wide one applies.
settings-use-system-setting = Reset
# The last row of a pane, whose button saves the pane's settings for every user.
settings-system-wide-row = For everyone on this computer
settings-system-wide-detail = Make these the settings every user starts with
settings-system-wide-button = Save System-Wide…
# The sheet the button opens. $pane is the pane's name.
settings-system-wide-title = Save { $pane } settings for everyone
settings-system-wide-body = Everyone on this computer starts with these. They can still change them for themselves, unless you lock them.
settings-system-wide-lock = Don't let other users change these
settings-system-wide-save = Save for Everyone
settings-system-wide-waiting = Waiting for an administrator's password…
settings-system-wide-cancelled = Nothing was saved.
# Under the login screen's Background image row when the last change did not go through.
settings-login-background-failed = Couldn't change the login screen background
settings-login-background-not-image = Not a PNG, JPEG or WebP image
settings-login-background-too-large = Larger than 20 MB
# The file picker's filter for pictures.
settings-images-filter = Images
# The auto-lock interval pop-up.
settings-interval-minutes =
    { $count ->
        [one] { $count } minute
       *[other] { $count } minutes
    }
settings-interval-hours =
    { $count ->
        [one] { $count } hour
       *[other] { $count } hours
    }
settings-interval-seconds =
    { $count ->
        [one] { $count } second
       *[other] { $count } seconds
    }


## Settings — Search
##
## The file index Files searches, which LocalSearch keeps. These rows show
## what it is doing and change what it looks at, through the [search] section
## of Otto's configuration.

settings-search-intro = Files searches an index of your files that LocalSearch keeps up to date in the background.
# The row showing what the indexer is doing.
settings-search-index = File index
settings-search-checking = Checking…
# $files is already written with its digits grouped, such as 48,210.
settings-search-idle = Up to date · { $files } files
settings-search-idle-uncounted = Up to date
# $percent is how far through the indexer is, 0 to 99.
settings-search-indexing = Indexing… { $percent }%
# $minutes is the indexer's own estimate, rounded up.
settings-search-indexing-minutes = Indexing… { $percent }% · about { $minutes } min left
settings-search-indexing-hours = Indexing… { $percent }% · about { $hours } h left
settings-search-paused = Paused
settings-search-paused-detail = The indexer pauses on low battery or disk space, and when an app asks it to. It carries on by itself.
# Under a Start button. A search starts the indexer by itself too.
settings-search-stopped = Not running. A search starts it, or you can start it now.
settings-search-start = Start
settings-search-missing = Not installed
# localsearch is the package name; keep it as is.
settings-search-missing-detail = File search needs the localsearch package. Install it, then open this page again.
# What goes between groups of three digits in a count: 48,210. Written as
# a string so a space survives.
settings-search-digit-separator = { "," }
# The heading over the folders, switches and Re-index.
settings-search-looks-in = What gets indexed
settings-search-folders = Folders
# The home folder, in the list of folders the index looks in.
settings-search-folder-home = Home
settings-search-folders-none = None
# The row under the folders, whose button opens a folder picker.
settings-search-add-folder = Add Folder
settings-search-choose = Choose…
settings-search-add-folder-detail = Search looks in each folder and everything inside it
# $folder is the folder just chosen, named as the list names it.
settings-search-folder-duplicate = { $folder } is already in the list
# $folder is the folder just chosen; $parent is the listed folder it is in,
# such as Home.
settings-search-folder-covered = { $folder } is already searched, as part of { $parent }
# Under Folders when the list is empty.
settings-search-folders-empty = Nothing is indexed, so search won't find any files
# The title of the folder picker.
settings-search-choose-folder-title = Choose a Folder to Search
settings-search-picker-failed = Couldn't open the folder picker
# Leaves out folders that hold a .git folder, which is to say code.
settings-search-skip-repos = Skip code repositories
settings-search-skip-repos-detail = Leaves out any folder with a .git folder inside
settings-search-removable = Search removable drives
settings-search-removable-detail = Indexes USB sticks and other drives while they're plugged in
settings-search-reindex = Re-index Home
# The button on the Re-index Home row.
settings-search-reindex-button = Re-index
settings-search-reindex-detail = For when results look out of date. Everything in your home folder gets checked again.
settings-search-reindex-asked = Asked the indexer to check your home folder again. It can take a while.
settings-search-reindex-failed = Couldn't reach the indexer. Is it running?


## Settings — Agents
##
## The agents Ask sends requests to, read from agents.toml. Changes wait for
## Apply, which saves the file and restarts the agent service.

settings-agents-intro = The agents Ask can hand a request to. Permissions decide what happens when one asks to do something, and its folder is everything it can read.
settings-agents-default = Default agent
settings-agents-default-detail = Who a request goes to when you don't pick one
settings-agents-backend = Sessions run in
settings-agents-backend-auto-herdr = In herdr, since it's installed
settings-agents-backend-auto-acp = In Otto, since herdr isn't installed
settings-agents-backend-herdr-detail = Each agent in its own terminal. Claude Code, pi and opencode only
settings-agents-backend-acp-detail = Otto runs every agent itself
settings-agents-backend-auto = Automatic
settings-agents-backend-herdr = herdr
settings-agents-backend-acp = Otto
# The row holding the Revert and Apply buttons.
settings-agents-changes = Changes
settings-agents-revert = Revert
settings-agents-apply = Apply
settings-agents-saved = Everything is saved
settings-agents-unsaved = Not saved yet. Apply writes agents.toml and restarts the agent service.
# $error is the reason, as the system gives it.
settings-agents-failed = Couldn't save: { $error }
# The otto-agents service, which runs the agents; the row shows whether it is
# up, with Start or Restart.
settings-agents-service = Agent service
settings-agents-service-checking = Checking…
settings-agents-service-running = Running
settings-agents-service-stopped = Stopped. Ask can't reach any agent until it starts.
settings-agents-service-failed = Stopped after an error. journalctl --user -u otto-agents says why.
settings-agents-service-missing = Not installed
# The system has no systemctl, so the app can't tell whether the service runs.
settings-agents-service-unmanaged = Can't tell: this system has no systemctl
settings-agents-start = Start
settings-agents-restart = Restart
# The row that opens agents.toml. Its path is shown under it.
settings-agents-file = Configuration file
settings-agents-none = No agents set up
settings-agents-none-detail = Add them to { $path }. The Ask and Agents guide shows how.
# Titles an agent's section. $id is how agents.toml and the agent's sessions
# know it, such as claude.
settings-agent-id = id: { $id }
# The field that replaces that row while the agent is being renamed.
settings-agent-name = Name
settings-agents-rename = Rename
# The row under the list of agents, holding its Add button.
settings-agents-add = New agent
# What an agent is called until it is renamed.
settings-agents-new-name = New agent
# The program an agent runs on: Claude Code, Codex, OpenCode and so on.
settings-agent-harness = Harness
# A harness Settings doesn't recognise, set up by its command alone.
settings-agent-harness-custom = Custom
settings-agent-command = Command
# Which agent file the agent runs as: who it is and how it answers.
settings-agent-instructions = Instructions
# No instructions from Otto: the harness runs as itself, Claude Code as
# Claude Code and so on.
settings-agent-instructions-default = Default
settings-agent-instructions-detail = Agent files live in ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file the agent names, which wasn't found.
settings-agent-instructions-missing = No agent file named { $name }. Put it in ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file; Hermes runs it in a profile of that name, which
# Hermes has to make.
settings-agent-instructions-hermes = Hermes needs a profile for this: run hermes profile create { $name }
# The row that opens the agent file. Its path is shown under it.
settings-agent-instructions-file = Instructions file
settings-agent-permissions = Permissions
settings-agent-permissions-deny = Always refuse
settings-agent-permissions-ask = Ask me
settings-agent-permissions-allow = Always allow
settings-agent-model = Model
settings-agent-folder = Folder
# Under an agent's Folder when none is set. $path is Ask's scratch folder,
# such as ~/.local/state/otto/ask.
settings-agent-folder-unset = Not set: sessions start in { $path }, a scratch folder
settings-agent-folder-detail = The agent can read everything in it
# The tint of an agent's cards in Ask. None keeps the plain material.
settings-agent-colour = Colour
settings-agent-colour-none = None
settings-agent-colour-red = Red
settings-agent-colour-orange = Orange
settings-agent-colour-amber = Amber
settings-agent-colour-yellow = Yellow
settings-agent-colour-lime = Lime
settings-agent-colour-green = Green
settings-agent-colour-teal = Teal
settings-agent-colour-cyan = Cyan
settings-agent-colour-blue = Blue
settings-agent-colour-indigo = Indigo
settings-agent-colour-violet = Violet
settings-agent-colour-magenta = Magenta


## Settings — choices
##
## The options inside pop-up menus. Each belongs to the setting named in its
## key, so the same English word may need different translations in different
## languages depending on what it modifies.

settings-choice-light = Light
settings-choice-dark = Dark
settings-choice-controls-left = Left
settings-choice-controls-right = Right
settings-choice-position-bottom = Bottom
settings-choice-position-left = Left
settings-choice-position-right = Right
settings-choice-clickfinger = Click with fingers
settings-choice-buttonareas = Click in corners
settings-choice-accel-flat = Constant speed
settings-choice-accel-adaptive = Speed follows movement
settings-choice-lid-auto = Sleep
settings-choice-lid-disable-internal = Keep running
settings-choice-power-ignore = Do nothing
settings-choice-power-lock = Lock the screen
settings-choice-power-suspend = Sleep
settings-choice-power-shutdown = Shut down
settings-choice-sleep-suspend = Suspend
settings-choice-sleep-suspend-then-hibernate = Suspend, then hibernate
settings-choice-sleep-hibernate = Hibernate
settings-choice-widget-none = None
settings-choice-widget-calendar = Calendar
# The next two name pages whose text is in English, so they stay as written.
settings-choice-widget-cross-pad = Cross pad
settings-choice-widget-grid-pad = Grid pad
# How a background image fills the screen.
settings-choice-background-fill = Fill screen
settings-choice-background-fit = Fit to screen
settings-choice-background-stretch = Stretch to fill
settings-choice-background-center = Centre
settings-choice-background-tile = Tile
settings-choice-background-span = Span across displays
# The automatic option for a theme that follows the system.
settings-choice-auto = Auto


## Settings — readouts
##
## Units shown beside a slider. $value is already formatted as a number.

settings-readout-percent = { $value }%
settings-readout-pixels = { $value } px
settings-readout-milliseconds = { $value } ms
settings-readout-seconds = { $value } s
# Key repeats per second.
settings-readout-per-second = { $value } / s


## Files — windows

files-window-title = Files
# The Get Info panel's own window.
files-info-window-title = Info


## Files — commands

files-get-info = Get Info
files-open-with = Open With…
files-open-with-window-title = Open With
files-open-with-count =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
files-open-with-mixed = Different kinds of file
files-open-with-search = Search apps
files-open-with-default = Default
files-open-with-other-apps = Other Apps
files-open-with-no-match = No apps match
files-open-with-always = Always use this app for every { $kind }
files-open-with-not-remembered = Opened, but couldn’t save the choice: { $error }
files-new-folder = New Folder
# The desk's background menu: shows the desk's own folder in a Files window.
files-desk-open-in-files = Open in Files
# The desk's background menu: how the icons are laid out. Grid keeps them
# sorted; Free leaves each where it was dropped.
files-desk-arrange = Arrange
files-desk-arrange-grid = Sorted Grid
files-desk-arrange-free = Free
# Puts every icon on the desk back in sorted order.
files-desk-clean-up = Clean Up
files-desk-edit-done = Done
# The desk's overflow tile: the caption under it, and what a screen reader
# says for it. $count is how many items it holds.
files-desk-overflow-caption = More items
files-desk-overflow =
    { $count ->
        [one] 1 more item
       *[other] { $count } more items
    }
files-new-folder-with-selection = New Folder with Selection
# $count is always two or more; the single-item case uses
# files-new-folder-with-selection.
files-new-folder-with-count =
    { $count ->
        [one] New Folder with { $count } Item
       *[other] New Folder with { $count } Items
    }
files-move-to-trash = Move to Trash
# Hands the selected files to the stash balloon, to ask about in Ask.
files-add-to-stash = Add to Stash
files-add-to-sidebar = Add to Sidebar
files-remove-from-sidebar = Remove from Sidebar
files-sidebar-show = Show “{ $place }”
files-sidebar-save-failed = Couldn’t update the sidebar: { $error }
# $count is always two or more; the single-item case uses files-move-to-trash.
files-move-count-to-trash =
    { $count ->
        [one] Move { $count } Item to Trash
       *[other] Move { $count } Items to Trash
    }
files-put-back = Put Back
files-empty-trash = Empty Trash
files-delete-immediately = Delete Immediately
# $count is always two or more; the single-item case uses files-delete-immediately.
files-delete-count-immediately =
    { $count ->
        [one] Delete { $count } Item Immediately
       *[other] Delete { $count } Items Immediately
    }


## Files — command palette

# The panel opened with Ctrl+P: type a few letters of a command's name to run it.
files-palette-placeholder = Run a command
files-palette-no-matches = No command matches
# The View menu item that opens the palette.
files-palette-menu-item = Command Palette…
# $count is how many commands the palette is offering; announced when it opens.
files-palette-opened =
    { $count ->
        [one] Command palette, { $count } command
       *[other] Command palette, { $count } commands
    }

files-command-group-go = Go
files-command-group-file = File
files-command-group-edit = Edit
files-command-group-view = View

files-command-back = Back
files-command-forward = Forward
files-command-up = Up
files-command-go-to-path = Go to Path
files-command-go-to-place = Go to Place
files-command-undo = Undo
files-command-select-all = Select All
files-command-select-matching = Select Matching
files-command-move-to = Move to Folder
files-command-change-view = Change View
files-command-sort-by = Sort By
files-command-show-hidden = Show Hidden Files
files-command-hide-hidden = Hide Hidden Files
files-command-quick-look = Quick Look
files-command-search = Search
# The palette command that reads a picture's words again, and what it says
# when it was aimed at something that is not a picture.
files-command-recognise-text = Run text recognition
files-recognise-no-pictures = Nothing here to read text from

# The non-editable prefix the palette's field wears while an argument is being
# typed. A colon and a space are added after it.
files-command-go-to-path-prompt = Go to path
files-command-go-to-place-prompt = Go to place
files-command-rename-prompt = Rename to
files-command-new-folder-prompt = New folder named
files-command-change-view-prompt = View
files-command-sort-by-prompt = Sort by
files-command-search-prompt = Search for
files-command-select-matching-prompt = Select matching
files-command-move-to-prompt = Move to
files-command-rename-many-prompt = Rename to

# The one-word name of what a command is asking for, shown dimmed after its
# title in the list.
files-command-arg-path = path
files-command-arg-place = place
files-command-arg-name = name
files-command-arg-view = view
files-command-arg-sort = key
files-command-arg-query = text
files-command-arg-pattern = pattern

files-view-list = List
files-view-grid = Grid
files-view-columns = Columns
files-view-photos = Photos
# Refused when a name could not belong to a file — empty, or with a slash in it.
files-name-invalid = That isn’t a name a file can have
files-no-pattern = Type a pattern, such as *.png
files-nothing-matches = Nothing matches “{ $pattern }”

# Renaming a selection from one pattern — see `rename.rs` for the pattern.
files-rename-many = Rename { $count } Items
# The dry run's summary line under the palette's rows.
files-rename-preview = Renames { $count } of { $total }
files-rename-preview-unchanged = Nothing would change
files-rename-conflicts = { $count ->
    [one] One name is already taken
   *[other] { $count } names are already taken
}
files-rename-invalid = { $count ->
    [one] One name would be empty
   *[other] { $count } names would be empty
}
files-renamed-count = Renamed { $count } items

# Scripts in ~/.config/otto/files-scripts/; see components/otto-files/src/scripts.rs.
files-script-running = Running { $title }…
files-script-failed-quietly = The script failed without saying why
files-script-timed-out = The script took too long
files-nothing-selected = Nothing is selected
files-cant-move-into-itself = A folder can’t be moved into itself
# $count is how many entries a pattern selected.
files-selected-count =
    { $count ->
        [one] { $count } item selected
       *[other] { $count } items selected
    }
files-name-taken = “{ $name }” is already there

## Files — sidebar and columns

files-places = Places
files-recent = Recent
files-home = Home
files-desktop = Desktop
files-documents = Documents
files-downloads = Downloads
files-music = Music
files-pictures = Pictures
files-videos = Videos
files-trash = Trash

# The Recent listing's day headings, over the run of files saved in each.
files-recent-today = Today
files-recent-yesterday = Yesterday
files-recent-this-week = Earlier This Week
files-recent-this-month = Earlier This Month
files-recent-earlier = Earlier
# Shown when a command that needs a folder — rename, open, trash, Peek —
# is used on a listing that has none behind it: Recent, or search results.
files-synthetic-no-action = This listing has no folder behind it.
files-recent-grid-only = Recent is shown as a grid.
files-recent-not-a-folder = Recent is a listing, not a folder.
files-recent-no-location = Recent has no location to go to.

# The filter strip between the header and the listing, and what it reports.
files-search-placeholder = Filter { $folder }
files-search-scope-folder = This folder
files-search-scope-everywhere = Everywhere
files-search-found =
    { $count ->
        [one] 1 result
       *[other] { $count } results
    }
files-search-none = Nothing found
files-search-no-columns = Results have no columns to show.
# Shown in place of a result count when the desktop's file indexer is not
# running. Search and Recent both go through it, so neither can answer without
# it — and an empty listing would read as "no such file" rather than as
# "nothing was able to look".
files-search-unavailable = File indexing is off
# Shown in place of a result count while the file indexer is still working
# through the disk, so a search may miss files it has not reached yet.
# $percent is how far along it is, 0 to 100.
files-search-indexing = Still indexing ({ $percent }%), results may be incomplete
files-search-indexing-paused = Indexing is paused, results may be incomplete

# Lines under the file's name in the preview column, describing the picture
# the column is showing. $width and $height are in pixels; $duration is how
# long one loop of an animation lasts, as minutes and seconds.
files-preview-dimensions = { $width } × { $height }
files-preview-animation = { $width } × { $height } · { $duration }

files-column-name = Name
files-column-size = Size
files-column-kind = Kind
files-column-date-modified = Date Modified
# The Kind column's heading in the Trash window, where where a file came from
# matters more than what kind of file it is.
files-column-original-location = Original Location


## Files — kinds
##
## The Kind column. These name what a file is, as a user would say it.

files-kind-folder = Folder
attachments-screen-region = Screen region
files-kind-image = Image
files-kind-movie = Movie
files-kind-audio = Audio
files-kind-text = Text
files-kind-document = Document
files-kind-archive = Archive
files-kind-application = Application


## Files — status
##
## The line under the listing. It reports what just happened; it never
## apologises and never blames.

files-loading = Loading…
files-empty = Empty
# The idle line: what the folder holds.
files-status-no-items = No items
files-status-items =
    { $count ->
        [one] 1 item
       *[other] { $count } items
    }
# $items is an already-formatted count from files-status-items.
files-status-items-hidden = { $items }, { $hidden } hidden
files-status-selected = { $count } of { $total } selected
files-status-opening-preview = Opening preview…
# The island and the status bar while a copy or a move runs. $done is how many
# items are finished and $total how many there are in all.
files-task-copying = Copying { $done } of { $total }
files-task-moving = Moving { $done } of { $total }
# The status bar's fuller line: $name is the file being handled right now.
files-task-progress = { $name } — { $done } of { $total }
files-task-already-running = One operation at a time — this one is still going
files-nothing-to-undo = Nothing to undo
# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undid = Undid { $label }
files-undo-move = Move
files-undo-copy = Copy
files-undo-link = Make Link
files-undo-delete = Delete
files-undo-new-folder-with-selection = New Folder with Selection
files-undo-rename = Rename
# A photograph turned or flipped from the Photos info panel, for Undo, and
# the message when its file could not be changed.
files-undo-rotate = Rotate
files-undo-flip = Flip
files-turn-failed = Couldn’t turn “{ $name }”: { $error }
# $name is a file or folder name, already wrapped in quotation marks.
files-renamed-to = Renamed to “{ $name }”
files-new-folder-created = New folder “{ $name }”
files-gone = “{ $name }” is no longer there
files-no-such-folder = There is no “{ $path }”
files-rename-failed = Couldn’t rename: { $error }
files-new-folder-failed = Couldn’t create folder: { $error }
files-open-failed = Couldn’t open that file: { $error }
files-open-app-broken = the app’s launch command is broken
files-open-no-app = no app installed opens this kind of file
files-new-window-failed = Couldn’t open a new window: { $error }
files-settings-open-failed = Couldn’t open Settings: { $error }


## Files — the listing

files-folder-empty = This folder is empty.
files-trash-empty = The Trash is empty.
# Opening a trashed file would launch an application on a file the user has
# thrown away; the offer is to put it back first.
files-trash-cant-open = Items in the Trash can’t be opened. Put it back first.
files-trash-cant-rename = Items in the Trash can’t be renamed.
files-folder-denied = You do not have permission to see this folder's contents.
files-folder-gone = This folder no longer exists.
files-folder-open-failed = This folder could not be opened: { $error }


## Files — Get Info
##
## The panel behind Get Info. The left column is a set of field names; keep
## them short, they share a narrow column with the values beside them.

files-info-where = Where
files-info-kind = Kind
# What the recogniser has made of a picture, in Get Info. The field name
# shares the narrow left column with the other names; keep it short. The
# values are what goes beside it: reading now, what was found, or that
# nothing has looked yet.
files-info-text = Text
files-info-text-reading = Reading…
files-info-text-words =
    { $count ->
        [one] { $count } word
       *[other] { $count } words
    }
files-info-text-none = No text
files-info-text-unread = Not read yet
files-info-modified = Modified
files-info-created = Created
files-info-accessed = Accessed
files-info-owner = Owner
files-info-links-to = Links to
files-info-permissions = Permissions
# Column headers over the permission checkboxes — narrower still.
files-perm-read = Read
files-perm-write = Write
files-perm-exec = Exec
# Row labels: who each set of permissions applies to.
files-perm-owner = Owner
files-perm-group = Group
files-perm-everyone = Everyone


## Files — the file picker
##
## Shown to other applications through the desktop portal, so these are the
## first Otto strings many users see.

files-picker-open = Open
files-picker-save-as = Save As
files-picker-save-files = Save Files
files-picker-all-files = All Files
# The label beside the name field, so it carries its colon.
files-picker-save-as-field = Save As:

# Why the Save button is refusing. Each states the situation, not the mistake.
files-save-enter-a-name = Enter a name
files-save-name-has-slash = A name cannot contain “/”
files-save-name-reserved = That name is reserved
files-save-nowhere = Nowhere to save
files-save-permission-denied = You do not have permission to save here

# Confirming an overwrite. $name is a file name, already in quotation marks;
# $count is always two or more.
files-replace-one = “{ $name }” already exists. Replace it?
files-replace-one-detail = Replacing it overwrites its current contents.
files-replace-many = { $count } of these files already exist. Replace them?
files-replace-many-detail = Replacing them overwrites their current contents.
files-delete-forever-one = Delete “{ $name }” permanently?
files-delete-forever-many = Delete { $count } items permanently?
files-delete-forever-detail = This cannot be undone.
files-empty-trash-confirm = Empty the Trash?
files-empty-trash-detail =
    { $count ->
        [one] { $count } item will be deleted permanently. This cannot be undone.
       *[other] { $count } items will be deleted permanently. This cannot be undone.
    }


## Files — sizes
##
## Byte units. Otto counts in powers of 1000, so these are the SI units — KB,
## not KiB. Most languages keep the symbols as they are; translate only the
## spelled-out "bytes".

size-bytes =
    { $count ->
        [one] { $count } byte
       *[other] { $count } bytes
    }
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB


## Files — dates
##
## Assembled from the parts below rather than from a format string, because
## the month names have to be translated too.
##
## $day is the day of the month, $month one of the abbreviations below, $year
## the four-digit year, $time the time as HH:MM. Reorder them freely — en-US
## puts the month first.

files-date-modified = { $day } { $month } { $year } at { $time }

files-month-jan = Jan
files-month-feb = Feb
files-month-mar = Mar
files-month-apr = Apr
files-month-may = May
files-month-jun = Jun
files-month-jul = Jul
files-month-aug = Aug
files-month-sep = Sep
files-month-oct = Oct
files-month-nov = Nov
files-month-dec = Dec

## The Photos view: a heading over each day's pictures, and a last section
## for everything that is not a picture.
##
## $weekday is one of the weekday names below, $day the day of the month,
## $month one of the full month names below, $year the four-digit year. The
## year is only shown for a day outside the current year.

files-photos-day = { $weekday }, { $day } { $month }
files-photos-day-year = { $weekday }, { $day } { $month } { $year }
# Heading over pictures whose date could not be read.
files-photos-undated = No Date
files-photos-other = Other Files
# Heading over a month's pictures when they are grouped by month, e.g.
# "September 2026". $month is one of the full month names below; $number is
# the month's number, 1 to 12, for a language whose standalone month names
# differ from the ones used in a date.
files-photos-month = { $month } { $year }
# Heading over the folder cards at the top of the Photos view.
files-photos-folders-title = Folders
# The Photos view's grouping button and its menu.
files-photos-group-day = Group by Day
files-photos-group-month = Group by Month
files-photos-group-none = No Grouping
# The Photos view's info panel. $format is the picture's format in capitals,
# from its extension: "JPEG", "PNG".
files-photos-info-kind = { $format } image
# Shown for a moment under a colour swatch that was clicked.
files-photos-info-copied = Copied
files-photos-info-dimensions = Dimensions
files-photos-info-modified = Modified
files-photos-info-taken = Taken
files-photos-info-where = Where
# How the picture was taken, from its EXIF: the camera, the lens, and the
# exposure ("ƒ/1.8 · 1/120 s · ISO 100 · 26 mm").
files-photos-info-camera = Camera
files-photos-info-lens = Lens
files-photos-info-exposure = Exposure
# Where the picture was taken, from its GPS: "45.4642° N, 9.1900° E".
files-photos-info-location = Location
files-photos-info-many =
    { $count ->
        [one] 1 item
       *[other] { $count } items
    }
# The Photos view's header line, e.g. "36 images, 2 folders". $images and
# $folders are already-formatted counts from the two messages below it.
files-photos-summary = { $images }, { $folders }
files-photos-images =
    { $count ->
        [one] 1 image
       *[other] { $count } images
    }
files-photos-folders =
    { $count ->
        [one] 1 folder
       *[other] { $count } folders
    }

files-weekday-sun = Sunday
files-weekday-mon = Monday
files-weekday-tue = Tuesday
files-weekday-wed = Wednesday
files-weekday-thu = Thursday
files-weekday-fri = Friday
files-weekday-sat = Saturday

files-month-long-jan = January
files-month-long-feb = February
files-month-long-mar = March
files-month-long-apr = April
files-month-long-may = May
files-month-long-jun = June
files-month-long-jul = July
files-month-long-aug = August
files-month-long-sep = September
files-month-long-oct = October
files-month-long-nov = November
files-month-long-dec = December


## Bar
##
## The menu bar across the top of the screen.

# The clock's format, as chrono specifiers — NOT prose. Rewrite it to the
# locale's own convention: 24-hour here, 12-hour with %p for en-US, and the
# day before the month everywhere except en-US. Do not add or remove %S:
# whether seconds show is a user setting, and it changes how often the bar
# redraws.
bar-clock-format = %A %-d %B  %H:%M

## Top bar — battery

# The battery indicator's menu. $percent is a whole number.
bar-battery-percent = Battery { $percent }%
# $time is a duration written as hours:minutes, e.g. 2:14.
bar-battery-remaining = Battery { $percent }% — { $time } remaining
bar-battery-charging-time = Battery { $percent }% — { $time } until full
bar-battery-full = Battery { $percent }% — fully charged
bar-battery-charging = Battery { $percent }% — charging
# On the charger, but held at a charge limit or waiting to start.
bar-battery-plugged = Battery { $percent }% — plugged in, not charging
# $avg and $max are frequencies in GHz, already rounded, e.g. 2.80.
bar-cpu-frequency = CPU { $avg } GHz average, { $max } GHz peak
# $governor is the kernel's own name for the policy, e.g. powersave.
bar-cpu-governor = Governor: { $governor }
# The power-profiles-daemon profiles, which are the same three everywhere.
bar-power-saver = Power Saver
bar-power-balanced = Balanced
bar-power-performance = Performance
# Last entry in the battery menu.
bar-power-settings = Power Settings…
bar-keyboard-settings = Keyboard Settings…

## Top bar — notifications

# The switch in the bell's menu. Ticked while it is on.
bar-notifications-do-not-disturb = Do Not Disturb
# Last entry in the bell's menu.
bar-notifications-settings = Notification Settings…
# What a screen reader calls the bell.
bar-notifications-label = Notifications
bar-notifications-label-dnd = Notifications, Do Not Disturb on

## Top bar — network

# The Wi-Fi switch at the top of the network menu.
bar-network-wifi = Wi-Fi
bar-network-wifi-hard-blocked = Wi-Fi — off with the wireless switch
bar-network-wifi-soft-blocked = Off with airplane mode
# A network or VPN coming up. $name is its name.
bar-network-connecting = { $name } — connecting…
# Beside a network that asks for a password, in the shortcut column.
bar-network-secured = Secured
# Beside a network the menu is joining, in the shortcut column.
bar-network-joining = Connecting…
# Beside a network that could not be joined, in the shortcut column.
bar-network-join-failed = Couldn't join
bar-network-none-found = No networks found
# The submenu holding networks that are not saved.
bar-network-other = Other Networks
bar-network-ethernet-connected = Ethernet — connected
bar-network-ethernet-connecting = Ethernet — connecting…
bar-network-ethernet-unplugged = Ethernet — cable unplugged
bar-network-ethernet-disconnected = Ethernet — not connected
bar-network-disconnect = Disconnect from { $name }
bar-network-settings = Network Settings…
bar-network-join-other = Join Other Network…
# Ethernet with its negotiated speed, e.g. "1 Gb/s".
bar-network-ethernet-connected-speed = Ethernet — connected, { $speed }
# Part of the line under the connected network: band · channel · rate · address.
bar-network-channel = channel { $channel }

## Top bar — sound
##
## The speaker in the top bar and the menu under it.

# Captions over the menu's groups: where sound plays, where it is recorded
# from, and the apps playing.
bar-sound-output = Output
bar-sound-input = Input
bar-sound-apps = Apps
# Screen-reader names of the sliders. $app is an app's name, e.g. Firefox.
bar-sound-output-volume = Output volume
bar-sound-input-volume = Input volume
bar-sound-app-volume = { $app } volume
# Screen-reader names of the round mute buttons beside the sliders.
bar-sound-mute-output = Mute output
bar-sound-mute-input = Mute input
bar-sound-mute-app = Mute { $app }
# The button after each app's slider: the output the app plays to, or
# Default while it follows the default output. It opens a list of the
# outputs, with Follow the default first.
bar-sound-app-output-default = Default
bar-sound-app-follow-default = Follow the default
# Screen-reader name of that button. $app is an app's name, e.g. Firefox.
bar-sound-app-output = Output for { $app }
# Beside each output and input, in the shortcut column: what kind of device
# it is. Virtual is one made in software, such as a mix or an effect.
bar-sound-kind-bluetooth = Bluetooth
bar-sound-kind-usb = USB
bar-sound-kind-hdmi = HDMI
bar-sound-kind-virtual = Virtual
bar-sound-kind-built-in = Built-in
bar-sound-kind-airplay = AirPlay
# The menu's last row, which opens the Mixer app on its Mixer section.
bar-sound-open-mixer = Open Mixer…
# The section at the top of the menu while apps record from a microphone,
# and the rows under dictation's entry in it.
bar-sound-recording = Recording
bar-sound-recording-stop-dictation = Stop Dictation
bar-sound-recording-dictation-settings = Dictation Settings…
# What a screen reader calls the indicator. $percent is a whole number and
# $device the output's name.
bar-sound-label = Sound, { $percent }%, { $device }
bar-sound-label-muted = Sound muted, { $device }
bar-sound-label-none = Sound, no output
# $apps is the names of the apps recording, separated by commas.
bar-sound-label-recording = Microphone in use by { $apps }

## Top bar — Wi-Fi password dialog

# $name is the network's name.
bar-join-title = Join “{ $name }”
bar-join-body = Enter the password for this Wi-Fi network.
bar-join-body-wep = Enter the WEP key for this Wi-Fi network.
bar-join-body-retry = The password was not accepted. Enter it again.
bar-join-hidden-title = Join a hidden network
bar-join-hidden-body = Enter the name of the network and how it is secured.
bar-join-name = Network name
bar-join-password = Password
bar-join-show-password = Show password
# The first choice of how a hidden network is secured: no password.
bar-join-security-none = None
bar-join-cancel = Cancel
bar-join-join = Join
# What a screen reader calls the network indicator.
bar-network-label-disconnected = Network: not connected
bar-network-label-off = Network: Wi-Fi off
bar-network-label-hard-blocked = Network: Wi-Fi off with the wireless switch
bar-network-label-connecting = Network: connecting
bar-network-label-wired = Network: wired, connected
# $signal is one of the bar-network-signal-* words.
bar-network-label-wifi = Wi-Fi: connected to { $name }, { $signal } signal
# $state is one of the labels above.
bar-network-label-limited = { $state }, no internet
bar-network-signal-weak = weak
bar-network-signal-fair = fair
bar-network-signal-good = good
bar-network-signal-excellent = excellent
bar-keyboard-layout-label = Keyboard layout: { $layout }
bar-otto-menu = Otto
bar-otto-update-available = New Version Available…
bar-otto-about = About Otto
bar-otto-settings = Settings…
bar-otto-lock = Lock Screen
# The keys that lock the screen, shown beside Lock Screen in the Otto menu.
bar-otto-lock-shortcut = Ctrl+Alt+Esc
bar-otto-log-out = Log Out
# Sleep sends the machine to sleep at once, the way Sleep mode says (a
# suspend, or a suspend that turns into hibernation later); holding Cmd swaps
# it for Hibernate (or back, when hibernating is the preferred sleep).
bar-otto-sleep = Sleep
bar-otto-hibernate = Hibernate
bar-otto-restart = Restart…
bar-otto-shut-down = Shut Down…
# The menu under the focused application's name in the top bar.
bar-app-minimize = Minimise
bar-app-quit = Quit { $app }
bar-logout-title = Log out now?
bar-logout-body = Your apps will be asked to close first, so anything unsaved gets a chance to be saved.
bar-restart-title = Restart now?
bar-restart-body = Anything unsaved in your apps will be lost.
bar-restart-grant = Restart
bar-shutdown-title = Shut down now?
bar-shutdown-body = Anything unsaved in your apps will be lost.
bar-shutdown-grant = Shut Down


## Menus
##
## Parts of the menus every app shares.

# Beside a slider in a menu, such as a volume. $percent is a whole number,
# 0 to 100.
menu-slider-percent = { $percent }%

## Settings — widgets
##
## The controls themselves, rather than the settings they edit.

# Shown in a text field that has no value yet.
settings-not-set = Not set
# The button that opens the file picker, and the field beside it before a file
# has been chosen.
settings-choose = Choose…
settings-no-file-chosen = No file chosen
settings-choose-background-image = Choose a Background Image

# The settings window's title bar. $pane is the selected pane's name.
settings-window-title = Otto Settings — { $pane }


## Settings schema
##
## The labels and descriptions the compositor serves for each setting. The
## label names the row; the description is the smaller line beneath it.
##
## Keys are derived from the setting's own identifier, so they are not written
## by hand and must not be renamed. A setting with no entry here falls back to
## the English in the compositor's schema, so a gap is untranslated rather
## than broken.
##
## Descriptions are full sentences and end in a full stop — unlike the short
## `detail` lines elsewhere, which do not.

# --- general ---
schema-screen-scale-label = Display scale
schema-screen-scale-description = Global scale factor applied to the desktop.
schema-theme-scheme-label = Colour scheme
schema-theme-scheme-description = Light or dark colour scheme.
schema-accent-color-label = Accent colour
schema-accent-color-description = A palette name, which follows the light and dark schemes, or a #RRGGBB colour.
schema-rounded-corners-label = Rounded corners
schema-rounded-corners-description = The dock, the top bar, window decorations and the desktop's own panels.
schema-frosting-label = Frosting
schema-frosting-description = The translucent, blurred material behind the dock, the top bar, the launcher and the desktop's own panels.
schema-window-controls-side-label = Window controls
schema-window-controls-side-description = Which end of a window's titlebar the close, minimize and zoom controls sit at.
schema-show-maximize-button-label = Maximize button
schema-show-maximize-button-description = Show the zoom control in a window's titlebar. Off by default: a double click on the titlebar zooms a window either way.
schema-font-family-label = Interface font
schema-font-family-description = Font family used by Otto's own interface.
schema-desk-enabled-label = Show files on the desktop
schema-desk-enabled-description = The files in your Desktop folder, behind the windows.
schema-canvas-width-label = Side canvas width
schema-canvas-width-description = Width of the side canvas, in logical points. Everything in it is drawn at this width.
schema-canvas-show-in-expose-label = Show the side canvas in Exposé
schema-canvas-show-in-expose-description = Show the side canvas at the right of Exposé. Off, it fades out while Exposé is open.
schema-desktop-widget-label = Background widget
schema-desktop-widget-description = A full-screen page drawn over the wallpaper, behind the windows. Needs ewwii.
schema-topbar-show-clock-label = Show date and time
schema-topbar-show-clock-description = The clock at the right end of the top bar.
schema-topbar-show-network-label = Show network status
schema-topbar-show-network-description = The Wi-Fi and wired indicator in the top bar, with a menu to join a network. Shown where NetworkManager runs.
schema-topbar-show-sound-label = Show sound
schema-topbar-show-sound-description = The speaker in the top bar, with a menu for the volume, the output and input, and the apps playing. Shown where PipeWire runs.
schema-topbar-show-notifications-label = Show notifications
schema-topbar-show-notifications-description = A bell in the top bar, with a menu for Do Not Disturb and notification settings.
schema-notifications-do-not-disturb-label = Do Not Disturb
schema-notifications-do-not-disturb-description = New notifications settle into their stack without opening, except critical ones.
schema-topbar-clock-format-label = Clock format
schema-topbar-clock-format-description = How the top bar writes the date and time, as a strftime format. Empty follows your language.
schema-topbar-show-app-menu-label = Show application menus
schema-topbar-show-app-menu-description = The menus of the application in use, beside its name in the top bar.
schema-background-color-label = Background colour
schema-background-color-description = Desktop background colour, as a hex string: the gradient shown without an image, and what shows around a fitted or centred one.
schema-background-image-label = Background image
schema-background-image-description = Path to the desktop background image. Empty for none.
schema-background-mode-label = Background layout
schema-background-mode-description = How the background image fills the screen.
schema-background-position-x-label = Background position across
schema-background-position-x-description = Which part of a cropped background image shows, and where a smaller one sits, from 0 (left) to 1 (right).
schema-background-position-y-label = Background position down
schema-background-position-y-description = Which part of a cropped background image shows, and where a smaller one sits, from 0 (top) to 1 (bottom).
schema-background-zoom-label = Background zoom
schema-background-zoom-description = Magnification of a filled or spanned background image, from 1 (just covering the screen).
schema-cursor-theme-label = Cursor theme
schema-cursor-theme-description = Name of the XCursor theme.
schema-cursor-size-label = Cursor size
schema-cursor-size-description = Cursor size in logical pixels.
schema-icon-theme-label = Icon theme
schema-icon-theme-description = Name of the icon theme. Empty auto-detects.
schema-gtk-theme-label = GTK theme
schema-gtk-theme-description = GTK theme name handed to clients. Empty auto-detects.
schema-locales-label = Locales
schema-locales-description = Preferred locales, most preferred first.

# --- tiling ---
schema-tiling-decoration-label = Tiled window decoration
schema-tiling-decoration-description = How much chrome a window keeps while it is tiled: the same titlebar it wears while it floats, a bar one text line high with its title and a close button, or no bar at all, with the focused tile marked by a hairline border.
schema-tiling-inner-gap-label = Gap between tiles
schema-tiling-inner-gap-description = Logical pixels left between two neighbouring tiles.
schema-tiling-outer-gap-label = Gap around the tiles
schema-tiling-outer-gap-description = Logical pixels left between the tiles and the edge of the screen.
schema-tiling-smart-gaps-label = Drop the gaps for a lone tile
schema-tiling-smart-gaps-description = A workspace holding a single tile leaves no gaps at all, so one window does not look inset for no reason.
schema-tiling-resize-step-label = Resize step
schema-tiling-resize-step-description = How much of a container one keyboard resize step moves, as a fraction of its width or height.
schema-tiling-layout-duration-label = Layout animation
schema-tiling-layout-duration-description = Seconds a layout change takes: a window joining or leaving the tree, a move, a swap, an equalise. Zero snaps.
schema-tiling-layout-bounce-label = Layout bounce
schema-tiling-layout-bounce-description = How far a layout change overshoots before it settles. Zero settles without overshoot.
schema-tiling-mode-duration-label = Tiling mode animation
schema-tiling-mode-duration-description = Seconds the workspace takes to rearrange when tiling is switched on or off and every window flies to its cell. Zero snaps.
schema-tiling-mode-bounce-label = Tiling mode bounce
schema-tiling-mode-bounce-description = How far that rearrangement overshoots before it settles.

# --- dock ---
schema-dock-size-label = Size
schema-dock-size-description = Dock size multiplier.
schema-dock-position-label = Position on screen
schema-dock-position-description = Screen edge the dock lives on.
schema-dock-autohide-label = Automatically hide
schema-dock-autohide-description = Hide the dock until the pointer reaches its screen edge.
schema-dock-magnification-label = Magnification
schema-dock-magnification-description = Grow the icons under the pointer.
schema-dock-genie-scale-label = Magnification amount
schema-dock-genie-scale-description = How much the icons under the pointer grow.
schema-dock-genie-span-label = Magnification spread
schema-dock-genie-span-description = How many neighbouring icons the magnification reaches.
schema-dock-colorize-icons-label = Tint icons
schema-dock-colorize-icons-description = Tint dock icons with a single colour.
schema-dock-colorize-color-label = Icon tint
schema-dock-colorize-color-description = Colour used to tint dock icons, as a hex string.
schema-dock-colorize-intensity-label = Icon tint strength
schema-dock-colorize-intensity-description = How strongly the tint is applied.

# --- general ---
schema-keyboard-repeat-delay-label = Repeat delay
schema-keyboard-repeat-delay-description = Milliseconds a key is held before it starts repeating.
schema-keyboard-repeat-rate-label = Repeat rate
schema-keyboard-repeat-rate-description = Repeats per second while a key is held.

# --- input ---
schema-input-xkb-layout-label = Keyboard layout
schema-input-xkb-layout-description = XKB layout names, comma-separated, first one active at start. Empty uses the system default.
schema-input-xkb-variant-label = Keyboard variant
schema-input-xkb-variant-description = XKB variant names, comma-separated, one per layout. Empty uses each layout's standard variant.
schema-input-xkb-options-label = Keyboard options
schema-input-xkb-options-description = XKB option strings.
schema-input-show-layout-in-bar-label = Show layout in the bar
schema-input-show-layout-in-bar-description = Shows the active keyboard layout in otto-bar when there is more than one.
schema-input-press-and-hold-accents-label = Accents on hold
schema-input-press-and-hold-accents-description = Holding a letter such as e or n shows its accented forms at the text cursor instead of repeating it.
schema-input-caps-lock-dictation-label = Dictate with Caps Lock
schema-input-caps-lock-dictation-description = Caps Lock starts and stops dictation instead of typing capitals, and its light is on while dictation listens.
schema-input-tap-enabled-label = Tap to click
schema-input-tap-enabled-description = Treat a tap on the touchpad as a click.
schema-input-tap-drag-enabled-label = Tap and drag
schema-input-tap-drag-enabled-description = Start a drag from a tap followed by a held touch.
schema-input-tap-drag-lock-enabled-label = Drag lock
schema-input-tap-drag-lock-enabled-description = Keep a tap-drag going through a brief lift of the finger.
schema-input-touchpad-click-method-label = Click method
schema-input-touchpad-click-method-description = Whether a click means finger count or button areas.
schema-input-touchpad-dwt-enabled-label = Disable while typing
schema-input-touchpad-dwt-enabled-description = Ignore the touchpad while the keyboard is in use.
schema-input-touchpad-natural-scroll-enabled-label = Natural scrolling
schema-input-touchpad-natural-scroll-enabled-description = Content follows the fingers.
schema-input-touchpad-left-handed-label = Left-handed
schema-input-touchpad-left-handed-description = Swap the primary and secondary buttons.
schema-input-touchpad-middle-emulation-enabled-label = Middle-click emulation
schema-input-touchpad-middle-emulation-enabled-description = Pressing both buttons together is a middle click.
schema-input-scroll-speed-label = Scroll speed
schema-input-scroll-speed-description = Software multiplier applied to scroll events.
schema-input-pointer-accel-speed-label = Pointer speed
schema-input-pointer-accel-speed-description = Pointer acceleration, from -1 (slowest) to 1 (fastest).
schema-input-pointer-accel-profile-label = Pointer acceleration
schema-input-pointer-accel-profile-description = Flat is raw speed; adaptive follows libinput's curve.

# --- audio ---
schema-audio-sound-enabled-label = Interface sounds
schema-audio-sound-enabled-description = Play sound feedback for interface events.
schema-audio-sound-theme-label = Sound theme
schema-audio-sound-theme-description = XDG sound theme name. Empty auto-detects.

# --- power_management ---
schema-power-management-manage-lid-switch-label = Handle the lid switch
schema-power-management-manage-lid-switch-description = Let Otto act on the lid rather than leaving it to logind.
schema-power-management-on-lid-close-label = When the lid closes
schema-power-management-on-lid-close-description = What happens when the laptop lid is closed. It sleeps the way Sleep mode says.
schema-power-management-on-power-button-label = When the power button is pressed
schema-power-management-on-power-button-description = What happens when the hardware power button is pressed. Sleep follows Sleep mode.
schema-power-management-sleep-label = Sleep mode
schema-power-management-sleep-description = How the computer sleeps: when it is idle, when the lid closes, from the power button and from the sleep buttons. Holding Cmd on a sleep button hibernates instead, or suspends if this is Hibernate.
schema-power-management-hibernate-delay-label = Hibernate after
schema-power-management-hibernate-delay-description = How long the computer stays asleep before it hibernates, when Sleep mode is Suspend, then hibernate.
schema-power-management-ac-lock-label = Lock after
schema-power-management-ac-lock-description = Seconds without input before the session locks on AC power. 0 never locks.
schema-power-management-ac-screen-off-label = Turn screens off after
schema-power-management-ac-screen-off-description = Seconds without input before the displays power off on AC power. 0 never.
schema-power-management-ac-sleep-label = Sleep after
schema-power-management-ac-sleep-description = Seconds without input before the computer sleeps on AC power, the way Sleep mode says. 0 never.
schema-power-management-battery-lock-label = Lock after
schema-power-management-battery-lock-description = Seconds without input before the session locks on battery. 0 never locks.
schema-power-management-battery-screen-off-label = Turn screens off after
schema-power-management-battery-screen-off-description = Seconds without input before the displays power off on battery. 0 never.
schema-power-management-battery-sleep-label = Sleep after
schema-power-management-battery-sleep-description = Seconds without input before the computer sleeps on battery, the way Sleep mode says. 0 never.

# --- lock ---
schema-lock-locker-command-label = Lock screen command
schema-lock-locker-command-description = The locker launched to lock the session.
schema-lock-locker-args-label = Lock screen arguments
schema-lock-locker-args-description = Arguments passed to the locker.
schema-lock-on-suspend-label = Lock when the computer sleeps
schema-lock-on-suspend-description = Lock the screen before the computer suspends, so it wakes to the lock screen.

# --- login ---
schema-login-greeter-command-label = Greeter command
schema-login-greeter-command-description = The greeter launched in login mode.
schema-login-greeter-args-label = Greeter arguments
schema-login-greeter-args-description = Arguments passed to the greeter.

# --- search ---
schema-search-folders-label = Indexed folders
schema-search-folders-description = Folders the file index looks in, with everything under them. ~ is your home folder.
schema-search-skip-code-repositories-label = Skip code repositories
schema-search-skip-code-repositories-description = Leave out any folder with a .git folder inside.
schema-search-index-removable-drives-label = Search removable drives
schema-search-index-removable-drives-description = Index USB sticks and other drives while they're plugged in.

# --- rendering ---
schema-rendering-renderer-label = Renderer
schema-rendering-renderer-description = The GPU API Otto draws with in a login session. Windowed sessions always use OpenGL.

# --- appswitcher ---
schema-appswitcher-follow-cursor-label = Switcher follows the pointer
schema-appswitcher-follow-cursor-description = Show the app switcher on the output the pointer is on.
schema-appswitcher-colorize-icons-label = Tint switcher icons
schema-appswitcher-colorize-icons-description = Let the dock's icon tint reach the app switcher. Does nothing while the dock's tint is off.


## Late additions

# The auto-detect entry in a theme pop-up, offered when no theme is set.
settings-choice-automatic = Automatic
settings-choice-system-language = System language


## Accent colour names
##
## The named accents Otto offers. Colour names, translated the way the
## platform names colours — not invented.

settings-choice-accent-blue = Blue
settings-choice-accent-purple = Purple
settings-choice-accent-pink = Pink
settings-choice-accent-red = Red
settings-choice-accent-orange = Orange
settings-choice-accent-yellow = Yellow
settings-choice-accent-green = Green
settings-choice-accent-mint = Mint
settings-choice-accent-teal = Teal
settings-choice-accent-cyan = Cyan
settings-choice-accent-indigo = Indigo
settings-choice-accent-brown = Brown
settings-choice-accent-graphite = Graphite
# A workspace nobody has named, in the switcher and expose. `number` counts
# from 1. Follow the platform's own word for a virtual desktop.
workspace-numbered = Workspace { $number }


## Launcher

# What the search field says when empty. It names the mode, because the
# launcher has three and the field is the only thing that says which is up.
launcher-search-everything = Search for apps and windows…
launcher-search-apps = Search for apps…
launcher-search-windows = Search for windows…
# What is typed matched nothing.
launcher-no-results = No results
# Ask mode: what is typed is a request for an AI agent, not a search.
launcher-search-ask = Ask an agent…
# Ask mode, with an agent picked from the list: the empty field says whose
# request it is. { $agent } is the agent's name.
launcher-search-ask-agent = Ask @{ $agent }…
# Ask mode, once a request has been sent: the empty field takes the next one.
launcher-search-ask-more = Ask a follow-up…
# Agents mode: what is typed narrows the list of agent sessions to pick one
# to open.
launcher-search-agents = Search for agent sessions…
# Agents mode: a session in the list. Its title, when it has none yet.
launcher-agents-untitled = Untitled session
# Agents mode: what a session in the list is doing, before its folder.
launcher-agents-idle = Idle
launcher-agents-done = Done
launcher-agents-working = Working
launcher-agents-needs-input = Waiting for an answer
launcher-agents-error = Failed
launcher-agents-none = No agent sessions yet
# The heading of the panel in the side canvas that lists the agent sessions.
canvas-sessions-heading = Agents
# The card in the side canvas that takes files dragged there, while a
# drag goes on and nothing is stashed yet.
stash-drop-invite = Drop files here to stash them
# Ask mode: the files that go with a request, under it in the log, or above
# the field before it is sent. { $files } is their names, comma-separated.
# Ask mode, while an existing session is being opened to continue it.
launcher-ask-opening = Opening the session…
launcher-ask-loading = Loading the conversation…
# The session is going to its terminal window.
launcher-ask-handing-over = Carrying on in the terminal…
launcher-ask-handing-over-busy = Finishing this turn, then carrying on in the terminal…
# The terminal window's title, as the dock shows it.
launcher-ask-window-title = Ask: @{ $agent }: { $title }
launcher-ask-window-title-agent = Ask: @{ $agent }
launcher-ask-window-title-plain = Ask: { $title }
launcher-ask-window-title-bare = Ask
# Ask mode: the last line of the log above the field, saying what the agent is
# doing now.
launcher-ask-starting = Starting { $agent }…
launcher-ask-starting-agent = Starting the agent…
launcher-ask-thinking = Thinking…
launcher-ask-writing = Writing…
# $tool is the running tool, named as its step in the log names it.
launcher-ask-running = Running { $tool }…
launcher-ask-working = Working…
# A turn has ended and the next queued message is on its way.
launcher-ask-sending = Sending the next message…
# The agent asked for permission; its answers are the rows under the field.
launcher-ask-waiting = Waiting for an answer below
# Ask mode: the line under the status naming the agent and the mode it is in.
# The agent is shown as a handle, like "@Claude"; the mode's name follows in a
# pill of its own, and the hint after it, only when the agent has more than one
# mode. Keep the hint's brackets: they hold it apart from the mode.
launcher-ask-agent = @{ $agent }
launcher-ask-mode-hint = (Shift+Tab to switch)
# Ask mode: a tool call the agent made, in the log. { $tool } is the command or
# file, as the agent names it.
launcher-ask-step-running = ▸ { $tool }
launcher-ask-step-done = ✓ { $tool }
launcher-ask-step-failed = ✗ { $tool }
launcher-ask-step-denied = Denied: { $tool }
# Ask mode: under a request in the log, what became of it.
launcher-ask-queued = Queued
launcher-ask-cancelled = Cancelled
launcher-ask-failed = Failed: { $error }
# Ask mode, when the agent service is not running to take a request.
launcher-ask-unreachable = The agent service is not running
# Ask mode: the agent asked the person something (a choice, a value, a link to
# open). The rows under the field are the answers; these are their labels.
launcher-input-yes = Yes
launcher-input-no = No
launcher-input-continue = Continue
launcher-input-skip = Skip this one
launcher-input-decline = Don’t answer
launcher-input-open-link = Open the link
# Sends a request that only asked to open a link.
launcher-input-done = Done
launcher-input-send = Send answers
# Beside an option the agent suggests.
launcher-input-suggested = Suggested
# What the empty field says while it takes the answer.
launcher-input-type-answer = Your answer…
launcher-input-type-number = A number…
launcher-input-type-other = Or an answer of your own…
# In the log, above a question when the agent asked several.
launcher-input-progress = Question { $current } of { $total }
# In the log, a question already answered, and its answer.
launcher-input-answer = { $question }: { $answer }
launcher-input-skipped = Skipped
# In the log, under a request nobody answered the usual way.
launcher-input-declined = Declined
launcher-input-dismissed = Dismissed
launcher-input-unanswered = Not answered
# In the log, under a question, when the answer typed can’t be taken.
launcher-input-error-empty = This one needs an answer
launcher-input-error-number = That needs to be a number
launcher-input-error-integer = That needs to be a whole number
launcher-input-error-min = It needs to be at least { $min }
launcher-input-error-max = It needs to be at most { $max }
launcher-input-error-short = It needs at least { $min } characters
launcher-input-error-long = It can be at most { $max } characters
launcher-input-error-pick-min = It needs at least { $min } picked
launcher-input-error-pick-max = It takes at most { $max }

# The badge on a result row, saying what kind of thing it is. Very short —
# it sits in a small pill beside the result.
launcher-badge-app = App
launcher-badge-window = Window
launcher-badge-calc = Calc


## Agent service

## The dialog otto-agents puts up when an agent asks to use a tool. The
## sentence is composed by the service and drawn by the islands.

# { $agent } is the agent's name; { $action } one of the phrases below.
agents-permission-title = { $agent } wants to { $action }
# What the tool does, by kind. Each completes "{ $agent } wants to …".
agents-permission-read = read a file
agents-permission-edit = edit a file
agents-permission-delete = delete a file
agents-permission-move = move a file
agents-permission-search = search
agents-permission-execute = run a command
agents-permission-fetch = fetch from the web
agents-permission-switch-mode = change how it works
agents-permission-tool = use a tool
# The dialog's body: the session's folder, as ~/… when it is under home.
agents-permission-in-folder = in { $folder }

# The dialog's own words for the answer buttons, chosen by the option's kind
# rather than the agent's label, which the agent could word misleadingly.
agents-permission-allow = Allow
agents-permission-allow-always = Always allow
agents-permission-reject = Reject
agents-permission-reject-always = Never allow
# The button that hands the question to the Ask window instead.
agents-permission-open-in-ask = Open in Ask
# The same button for a session started in Studio about a file: the
# question opens there, beside the file. Use the app's name as in its menu entry.
agents-permission-open-in-preview = Open in Studio

## Emoji picker

# What the search field says when empty.
emoji-search = Search emoji…
# Shown in the grid when nothing matches what was typed.
emoji-no-results = No emoji found
# The section and tab titles. These are Unicode's own category names, and
# the CLDR translations of them are the reference where one exists.
emoji-group-recent = Recently used
emoji-group-smileys = Smileys & Emotion
emoji-group-people = People & Body
emoji-group-nature = Animals & Nature
emoji-group-food = Food & Drink
emoji-group-travel = Travel & Places
emoji-group-activities = Activities
emoji-group-objects = Objects
emoji-group-symbols = Symbols
emoji-group-flags = Flags


## Login, lock and authentication
##
## The greeter, the lock screen, and the panel both of them draw. Text that
## arrives from PAM or greetd at runtime is not here: those localise
## themselves, and restating them would be guessing at another program's words.
# Button under the login/lock card, offered only while the fingerprint reader
# is being waited on: it abandons the finger and asks for a password instead.
# The button sizes itself to the text, but it sits on a card 380pt wide — keep
# it to roughly 20 characters so it does not overhang.
auth-enter-password = Enter Password

# Stands in for the person's name above the field when nobody has been
# identified yet — the greeter before a username is typed. Drawn 22pt bold and
# centred on a 380pt card; two or three words at most.
auth-sign-in = Sign in

# strftime pattern for the time in the large clock above the login/lock card,
# not prose: only the %-codes and the separators between them are yours.
# Change it where the local convention differs — %-I:%M %p for a 12-hour
# locale. The digits render at 46pt, so keep the result short.
auth-clock-time-format = %H:%M

# strftime pattern for the date under that clock, again not prose. Reorder the
# parts and change the punctuation to suit the locale (German would be
# "%A, %-d. %B"); the weekday and month names are translated by the system, so
# do not spell them out here. Renders at 15pt in a 360pt box.
auth-clock-date-format = %A %-d %B

### otto-greeter — the login screen shown before any session exists.
### Everything here is drawn on the login card, centred on the wallpaper.
### The card is narrow: prompts sit above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field while the login screen is asking who is logging
# in. One line, above a text field roughly 20 characters wide — keep it to one
# or two words.
greeter-prompt-username = Username

# Label above the input field once a password is what is being asked for.
# Replaces the username label in the same place, same width.
greeter-prompt-password = Password

# Label above the field during the pause between the username being submitted
# and the login service asking its first question. It replaces the prompt, so
# it must fit the same one-line slot. Ends in an ellipsis: work is in progress.
greeter-prompt-authenticating = Authenticating…

# Status line under the field: the login service (greetd) could not be reached
# or stopped responding mid-login. { $error } is the operating system's own
# error text and arrives in English. The line is clipped, not wrapped, so keep
# the part before the error short.
greeter-error-service-unavailable = Login service unavailable: { $error }

# Status line under the field: the login service closed the connection while a
# login was in progress. The screen has returned to the username field.
greeter-error-service-gone = Login service went away

# Status line under the field: the session was asked to start and the login
# screen is still here several seconds later, so the session did not launch.
# { $session } is the session's own name from its .desktop file ("Otto",
# "GNOME") and is never translated.
greeter-error-session-did-not-start = { $session } did not start

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the session starts. One short line.
greeter-status-authenticated = Authenticated

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
greeter-status-place-finger = Place your finger on the reader

# As above, for a swipe reader rather than one you rest a finger on.
greeter-status-swipe-finger = Swipe your finger across the reader

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names, in the middle of the sentence
# — reorder the line freely, but keep it to the same one clipped line. The
# lock screen says the same thing in lock-status-*-named-finger; the two are
# separate keys because the two screens are separate places.
greeter-status-place-named-finger = Place your { $finger } on the reader
greeter-status-swipe-named-finger = Swipe your { $finger } across the reader

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
greeter-status-no-match = Fingerprint not recognised

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
greeter-status-waiting-for-reader = Waiting for the fingerprint reader…

# Replaces the input field entirely once the login has succeeded and the
# session is being launched. Centred on the card, one short line.
greeter-status-starting-session = Starting session…

# Status line under the field: the system refused the suspend request from the
# login screen (a policy decision, not a failure). One short line.
greeter-power-suspend-denied = Not permitted to suspend

# As above, for the restart request.
greeter-power-restart-denied = Not permitted to restart

# As above, for the shut down request.
greeter-power-shutdown-denied = Not permitted to shut down

# Status line under the field: the suspend request could not be run at all —
# the system tool behind it is missing or failed to launch. One short line.
greeter-power-suspend-failed = Could not suspend

# Status line under the field: the system refused the hibernate request from
# the login screen (a policy decision, not a failure). One short line.
greeter-power-hibernate-denied = Not permitted to hibernate

# Status line under the field: the hibernate request could not be run at all.
# One short line.
greeter-power-hibernate-failed = Could not hibernate

# As above, for the restart request.
greeter-power-restart-failed = Could not restart

# As above, for the shut down request.
greeter-power-shutdown-failed = Could not shut down

### otto-lock — the lock screen shown over a running session.
### Everything here is drawn on the unlock card, centred on each screen.
### The card is narrow: the prompt sits above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field on the lock screen. Also the fallback when the
# authentication stack asks a question with no readable text of its own.
# One line, above a field roughly 20 characters wide — one or two words.
lock-prompt-password = Password

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the screen unlocks. One short line.
lock-status-authenticated = Authenticated

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
lock-status-place-finger = Place your finger on the reader

# As above, for a swipe reader rather than one you rest a finger on.
lock-status-swipe-finger = Swipe your finger across the reader

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names below, in the middle of the
# sentence — reorder the line freely, but keep it to the same one clipped line.
lock-status-place-named-finger = Place your { $finger } on the reader
lock-status-swipe-named-finger = Swipe your { $finger } across the reader

# The ten fingers a fingerprint reader can ask for by name, as they appear
# inside the two lines above and nowhere else. Lower case, no article: the
# sentence supplies it. If the local grammar needs an article or a possessive
# glued to the name, move it out of the sentence and into these instead.
auth-finger-left-thumb = left thumb
auth-finger-left-index = left index finger
auth-finger-left-middle = left middle finger
auth-finger-left-ring = left ring finger
auth-finger-left-little = left little finger
auth-finger-right-thumb = right thumb
auth-finger-right-index = right index finger
auth-finger-right-middle = right middle finger
auth-finger-right-ring = right ring finger
auth-finger-right-little = right little finger

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
lock-status-no-match = Fingerprint not recognised

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
lock-status-waiting-for-reader = Waiting for the fingerprint reader…

# Status line under the field: the lock screen could not work out whose
# session it is locking, so there is no account to authenticate against.
# Rare, and not recoverable from the lock screen. One line.
lock-error-no-user = No user to authenticate

# Status line under the field: the authentication stack stopped answering
# part-way through an attempt. The card offers another try afterwards.
lock-error-service-failed = Authentication service failed

# Status line under the field: the account name of the locked session cannot
# be used for authentication (it contains something the stack rejects).
lock-error-invalid-user = Invalid user name

# Status line under the field: the authentication stack could not be started
# at all, so no password can be checked.
lock-error-unavailable = Authentication is unavailable

# Status line under the field: an attempt failed and the authentication stack
# gave no reason. { $status } is its numeric result code, shown so a support
# request has something to quote; do not translate it.
lock-error-auth-failed = Authentication failed ({ $status })

# Status line under the field: the system refused the suspend request from the
# lock screen (a policy decision, not a failure). One short line.
lock-power-suspend-denied = Not permitted to suspend

# As above, for the restart request.
lock-power-restart-denied = Not permitted to restart

# As above, for the shut down request.
lock-power-shutdown-denied = Not permitted to shut down

# Status line under the field: the suspend request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
# The line is clipped, not wrapped, so keep the part before the error short.
lock-power-suspend-failed = Could not suspend: { $error }

# Status line under the field: the system refused the hibernate request from
# the lock screen (a policy decision, not a failure). One short line.
lock-power-hibernate-denied = Not permitted to hibernate

# Status line under the field: the hibernate request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
lock-power-hibernate-failed = Could not hibernate: { $error }

# As above, for the restart request.
lock-power-restart-failed = Could not restart: { $error }

# As above, for the shut down request.
lock-power-shutdown-failed = Could not shut down: { $error }


## Quick Look and the islands
##
## The previewer: press space on a file and see it. Everything here is drawn
## inside a small card floating over the file list, so nothing has much room.
## The card is roughly 300–600 px wide.
##
## Most of these strings are produced by a sandboxed worker process that
## parses the file. When it cannot show anything, the reason below *is* the
## preview — it fills the card. Those reasons are lower-case and start
## mid-sentence on purpose: they read as a continuation of "no preview".


## Peek — card labels
##
## Fact keys: the left-hand column of a card's detail list. One or two words,
## drawn in a narrow column — keep them short. Title case in English.

# Column heading for the file's type, e.g. "JPEG", "PDF". Max ~12 characters.
peek-fact-kind = Kind
# Column heading for the file's size on disk. Max ~12 characters.
peek-fact-size = Size
# Column heading for an image's or a video's pixel dimensions. Max ~12 characters.
peek-fact-dimensions = Dimensions
# Column heading for a video's or an audio track's running time. Max ~12 characters.
peek-fact-duration = Duration
# Column heading for an image's total pixel count, in megapixels. Max ~12 characters.
peek-fact-pixels = Pixels
# Column heading for a PDF's page count. Max ~12 characters.
peek-fact-pages = Pages
# Column heading for a PDF's document title, taken from the document itself.
# Max ~12 characters.
peek-fact-title = Title
# Column heading for a song's performer, from its ID3 tags. Max ~12 characters.
peek-fact-artist = Artist
# Column heading for a song's album, from its ID3 tags. Max ~12 characters.
peek-fact-album = Album
# Column heading for a song's year of release, from its ID3 tags. Max ~12 characters.
peek-fact-year = Year

# Subtitle of the card for a file that is zero bytes long. Shown under the
# file's name in place of its type.
peek-empty-file = Empty file
# Subtitle for an image with too many pixels to decode safely. Its real
# dimensions are still listed below it.
peek-image-too-large = Too large to preview
# The value beside "Pixels" on that card. $count is a whole number of
# megapixels.
peek-megapixels = { $count } megapixels
# Subtitle for a PDF when no page rasteriser is installed. $packages is a
# comma-separated list of package names — pdftoppm's package and so on — and
# is not translated. Wraps to two lines if it has to.
peek-pdf-install-rasteriser = Install one of: { $packages } — to see the pages
# Which page of a PDF the panel is showing, in the corner of its title strip.
# $page and $pages are whole numbers. Very little room — keep it to a few
# characters, and drop the word for "page" if the language can.
peek-page-of = { $page } / { $pages }


## Studio — menus and the keyboard shortcuts sheet
##
## Studio's menus in the top bar, and the sheet (Help › Keyboard Shortcuts)
## that lists every command with its key.

studio-menu-file = File
studio-menu-edit = Edit
studio-menu-marks = Marks
studio-menu-view = View
studio-menu-help = Help
studio-close = Close Window
studio-undo = Undo
studio-redo = Redo
studio-copy = Copy
studio-select-all = Select All
# The pen for pointing things out to the agent: a press on the document
# draws a mark the agent reads.
studio-pen = Point Out to Agent
# Toggle: whether the marks show over the document.
studio-show-marks = Show Marks
# Takes away the person's last mark not yet sent.
studio-delete-mark = Delete Last Mark
studio-zoom-in = Zoom In
studio-zoom-out = Zoom Out
studio-zoom-fit = Zoom to Fit
studio-previous-page = Previous Page
studio-next-page = Next Page
studio-sidebar = Show Pages
studio-chat = Show Chat
studio-shortcuts = Keyboard Shortcuts
# Sections of the sheet for keys that are in no menu.
studio-sheet-document = Document
studio-sheet-chat = Chat
studio-sheet-scroll = Scroll
studio-sheet-page = Next screen
studio-sheet-ends = Top and bottom
studio-sheet-zoom-pointer = Zoom at the pointer
studio-sheet-stop = Put the pen down
studio-sheet-send = Send
studio-sheet-dictate = Dictate
studio-sheet-stop-agent = Stop the agent
studio-sheet-to-document = Back to the document
# Over the sheet: the Cmd key does what Ctrl does in every shortcut.
studio-sheet-cmd = Cmd works wherever Ctrl does
# Toggle: the strip of tools that fill in and mark up a PDF, written into
# the file itself.
studio-markup = Markup Tools
# Writes a PDF's form and markup changes over the file.
studio-save = Save
# Saves the PDF under another name or in another folder, and carries on with that file.
studio-save-as = Save As…
# The save dialog's title.
studio-save-as-title = Save a Copy
# The open dialog's title, asked when Studio starts with no file named.
studio-open-title = Open in Studio
# The open dialog's filters: everything Studio shows, and pictures alone.
studio-open-filter-all = Pictures and documents
studio-open-filter-pictures = Pictures
# The empty window under the open dialog, when Studio starts with no file.
studio-pick-hint = Choose a file to open
# The line under the file's name in the header: how many pages it has.
studio-subtitle-pages =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
# The same line, while the file holds changes not yet saved.
studio-subtitle-edited = Edited
# Asked when a window with unsaved changes is closed. $name is the file's name.
studio-close-title = Save changes to { $name }?
studio-close-body = Your changes are lost if you don't save them.
studio-close-discard = Don't Save
studio-close-cancel = Cancel
# Asked when saving would replace changes made to the file by another app
# since it was opened. $name is the file's name.
studio-changed-title = { $name } changed on disk
studio-changed-body = Saving replaces the changes made to it elsewhere.
# Saves over the file anyway, replacing the changes made elsewhere.
studio-changed-overwrite = Save Anyway
# Shown when a PDF's changes couldn't be written; the reason follows on its
# own line. $name is the file's name.
studio-save-failed-title = { $name } couldn't be saved
studio-save-failed-body = Save a copy somewhere else to keep your changes.
# Deletes the highlight, drawing, text or signature selected on the page.
studio-delete-selection = Delete Selection
studio-sheet-next-field = Next form field
# The card a signature is drawn on, once, before it is placed on a PDF.
studio-signature-title = Draw your signature
studio-signature-hint = Sign above the line
studio-signature-clear = Clear
studio-signature-cancel = Cancel
studio-signature-done = Done
# The Markup menu: the strip's tools, each picked as a click on it would.
studio-menu-markup = Markup
studio-markup-select = Select
studio-markup-highlight = Highlight
studio-markup-underline = Underline
studio-markup-strike-out = Strike Out
studio-markup-draw = Draw
studio-markup-text = Text
studio-markup-signature = Signature
# The Markup menu's signature commands, also under the strip's signature button.
studio-new-signature = Draw New Signature…
studio-signature-from-photo = Take a Photo…
studio-manage-signatures = Manage Signatures…
# A kept signature in the signature button's menu, for a screen reader; the
# menu draws the signature itself. $number counts from 1.
studio-signature-row = Signature { $number }
# The card that takes a signature from the camera or a picture.
studio-photo-title = Signature from a photo
studio-photo-hint = Sign on plain paper and hold it up to the camera.
# Said where the camera shows, while there is no picture yet.
studio-photo-asking = Asking for the camera…
studio-photo-starting = Starting the camera…
studio-photo-no-camera = No camera found
studio-photo-refused = Studio isn't allowed to use the camera
studio-photo-failed = The camera stopped working
studio-photo-picture-failed = That picture couldn't be opened
# Where the signature found in the picture shows, before there is one.
studio-photo-result-empty = Your signature shows up here
# The slider for how dark ink has to be to count as the signature.
studio-photo-contrast = Contrast
studio-photo-choose = Choose a Picture…
studio-photo-use = Use
# The title of the dialog that asks for a picture of a signature.
studio-photo-open-title = Choose a Picture of Your Signature
# The card listing the kept signatures, each with a button to delete it.
studio-manage-title = Your signatures
studio-manage-empty = No signatures yet
studio-manage-delete = Delete

## Preview — chat

# The chat field beside a file in Preview, before anything is typed.
# $name is the file's name.
preview-chat-placeholder = Ask about { $name }
# Shown in the empty chat beside a file, until something is asked.
preview-chat-empty = Ask an agent about this file, or to change it.
# Over the chat field in Preview, when marks drawn on the file will go with
# the next message. $marks lists their numbers ("1, 2"); $count is how many.
preview-chat-marks = { $count ->
    [one] Mark { $marks } goes with your message
   *[other] Marks { $marks } go with your message
}


## Peek — listings
##
## A folder or an archive is previewed as a list of what is inside, with one
## summary line under it.

# Summary line for a folder with nothing in it.
peek-empty-folder = Empty folder
# Summary line for a folder or archive: how many entries it holds. Hidden
# entries are counted.
peek-item-count =
    { $count ->
        [one] { $count } item
       *[other] { $count } items
    }
# Summary line for an archive, joining the entry count to the archive's own
# size on disk. $items is peek-item-count, $size is a formatted byte
# count. The dash is an em dash.
peek-archive-summary = { $items } — { $size }


## Peek — nothing to show
##
## Each of these fills the card in place of a preview, so a person reads it
## instead of seeing the file. They state what happened and stop. Lower case,
## no full stop: they are shown as a sentence fragment.
##
## $error is an operating-system message, which arrives in whatever language
## the system libraries produce and is usually English. Keep it at the end.

# The file is a pipe, socket or device — opening it could block forever.
peek-error-not-previewable = this is not a file that can be previewed
# The file's metadata could not be read.
peek-error-stat-file = cannot stat the file: { $error }
# The file's bytes could not be read. Also used by the text previewer.
peek-error-read-file = cannot read the file: { $error }
# The file cannot be rewound, so it cannot be identified and then read.
peek-error-not-seekable = the file is not seekable
# The worker refused to parse the file because it could not confine itself
# first. Parsing an untrusted file uncontained is not something Otto does.
peek-error-sandbox = could not sandbox the previewer: { $error }

# Image previewer.
peek-error-read-image = cannot read the image: { $error }
# The bytes are an image format this build has no decoder for.
peek-error-image-unsupported = not an image this build can decode
peek-error-image-no-size = the image reports no size
peek-error-image-decode = the image did not decode: { $error }
peek-error-image-readback = the decoded image could not be read back

# SVG previewer. "the drawing" means the SVG, as distinct from a photograph.
peek-error-read-drawing = cannot read the drawing: { $error }
peek-error-drawing-parse = the drawing could not be parsed
peek-error-drawing-surface = no surface to render it on
peek-error-drawing-readback = the drawing could not be read back

# Text previewer: the bytes are not text in UTF-8 or in Latin-1.
peek-error-not-text = this file is not text in any encoding Otto reads

# PDF previewer.
peek-error-read-document = cannot read the document: { $error }
peek-error-page-readback = the rendered page could not be read

# Folder listing.
peek-error-read-folder = cannot read the folder

## The worker process itself failed. "the previewer" is the separate program
## that parses the file; a person never sees it by name anywhere else, so
## describing it as "the previewer" rather than naming it is deliberate.

peek-error-previewer-missing = cannot find the previewer: { $error }
peek-error-previewer-start = cannot start the previewer: { $error }
peek-error-previewer-no-output = the previewer produced no output
peek-error-previewer-unreadable = the previewer produced something unreadable
peek-error-previewer-failed = the previewer failed: { $error }
# The worker was still going after the deadline and was killed.
peek-error-timeout = this file took too long to preview

## Islands
##
## The dynamic island: the small dark bubble at the top of the screen that
## grows into a notification card, and the permission dialogs the portal
## raises through it. Space is very tight — a card is about 320 px wide and
## 64 px tall, drawn at 9–13 px.


## Islands — notification card

# Shown in the open music island in place of the level bars, when the
# track plays on a phone or a network speaker and nothing plays on this
# computer. Beside a small glyph, in about 200 px at 10 px.
islands-music-elsewhere = Playing on another device
islands-dictation = Listening…
islands-dictation-sending = Sending…
islands-dictation-needs-model = Dictation needs a model
islands-dictation-needs-model-body = Click to download one in Settings

# The button that dismisses a notification card. Drawn inside a fixed 40 px
# column at 9 px, so it must fit in roughly 7 characters — a shorter word is
# better than a truer one here.
islands-close = Close

# Age of a notification, shown at the bottom right of its card. Under a
# minute old.
islands-elapsed-just-now = just now
# Age of a notification between one minute and an hour old. $count is whole
# minutes. English abbreviates hard ("5m ago") because there is no room for
# more; keep it to about 7 characters.
islands-elapsed-minutes = { $count }m ago
# Age of a notification an hour or more old. $count is whole hours. Same
# width constraint as above.
islands-elapsed-hours = { $count }h ago


## Islands — permission dialogs
##
## Default button labels for a dialog raised by the desktop portal — screen
## sharing, file access. An application may supply its own labels instead, in
## which case these are not used. Buttons are side by side and narrow: one
## word each.

# Grants the request outright, when the dialog asks nothing else.
islands-dialog-allow = Allow
# Grants the request when the dialog also asks the person to choose something
# — which screen to share, for instance — so it carries them onward rather
# than simply consenting.
islands-dialog-continue = Continue
# Refuses the request.
islands-dialog-deny = Deny


## Islands — agents' questions
##
## An agent (Claude, say) asking the person something: one question a page,
## with the options as rows beneath it. The dialog owns these words, not the
## agent — only the question and its options come from the agent itself.
## Buttons sit side by side and narrow: one word each.

# Sends the answers back to the agent, on the last (or only) question.
islands-dialog-answer = Answer
# Leaves every question unanswered and lets the agent carry on without them.
islands-dialog-skip = Skip
# Goes on to the next question, keeping what has been picked so far. Shown in
# the place of "Answer" until the last question.
islands-dialog-next = Next
# Goes back to the question before. A small button at the top-left corner; the
# chevron pointing back is drawn, so the word alone belongs here.
islands-dialog-back = Back
# Which question of how many this is: a caption on its own line between the
# options and the buttons, shown whenever there is more than one question.
islands-dialog-page = { $current } of { $total }
# Under a question that takes any number of answers, where the rows are
# toggles rather than a single choice. No full stop: it is a hint, not a
# sentence of instructions.
islands-dialog-multi-hint = Pick any that apply


## Accessibility
##
## Spoken by a screen reader, never drawn on screen, so these are the only
## strings in the catalogue with no width limit — say the whole thing rather
## than abbreviating. They name parts of the desktop a sighted person
## recognises by shape: read them as answers to "what is this?".

# The dock itself, as one object; the icons inside it are named
# individually by the application they launch.
a11y-dock = Dock
# Said after an application's name in the dock, for the dot under the icon.
a11y-app-running = Running
a11y-app-not-running = Not running
# The panel that appears while the switch-application keys are held.
a11y-app-switcher = Application switcher
# The list of open windows shown by the overview.
a11y-windows = Windows
# The strip of workspaces shown by the overview.
a11y-workspaces = Workspaces
# A window that reports no title of its own.
a11y-untitled-window = Untitled window
# The bar across the top of the screen.
a11y-menu-bar = Menu bar
# The right-hand end of the bar, holding the clock and the tray icons.
a11y-status = Status
# A tray icon whose application gave it no name of its own. $number
# counts from 1, left to right.
a11y-tray-item = Tray item { $number }
# The stack of notification islands.
a11y-notifications = Notifications
# The sidebar of Settings, listing its panes.
a11y-categories = Categories
# The search field at the top of Settings' sidebar.
a11y-search-settings = Search settings
# The launcher's list of matches for what has been typed.
a11y-results = Results
# Names the Settings pane when no pane is selected.
a11y-settings = Settings
# Quick Look's contents, when it is showing something with no pages.
a11y-preview = Preview
a11y-preview-page = Preview, page { $page } of { $pages }
# A scrollable document of several pages.
a11y-preview-pages = Preview, { $pages } pages
# Said of a preview that shows only the beginning of a long file.
a11y-preview-shortened = Preview, shortened


## otto-authorize — the panel that asks for the password before a sensitive setting changes.

authorize-cancel = Cancel
# Under the password field when the password or fingerprint was not accepted.
authorize-error-failed = Authentication failed

## otto-authorize --polkit-agent — the same panel, when a program asks polkit for something that needs a password.
## Under polkit's own message, a line names the program that asked.

# The program that asked: its name and the folder it runs from.
authorize-path-in = { $name } (in { $dir })
# In place of the program's name when the program that asked cannot be found.
polkit-unknown-program = An unknown program

## Settings › Notifications: Do Not Disturb, the top bar's bell, and what
## each app's notifications do.

settings-pane-notifications = Notifications
notifications-do-not-disturb = Do Not Disturb
notifications-do-not-disturb-detail = New notifications go straight into their stack without opening, unless they're urgent
notifications-show-in-top-bar = Show in the top bar
notifications-show-in-top-bar-detail = A bell with a menu to turn Do Not Disturb on and off
notifications-group-apps = Apps
notifications-apps-none = No app has sent a notification yet
# What an app's notifications do, picked per app.
notifications-delivery-banners = Banners
notifications-delivery-stack-only = Stack Only
notifications-delivery-off = Off

## Settings › Privacy: what apps were allowed, read from xdg-permission-store.

privacy-applies-to-unsandboxed = applies to every app outside a sandbox
privacy-app-unsandboxed = Apps outside a sandbox
privacy-decision-allow = Allow
privacy-decision-ask = Ask
privacy-decision-deny = Don't Allow
privacy-forget = Forget
privacy-group-screen = Screen sharing
privacy-reading = Reading…
privacy-remembered-by = remembered by { $desktop }
privacy-remote-desktop = Controls your mouse and keyboard and sees your screen
privacy-reset = Reset
privacy-screencast = Records your screen
privacy-screencast-monitor = Records the screen { $screen }
privacy-screencast-window = Records a window
privacy-screen-none = No app is remembered as allowed to share your screen
privacy-screenshot = Takes screenshots
privacy-screenshot-allowed = Takes screenshots without asking
privacy-screenshot-denied = Not allowed to take screenshots
privacy-store-unavailable = Can't read what apps were allowed
privacy-store-unavailable-detail = The permission store (xdg-permission-store, part of xdg-desktop-portal) isn't available
settings-pane-privacy = Privacy

## The screen-sharing picker.

# A checkbox in the screen-sharing picker. { $app } is the app asking.
screencast-picker-remember = Remember for { $app }

## Users pane

settings-pane-account = Users
settings-account-picture = Picture
settings-account-picture-detail = Shown on the login and lock screens
settings-account-choose-picture = Choose a Picture
settings-account-picture-unreadable = That file isn't an image Otto can read
settings-account-full-name = Full name
settings-account-name = Account name
settings-account-type = Account type
settings-account-type-administrator = Administrator
settings-account-type-standard = Standard
settings-account-no-accountsservice = Can't be changed here: AccountsService isn't running
settings-account-not-permitted = The system didn't allow this change
settings-group-password = Password
settings-account-current-password = Current password
settings-account-new-password = New password
settings-account-confirm-password = Confirm new password
settings-account-change-password = Change Password
settings-account-change-password-ellipsis = Change Password…
settings-account-password-detail = Used to log in, unlock the screen and approve changes
settings-account-password-changing = Changing password…
settings-account-password-changed = Password changed
settings-account-password-missing = Type your current password and a new one
settings-account-password-mismatch = The new passwords don't match
settings-account-password-same = The new password is the same as the current one
settings-account-password-wrong-current = The current password is wrong
settings-account-password-failed = The password couldn't be changed
settings-account-reset-password-ellipsis = Reset Password…
settings-account-reset-detail = Set a new password for this account
settings-account-working = Waiting for the system…
settings-users-you = { $kind } · You
settings-users-reset-title = Reset Password for { $name }
settings-users-reset-action = Reset Password
settings-users-add-title = Add User
settings-users-add-action = Add User
settings-users-delete-title = Delete { $name }?
settings-users-delete-body = They will no longer be able to log in. Their home folder is kept.
settings-users-delete-action = Delete User
settings-users-invalid-name = Account names start with a lower-case letter and use only a–z, 0–9, - and _
settings-users-name-taken = There's already an account with that name
settings-users-password-missing = Type a password for the account

## Settings › Dictation: speech typed into a text field, recognised on this
## computer by a speech model that is downloaded here.

settings-pane-dictation = Dictation
# Ctrl+D is the launcher's key and Ctrl+Alt+M the shipped shortcut.
settings-dictation-intro = Speech typed into a text field, recognised on this computer. Ctrl+D dictates in the launcher, and Ctrl+Alt+M in other apps. With no text field focused, the words go to Ask.
# The speech model dictation runs on; the pop-up lists the downloaded ones.
settings-dictation-model = Model
settings-dictation-model-missing = { $name } isn't downloaded yet ({ $size }). Download it to start dictating.
# The list of speech models that can be downloaded.
settings-dictation-models = Models
settings-dictation-models-checking = Checking…
# otto-stt is the speech service, a program name.
settings-dictation-models-unavailable = The speech service, otto-stt, isn't installed or didn't start.
settings-dictation-download = Download
settings-dictation-cancel = Cancel
# Makes this downloaded model the one dictation uses.
settings-dictation-use = Use
settings-dictation-remove = Remove
settings-dictation-show = Show
settings-dictation-hide = Hide
# The row past the short list of models; $count is how many it hides.
settings-dictation-more-models = { $count } more models
settings-dictation-fewer-models = Fewer models
settings-dictation-more-models-detail = For other languages, or larger and more accurate.
# Shown in place of the buttons on the model dictation uses.
settings-dictation-in-use = In use
# $done and $total are sizes, such as 120 MB and 731 MB.
settings-dictation-downloading = Downloading… { $done } of { $total }
# $error is the reason, as the download reported it.
settings-dictation-download-failed = The download didn't finish: { $error }
settings-dictation-language = Language
# Lets the model work out the language itself.
settings-dictation-language-auto = Automatic
settings-dictation-language-detail = The language spoken. Models that hear several languages work it out on Automatic.
settings-dictation-sounds = Sounds
settings-dictation-sounds-detail = A sound when the microphone opens and another when it closes
settings-dictation-caps-lock = Dictate with Caps Lock
settings-dictation-caps-lock-detail = Caps Lock starts and stops dictation instead of typing capitals. Its light is on while dictation listens
settings-dictation-caps-lock-remapped = Your keyboard options already give Caps Lock another job, so it keeps that one
settings-dictation-autostart = Start dictation at login
settings-dictation-autostart-detail = Starts otto-dictate with the session, like the top bar. It applies at the next login

## otto-mixer: the PipeWire graph as a patchbay (Graph), and the sound
## server's rate and buffer size (Engine). A card is about 220 px wide; the
## toolbar and the banner share one line with their buttons.

audio-title = Mixer
audio-window-title = Otto Mixer — { $pane }
audio-pane-graph = Graph
audio-pane-engine = Engine
audio-no-server-title = The sound server isn't running
audio-no-server-body = Mixer will connect as soon as PipeWire starts.
audio-no-server-start = Start PipeWire
audio-graph-empty = Nothing to show with these filters
audio-filter-audio = Audio
audio-filter-midi = MIDI
audio-filter-video = Video
# Zooms the canvas so every card is in view.
audio-fit = Fit
# The toolbar's key to the wires: solid ones are kept by the audio service.
audio-legend-saved = Saved
audio-legend-unsaved = Not saved
# Headings over the canvas's default columns.
audio-column-sources = Sources
audio-column-between = Effects and virtual devices
audio-column-destinations = Destinations
audio-column-midi-video = MIDI and video
# The title bar's readout of the engine, e.g. "48 kHz · 256 · 5.3 ms".
audio-readout = { $rate } · { $frames } · { $ms } ms
# Saves every link on the canvas so the audio service puts them back.
audio-save-routing = Save Routing
# On the selected wire.
audio-save-link = Save Link
audio-forget-link = Forget
audio-remove-link = Remove
audio-service-down = Saved links aren't kept while the audio service is off.
audio-service-start = Start Service
# The sidebar's foot: whether the audio service is keeping saved links.
audio-service-on = Audio service running
audio-service-off = Audio service is off
# What a card stands for, under its name.
audio-role-playing = Plays sound
audio-role-recording = Records
audio-role-output-device = Output device
audio-role-input-device = Input device
audio-role-virtual-output = Virtual output
audio-role-virtual-input = Virtual input
audio-role-airplay = AirPlay speaker
audio-role-duplex = Input and output
audio-role-midi = MIDI
audio-role-video = Video
audio-role-other = Other
# A folded row with more channels than fit, e.g. "8 channels".
audio-channels = { $count } channels
# A sink's monitor ports folded into one row, e.g. "Monitor FL FR".
audio-monitor = Monitor { $channels }
audio-state-running = Running
audio-state-idle = Idle
audio-state-suspended = Suspended
audio-state-error = Error
audio-state-creating = Starting
audio-detail-app = App
audio-detail-class = Media class
audio-detail-state = State
# How saved links name this node across plugs and restarts.
audio-detail-identity = Saved as
# Over the details panel's name.
audio-detail-selected = Selected
audio-detail-format = Format
audio-detail-latency = Latency
audio-detail-delay = Delay
# A channel count in the format, e.g. "F32 · 48 kHz · 2 ch".
audio-detail-channels = { $count } ch
audio-detail-links = Connections
audio-detail-no-links = Not linked to anything
# A connection the audio service keeps.
audio-detail-saved = Saved
# Saves one connection, from the details panel.
audio-save = Save
# Connections past the ones listed, e.g. "3 more".
audio-detail-more-links = { $count } more
# The node's raw PipeWire properties, folded away, e.g. "Properties (42)".
audio-detail-properties-count = Properties ({ $count })
audio-engine-title = Engine
audio-engine-rate = Sample rate
audio-engine-rate-auto = { $rate }, chosen by the engine
audio-engine-rate-forced = { $rate }, set here
# Lets the engine pick the value itself.
audio-engine-auto = Auto
# A sample rate, e.g. "48 kHz" or "44.1 kHz".
audio-khz = { $value } kHz
audio-engine-quantum = Buffer size
# Under the buffer tiles, e.g. "Default 1024, from 32 to 2048 frames".
audio-engine-quantum-range-short = Default { $default }, from { $min } to { $max } frames
audio-engine-intro = How often the sound server runs, and how much sound it handles each time.
audio-engine-latency-now = Latency now
# e.g. "256 frames at 48000 Hz"
audio-engine-frames-at = { $frames } frames at { $rate } Hz
# A value forced in this app rather than left to the engine.
audio-engine-set-here = Set here
audio-engine-rate-note = Streams at other rates are resampled.
# Milliseconds, alone after a large number, and with one.
audio-ms = ms
audio-ms-value = { $ms } ms
# A rate in a tight control, e.g. "48k" or "44.1k".
audio-khz-short = { $value }k
audio-engine-reset = Reset
audio-engine-note = Changes apply right away. The audio service puts them back when the sound server restarts.
audio-pane-devices = Devices
audio-devices-title = Devices
audio-devices-intro = Changes apply right away and the sound server remembers them.
audio-devices-empty = No sound devices
# Row labels on a device's card.
audio-devices-profile = Profile
audio-devices-codec = Codec
audio-devices-output-port = Output port
audio-devices-input-port = Input port
# Where the device's volume is set: on its own hardware mixer, or in software.
audio-devices-volume = Volume control
audio-devices-volume-hardware = Hardware
audio-devices-volume-software = Software
# When output and input differ, e.g. "Output: Hardware · Input: Software".
audio-devices-volume-output = Output: { $control }
audio-devices-volume-input = Input: { $control }
# A port with nothing plugged in, e.g. "Headphones (unplugged)".
audio-devices-unplugged = { $port } (unplugged)
# Under a Bluetooth device's codecs.
audio-devices-codec-note = Switching codec interrupts the sound for a moment.
# Beside a device's name: the channels it records and plays now, e.g. "2 in · 2 out".
audio-devices-inputs = { $count } in
audio-devices-outputs = { $count } out
# Beside a device's name when its profile is Off.
audio-devices-off = Off
# What a device is, under its name.
audio-devices-kind-bluetooth = Bluetooth device
audio-devices-kind-bluetooth-headphones = Bluetooth headphones
audio-devices-kind-bluetooth-headset = Bluetooth headset
audio-devices-kind-bluetooth-speaker = Bluetooth speaker
audio-devices-kind-usb = USB audio
audio-devices-kind-built-in = Built-in audio
audio-devices-kind-other = Sound card

# The AirPlay speakers card under the device cards: a switch that has the
# audio service look for AirPlay speakers on the network.
audio-airplay-title = AirPlay speakers
audio-airplay-intro = Play on AirPlay speakers and receivers on your network.
audio-airplay-service-down = AirPlay speakers show up only while the audio service runs.
# { $package } is a package name, such as pipewire-zeroconf.
audio-airplay-missing-module = AirPlay needs { $package }, which isn't installed.
# The command is typed as is; keep it untranslated.
audio-airplay-missing-avahi = AirPlay needs Avahi to find speakers. Turn it on with: systemctl enable --now avahi-daemon
audio-airplay-searching = Looking for speakers on your network…
# Beside a speaker that's playing now; the others say audio-airplay-tag.
audio-airplay-playing = Playing
audio-airplay-tag = AirPlay
audio-airplay-delay = AirPlay speakers play about 2 seconds late, so they won't keep in sync with video.
# The value of the Delay fact in the Graph's details panel.
audio-airplay-delay-short = About 2 s, over the network

## otto-mixer — Virtual devices: outputs, inputs and loopbacks the audio
## service makes. The cards are about 260 px wide; the form's labels sit in a
## column of about 78 px.

audio-pane-virtual = Virtual devices
audio-virtual-title = Virtual devices
audio-virtual-intro = Outputs, inputs and loopbacks the audio service makes. Apps see them like any other device.
audio-virtual-service-down = Virtual devices exist only while the audio service runs.
audio-virtual-new-heading = New virtual device
audio-virtual-name = Name
# Greyed out in the empty name field.
audio-virtual-name-placeholder = Stream mix, Call input…
audio-virtual-kind = Kind
audio-virtual-channels = Channels
audio-virtual-add = Add
audio-virtual-kind-output = Output
audio-virtual-kind-input = Input
# Plays what reaches its input straight out of its output.
audio-virtual-kind-loopback = Loopback
audio-virtual-about-output = Apps play into it like a speaker. What they play comes out of its monitor, for another app to record.
audio-virtual-about-input = Apps record from it like a microphone. Link anything into it on Graph.
audio-virtual-about-loopback = Passes its input straight to its output. It starts unlinked: link both sides on Graph.
# Channel layouts. 5.1 and 7.1 are surround layouts; keep the numbers.
audio-virtual-mono = Mono
audio-virtual-stereo = Stereo
audio-virtual-quad = Quad
audio-virtual-surround-51 = 5.1
audio-virtual-surround-71 = 7.1
audio-virtual-made-heading = Devices
audio-virtual-none = No virtual devices yet
# Under a device's name, e.g. "Output · Stereo".
audio-virtual-card-kind = { $kind } · { $channels }
# The service runs but the device has not appeared yet.
audio-virtual-state-waiting = Being made
audio-virtual-state-no-service = Made when the audio service starts
audio-virtual-rename = Rename
audio-virtual-remove = Remove
audio-virtual-save-name = Save
audio-virtual-cancel = Cancel
# Example devices the offscreen preview shows when none are saved.
audio-virtual-sample-output = Stream mix
audio-virtual-sample-input = Call input
audio-virtual-sample-loopback = Mic monitor

# The Graph section's view switch, in its toolbar: cards and wires, a grid
# of sources against destinations, or one row per path the sound takes.
audio-view-patchbay = Patchbay
audio-view-matrix = Matrix
audio-view-lanes = Lanes
# The matrix's top-left corner: rows are where sound comes from, columns
# where it goes.
audio-matrix-corner = From ↓ · To →
# Over the Lanes view, which shows links but does not make them.
audio-lanes-note = Each lane follows the sound from where it starts to where it ends. Link on the Patchbay or the Matrix.
audio-lanes-empty = Nothing is linked with these filters
## otto-mixer — Effects: equalisers, limiters, compressors and noise
## suppression the audio service hosts, each sitting on a device. The list
## beside the editor is about 230 px wide; band cards are about 130 px wide.

audio-pane-effects = Effects
audio-effects-service-down = Effects exist only while the audio service runs.
# List headings, shown in small capitals.
audio-effects-outputs = Output effects
audio-effects-inputs = Input effects
audio-effects-none = None yet
audio-effects-new = New Effect
# Under an effect's name in the list, e.g. "Equaliser · Headphones".
audio-effects-caption = { $kind } · { $place }
# The list caption of an effect that is switched off.
audio-effects-caption-off = { $caption } · Off
# Where an effect that sits on another effect is, e.g. "after Headphone EQ".
audio-effects-after = after { $name }
audio-effects-kind-equaliser = Equaliser
audio-effects-kind-limiter = Limiter
audio-effects-kind-compressor = Compressor
audio-effects-kind-noise = Noise suppression
audio-effects-about-equaliser = Shapes the sound with up to ten bands, or a headphone profile from AutoEQ.
audio-effects-about-limiter = Keeps peaks under a ceiling, so nothing gets louder than you set.
audio-effects-about-compressor = Evens out loud and quiet passages, for steady listening.
audio-effects-about-noise = Takes background noise out of a voice. For microphones.
audio-effects-kind-voice = Voice cleanup
audio-effects-about-voice = Takes out what your speakers play, so others don't hear themselves, and as you choose, steady noise, keyboard clicks, rumble and uneven loudness. For microphones.
audio-effects-kind-speaker = Speaker correction
audio-effects-about-speaker = Tunes speakers with an impulse response file, like the speaker tuning a laptop maker ships. It can cut the lows first.
# A kind whose plugin is missing, in the new effect form. $package is a
# distribution package name; keep it as it is.
audio-effects-missing = Needs { $package }, which isn't installed
# Over an effect whose plugin is missing.
audio-effects-missing-made = This effect needs { $package }, which isn't installed, so the audio service can't make it.
audio-effects-new-heading = New effect
# Whether the effect is for what plays (output) or what is recorded (input).
audio-effects-side = For
audio-effects-side-output = Output
audio-effects-side-input = Input
# The device the new effect sits on.
audio-effects-device = Device
audio-effects-no-device = No device
audio-effects-add = Add Effect
audio-effects-cancel = Cancel
# Beside the switch that turns the effect on and off.
audio-effects-on = On
audio-effects-remove = Remove
audio-effects-import = Import
# The equaliser's preset pop-up, showing the preset last applied.
audio-effects-preset-custom = Custom
audio-effects-preset-flat = Flat
audio-effects-preset-import = Import AutoEQ File…
# A preset imported from an AutoEQ file named after the headphones.
audio-effects-preset-autoeq = { $name } (AutoEQ)
audio-effects-import-title = Import an AutoEQ Profile
# File dialog filters.
audio-effects-import-filter = AutoEQ profiles (ParametricEQ.txt)
audio-effects-import-all = All files
audio-effects-imported =
    Imported { $count ->
        [one] one band
       *[other] { $count } bands
    }.
audio-effects-imported-skipped =
    Imported { $count ->
        [one] one band
       *[other] { $count } bands
    }; { $skipped ->
        [one] one filter was
       *[other] { $skipped } filters were
    } left out.
audio-effects-import-failed = That file isn't an AutoEQ ParametricEQ profile.
audio-effects-import-unreadable = That file couldn't be read.
# The first step of the chain line when nothing plays through the effect.
audio-effects-chain-no-apps = No apps
# Heading of the frequency response curve, in small capitals.
audio-effects-response = Response
# The gain applied before the bands.
audio-effects-preamp = Preamp
audio-effects-band = Band { $number }
audio-effects-band-low-shelf = Low shelf
audio-effects-band-peak = Peak
audio-effects-band-high-shelf = High shelf
audio-effects-band-low-pass = Low-pass
audio-effects-band-high-pass = High-pass
# Band card rows: frequency, gain and Q (the band's width). Keep them short.
audio-effects-freq = Freq
audio-effects-gain = Gain
audio-effects-q = Q
audio-effects-add-band = Add Band
audio-effects-hint = Drag a point on the curve to move a band; scroll over it to change its width. Drag a value sideways to change it. Every change is heard right away.
# Units. $value is already formatted, with its sign.
audio-effects-db = { $value } dB
audio-effects-hz = { $value } Hz
audio-effects-khz = { $value } kHz
audio-effects-seconds = { $value } s
# A compression ratio, e.g. "4.0:1".
audio-effects-ratio = { $value }:1
audio-effects-percent = { $value } %
audio-effects-param-input-gain = Input gain
audio-effects-param-limit = Ceiling
audio-effects-param-release = Release
audio-effects-param-threshold = Threshold
audio-effects-param-ratio = Ratio
audio-effects-param-attack = Attack
audio-effects-param-knee = Knee
audio-effects-param-makeup = Makeup gain
# How sure noise suppression must be that it hears a voice before it lets
# sound through.
audio-effects-param-voice-threshold = Voice threshold
# How long sound keeps going through after the voice stops.
audio-effects-param-grace = Hold
audio-effects-param-strength = Strength
audio-effects-param-rumble = Cut rumble
audio-effects-param-auto-gain = Even out loudness
audio-effects-param-clicks = Keyboard clicks
audio-effects-level-in = Microphone
audio-effects-level-out = Cleaned
audio-effects-listen = Listen
audio-effects-listen-hint = Use headphones, or the mic hears itself
# Noise suppression's Cleaned row: whether it lets the mic through.
audio-effects-gate-open = Mic open
audio-effects-gate-closed = Muted
# Tips under the noise suppression and voice cleanup controls.
audio-effects-hint-strength = Lower it to let some room sound back if your voice sounds processed.
audio-effects-hint-threshold = How sure it must be that you're talking before your mic opens. Stay quiet and raise it until Cleaned says Muted; lower it if your first words get cut.
audio-effects-hint-grace = How long the mic stays open after you stop. Raise it if the ends of words get cut.
audio-effects-hint-cleaned = The grey part is the sound taken out.
# Example effects the offscreen preview shows when none are saved.
audio-effects-sample-eq = Headphone EQ
audio-effects-sample-mic = Mic cleanup
audio-effects-sample-preset = WH-1000XM5 (AutoEQ)
# Speaker correction: the impulse response file it plays through, and
# Choose File… to pick one.
audio-effects-impulse = Impulse response
audio-effects-impulse-none = None yet, sound passes through as is
audio-effects-choose-file = Choose File…
audio-effects-impulse-title = Choose an Impulse Response
# File dialog filter.
audio-effects-impulse-filter = Impulse responses (.irs, .wav, .flac)
audio-effects-impulse-failed = That impulse response couldn't be copied.
# $file is the impulse response's file name.
audio-effects-impulse-gone = { $file } is missing from Otto's data folder, so the audio service can't make this effect. Choose the file again.
# A switch and a frequency slider: sound below the frequency is cut.
audio-effects-param-highpass = Cut lows below
audio-effects-param-output-gain = Output gain
# Importing an EasyEffects output preset into a speaker correction.
audio-effects-import-easyeffects = Import EasyEffects Preset…
audio-effects-easyeffects-title = Import an EasyEffects Preset
# File dialog filter.
audio-effects-easyeffects-filter = EasyEffects presets (.json)
audio-effects-easyeffects-failed = That file isn't an EasyEffects output preset with a convolver.
# $file is the impulse response the preset names.
audio-effects-easyeffects-find-kernel = The preset's impulse response, { $file }, isn't next to it. Choose it to finish the import.
audio-effects-easyeffects-stopped = Import stopped: the preset needs its impulse response.
audio-effects-easyeffects-imported = Imported the preset with { $file }.
audio-effects-easyeffects-imported-limiter = Imported the preset with { $file }, and put a limiter after it.
# $imported is one of the two lines above; $skipped lists the preset's
# effects this one doesn't do, from the names below.
audio-effects-easyeffects-skipped = { $imported } Skipped { $skipped }.
audio-effects-ee-bass-enhancer = bass enhancer
audio-effects-ee-multiband-compressor = multiband compressor
audio-effects-ee-stereo-tools = stereo tools
audio-effects-ee-limiter = limiter
audio-effects-ee-filter = filter

audio-pane-mixer = Mixer
audio-pane-status = Status
audio-sidebar-advanced = Advanced
audio-status-line-on = Audio service on
audio-status-line-off = Audio service off
audio-status-short-device-missing = { $device } isn't connected
audio-status-short-no-output = { $app } has no output
audio-status-short-dropouts = Dropouts on { $device }
audio-status-short-clipping = { $name } is clipping
audio-status-line-more = { $first } +{ $count }
audio-kind-hdmi = HDMI
audio-kind-virtual = Virtual
audio-mixer-title = Mixer
audio-mixer-intro = Where sound plays, how loud, and which apps are using it.
audio-mixer-service-down = App rules and lowering apps during calls only work while the audio service runs.
audio-mixer-outputs = Outputs
audio-mixer-apps = Apps playing
audio-mixer-inputs = Inputs
audio-mixer-calls-heading = During calls
audio-mixer-no-tuning = No tuning
audio-mixer-tuning-off = { $name } (off)
audio-mixer-used-by = Used by { $apps }
audio-mixer-not-used = No app is recording from it
audio-mixer-no-outputs = No outputs found
audio-mixer-no-inputs = No inputs found
audio-mixer-nothing-playing = Nothing is playing right now.
audio-mixer-follow-default = Follow the default
audio-mixer-default-output = Default ({ $name })
audio-mixer-always-here = Always play { $app } here
audio-mixer-calls-lower = When an app uses the microphone, lower other apps to
audio-status-title = Status
audio-effects-not-in-use = Not in use
audio-devices-details = Profile, codec and ports
audio-devices-sound = Sound
audio-devices-sound-intro = How this output sounds, for every app that plays on it.
audio-devices-tuning = Tuning
audio-devices-compare = Compare
audio-devices-loudness = Loudness
audio-devices-protect = Protect from clipping
audio-devices-tuning-none = None
audio-devices-tuning-edit = Edit…
audio-devices-tuning-new = New equaliser
audio-devices-tuning-new-name = { $device } EQ
audio-devices-compare-off = Off
audio-devices-compare-on = Tuned
audio-devices-bt-title = Best sound or microphone
audio-devices-bt-about = Over Bluetooth, headphones play their best sound only while their microphone is off. The headset profile turns the microphone on, but the sound drops to call quality.
audio-devices-bt-best = Best sound
audio-devices-bt-headset = Headset with microphone
audio-devices-bt-switch = Switch to headset when a call needs the microphone, and back after
audio-status-intro = Anything that needs your attention, and where sound is going right now.
audio-status-worth-a-look = Worth a look
audio-status-nothing = Nothing needs your attention.
audio-status-playing = Playing now
audio-status-facts = Facts
audio-status-service-off = The audio service is off, so rules, effects and saved links aren't kept.
audio-status-rule-missing = { $app } is set to play on { $device }, which isn't connected.
audio-status-stream-missing = { $app } was sent to a device that isn't connected.
audio-status-dropouts =
    { $count ->
        [one] 1 dropout on { $device } in the last 10 minutes.
       *[other] { $count } dropouts on { $device } in the last 10 minutes.
    }
audio-status-raise-buffer = Use { $frames } frames
audio-status-boost = { $name } boosts by up to { $db } dB, so loud parts can clip.
audio-status-lower-preamp = Lower preamp by { $db } dB
audio-status-not-playing-anywhere = Not linked yet
audio-status-fact-dropouts = Dropouts, last 10 minutes
audio-status-dropouts-count = { $count }
audio-status-fact-delay = Delay
audio-status-delay = { $ms } ms ({ $frames } frames at { $rate })
audio-status-fact-service = Audio service
audio-status-service-is-on = Running
audio-status-service-is-off = Off
audio-status-fact-airplay = AirPlay
audio-status-airplay-off = Off
audio-status-airplay-no-module = On, but PipeWire's AirPlay module isn't installed
audio-status-airplay-no-avahi = On, but Avahi isn't running
audio-status-airplay-found =
    { $count ->
        [0] On, looking for speakers
        [one] On, 1 speaker found
       *[other] On, { $count } speakers found
    }
audio-virtual-recording-mix = Recording mix
audio-virtual-recording-mix-add = Mix for Recording
audio-virtual-hears-none = Hears nothing yet. Apps show up here while they play.
audio-engine-low-latency = Low Latency
