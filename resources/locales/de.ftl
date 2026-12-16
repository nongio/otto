# Otto — German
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

common-open = Öffnen
common-save = Speichern
common-cancel = Abbrechen
common-add = Hinzufügen
common-remove = Entfernen
common-quit = Beenden
common-cut = Ausschneiden
common-copy = Kopieren
common-paste = Einfügen
common-rename = Umbenennen
common-delete = Löschen
common-replace = Ersetzen
common-move = Verschieben


## Dock
##
## The dock's context menus. "Dock" is a product noun and stays untranslated.
## A tick prefixes the label when the setting is on; it is part of the string
## so the tick and the text can be reordered together if a language needs it.

dock-auto-hide = Automatisch ausblenden
dock-auto-hide-on = ✓ Automatisch ausblenden
dock-magnification = Vergrößerung
dock-magnification-on = ✓ Vergrößerung
dock-position-bottom = Unten
dock-position-bottom-on = ✓ Unten
dock-position-left = Links
dock-position-left-on = ✓ Links
dock-position-right = Rechts
dock-position-right-on = ✓ Rechts

# Shown on an app's icon when the app is not running.
dock-open = Öffnen
# Pins an application to the dock so it stays after it quits.
dock-keep-in-dock = Im Dock behalten
dock-keep-in-dock-on = ✓ Im Dock behalten
dock-quit = Beenden


## Settings — pane names
##
## The sidebar of the settings application. These are short by necessity: the
## sidebar does not grow to fit them.

settings-pane-general = Allgemein
settings-pane-appearance = Erscheinungsbild
settings-pane-displays = Monitore
settings-pane-dock = Dock
settings-pane-top-bar = Obere Leiste
settings-pane-tiling = Kacheln
settings-pane-keyboard = Tastatur
settings-pane-pointing = Trackpad & Maus
settings-pane-sound = Ton
settings-pane-power = Energie
settings-pane-lock-and-login = Sperren & Anmelden
settings-pane-search = Suche
settings-pane-agents = Agenten
settings-pane-about = Über
settings-sidebar-search = Suchen
settings-sidebar-search-none = Keine Einstellung passt zu „{ $query }“
settings-group-about-machine = Über diesen Computer
settings-about-version-line = Version { $version }
settings-about-computer-name = Computername
settings-about-os = Betriebssystem
settings-about-kernel = Kernel
settings-about-processor = Prozessor
settings-about-memory = Arbeitsspeicher
settings-about-memory-gb = { $size } GB


## Settings — General

settings-group-appearance = Erscheinungsbild
settings-colour-scheme = Farbschema
settings-accent-colour = Akzentfarbe
settings-rounded-corners = Abgerundete Ecken
settings-frosting = Milchglas
settings-frosting-detail = Das durchscheinende, unscharfe Material hinter Dock, Leiste und den Panels des Desktops
settings-window-controls = Fenstersteuerelemente
settings-maximize-button = Maximieren-Knopf
settings-maximize-button-detail = Zeigt den Zoom-Punkt; ein Doppelklick auf die Titelleiste maximiert ohnehin
settings-font = Systemschriftart
settings-gtk-theme = GTK-Thema

settings-group-desktop = Schreibtisch
settings-background-colour = Hintergrundfarbe
settings-background-image = Hintergrundbild
settings-background-image-detail = Über die Dateiauswahl des Desktop-Portals gewählt
settings-background-layout = Anpassung
settings-background-zoom = Zoom
settings-background-position-x = Horizontale Position
settings-background-position-y = Vertikale Position
settings-background-position-detail = Oder auf den Teil des Bildes klicken, der sichtbar bleiben soll
settings-desktop-widget = Hintergrund-Widget
settings-desktop-widget-needs-ewwii = Braucht ewwii, das nicht installiert ist
# { $folder } is a path such as ~/.config/otto/widgets/ewwii.
settings-desktop-widget-detail = Gezeichnet von ewwii. Eigene Widgets in { $folder } ablegen
# Stands in for the wallpaper thumbnail when the file cannot be decoded.
settings-background-image-unavailable = Kann nicht angezeigt werden
settings-show-desk = Dateien auf dem Schreibtisch anzeigen
settings-show-desk-detail = Die Dateien im Ordner „Schreibtisch“, hinter den Fenstern

settings-group-desk = Schreibtisch
settings-group-side-canvas = Seitenleinwand
settings-canvas-show-in-expose = In Exposé zeigen
settings-canvas-show-in-expose-detail = Die Seitenleinwand bleibt am rechten Rand von Exposé. Aus, blendet sie aus, solange Exposé offen ist
settings-desk-folder = Ordner
settings-desk-folder-default = Dein Ordner „Schreibtisch“
settings-desk-choose-folder-title = Ordner für den Schreibtisch auswählen
settings-desk-layout = Größe und Position
settings-desk-layout-edit = Bearbeiten …
settings-desk-layout-reset = Zurücksetzen
settings-desk-layout-fill = Füllt den Bildschirm. „Bearbeiten“ zeigt Griffe auf dem Schreibtisch, um ihn zurechtzuziehen
settings-desk-layout-placed = Von Hand platziert. „Zurücksetzen“ lässt ihn wieder den Bildschirm füllen
settings-desk-icon-size = Symbolgröße
settings-desk-arrange = Anordnung
settings-desk-arrange-grid = Sortiertes Raster
# Icons stay where they are dragged, snapped to the grid.
settings-desk-arrange-free = Frei
settings-desk-arrange-detail = „Sortiertes Raster“ hält die Symbole geordnet. „Frei“ lässt jedes dort, wo du es ablegst, am Raster ausgerichtet
settings-desk-overflow = Wenn Symbole nicht passen
settings-desk-overflow-scroll = Scrollen
settings-desk-overflow-stack = Im Overlay zeigen
settings-desk-overflow-detail = Scrollen verschiebt das Raster. „Im Overlay zeigen“ lässt die übrigen Symbole im letzten Feld und öffnet sie über den Fenstern

settings-group-pointer-and-icons = Zeiger & Symbole
settings-cursor-theme = Zeigerdesign
settings-cursor-size = Zeigergröße
settings-icon-theme = Symboldesign

settings-group-app-menu = Programmmenüs
settings-show-app-menu = Programmmenüs anzeigen
settings-show-app-menu-detail = Neben dem Namen des aktiven Programms. Programme, die geöffnet werden, während dies aus ist, behalten ihr Menü im eigenen Fenster

settings-group-clock = Uhr
settings-show-clock = Datum und Uhrzeit anzeigen
settings-show-clock-detail = Am rechten Ende der oberen Leiste
settings-clock-format = Format
settings-clock-format-detail = Jedes strftime-Format geht auch, als clock_format unter [topbar] in der Konfigurationsdatei
settings-clock-format-automatic = { $preview } (Standard der Sprache)

settings-group-window-switcher = Fensterumschalter
settings-follow-cursor = Auf dem Bildschirm des Zeigers anzeigen

settings-group-language = Sprache
settings-display-language = Anzeigesprache

settings-group-configuration = Konfiguration
settings-configuration-file = Konfigurationsdatei
# Shown in place of the file's path when the compositor does not answer.
settings-configuration-file-unknown = unbekannt – der Compositor antwortet nicht


## Settings — Displays

settings-display-active = Aktiv
settings-display-active-detail = Ein inaktiver Monitor behält seinen Platz in der Anordnung
settings-display-primary = Als primär verwenden
settings-display-primary-detail = Dock und Leiste befinden sich auf dem primären Monitor
settings-display-x-position = X-Position
settings-display-y-position = Y-Position
settings-display-x-position-detail = Obere linke Ecke im Koordinatensystem des Schreibtischs
settings-display-width = Breite
settings-display-width-detail = Pixel. Ein Headless-Ausgang kann beliebig groß sein
settings-display-height = Höhe
settings-display-refresh = Bildwiederholrate
settings-display-refresh-detail = Hertz – wie oft der Stream ein Bild erhält
settings-display-resolution = Auflösung
settings-display-scale = Bildschirmskalierung
settings-display-scale-detail = Gilt ab der nächsten Anmeldung. Der Schreibtisch passt sich nicht sofort an
settings-display-subpixel = Subpixel-Text
settings-display-subpixel-detail = Schärft Text auf LCD-Bildschirmen. Haben Buchstaben farbige Ränder, versuche BGR. Gilt ab der nächsten Anmeldung
settings-display-subpixel-vrgb = RGB vertikal
settings-display-subpixel-vbgr = BGR vertikal
settings-display-subpixel-off = Aus
settings-renderer = Renderer
settings-renderer-detail = Betrifft die Sitzung vom Anmeldebildschirm. Sitzungen im Fenster nutzen immer OpenGL. Gilt ab der nächsten Anmeldung.
settings-renderer-no-vulkan-detail = Vulkan ist hier nicht verfügbar, daher zeichnet Otto mit OpenGL.
settings-renderer-windowed-detail = Sitzungen im Fenster nutzen immer OpenGL. Ändern lässt sich das in einer Sitzung vom Anmeldebildschirm.

# Shown when the compositor reports no outputs at all.
settings-display-none = Keine Monitore
settings-display-none-detail = Der Compositor steuert keine Ausgabe an
# Under the display arrangement canvas, explaining what clicking one does.
settings-arrangement-hint = Klicken Sie auf einen Bildschirm, um seine Einstellungen unten zu ändern

settings-virtual-displays = Virtuelle Monitore
# $count is how many headless outputs exist. These are streamed to other
# machines rather than shown on a panel.
settings-virtual-displays-detail =
    { $count ->
        [one] { $count } Headless-Ausgang, über PipeWire gestreamt. „Entfernen“ nimmt den ausgewählten weg
       *[other] { $count } Headless-Ausgänge, über PipeWire gestreamt. „Entfernen“ nimmt den ausgewählten weg
    }
# Pill on a row whose setting the compositor cannot apply until it restarts.
# Kept short: it is drawn inside a badge beside the row's label.
settings-restart-required = Neustart nötig


## Settings — Dock

settings-dock-size = Größe
settings-dock-position = Position auf dem Bildschirm
settings-dock-autohide = Automatisch ausblenden
settings-dock-magnification = Vergrößerung
settings-group-magnification-and-icons = Vergrößerung & Symbole
settings-dock-magnification-amount = Vergrößerungsgrad
settings-dock-tint-icons = Symbole einfärben
settings-switcher-colorize-icons = Umschalter einfärben
settings-dock-icon-tint = Farbton
settings-dock-icon-tint-strength = Farbtonstärke


## Settings — Tiling

settings-tiling-intro = Ein gekachelter Schreibtisch füllt den Bildschirm mit seinen Fenstern, nebeneinander. Dies sind die Vorgaben; ein Schreibtisch kann seine Abstände überschreiben.
settings-tiling-decoration = Dekoration gekachelter Fenster
settings-group-tiling-gaps = Abstände
settings-tiling-inner-gap = Zwischen den Kacheln
settings-tiling-outer-gap = Um die Kacheln herum
settings-tiling-smart-gaps = Abstände bei einer einzelnen Kachel weglassen
settings-group-tiling-keyboard = Tastatur
settings-tiling-resize-step = Schrittweite
settings-group-tiling-animation = Animation
settings-tiling-layout-duration = Layoutwechsel
settings-tiling-layout-bounce = Layout-Überschwingen
settings-tiling-mode-duration = Wechsel in den Kachelmodus
settings-tiling-mode-bounce = Überschwingen im Kachelmodus


## Settings — Keyboard

settings-key-repeat-delay = Verzögerung bis zur Wiederholung
settings-key-repeat-rate = Wiederholungsrate
settings-press-and-hold-accents = Akzente beim Halten
settings-group-input-source = Eingabequelle
settings-xkb-layout-nth = Layout { $n }
settings-xkb-layout-default = Systemstandard
settings-xkb-layout-remove = Dieses Layout entfernen
settings-xkb-layouts = Layouts
settings-xkb-layouts-detail = Bis zu vier, in Reihenfolge. Die Sitzung beginnt mit dem ersten.
settings-xkb-variant = Variante
settings-xkb-variant-standard = Standard
settings-xkb-switch = Layout wechseln mit
settings-xkb-switch-detail = Die Tasten, die zum nächsten Layout wechseln.
settings-xkb-switch-none = Keine
settings-xkb-show-in-bar = In der Leiste anzeigen
settings-xkb-options = Optionen
settings-group-shortcuts = Tastenkombinationen
# Names of keys in a shortcut, shown after the modifier symbols.
key-name-ctrl = Strg
key-name-alt = Alt
key-name-shift = Umschalt
key-name-super = Super
key-name-return = Eingabe
key-name-tab = Tab
key-name-page-up = Bild auf
key-name-page-down = Bild ab
key-name-backspace = Rücktaste
key-name-delete = Entf
key-name-home = Pos1
key-name-end = Ende
key-name-space = Leertaste
key-name-escape = Esc
key-name-brightness-up = Heller
key-name-brightness-down = Dunkler
key-name-volume-up = Lauter
key-name-volume-down = Leiser
key-name-mute = Stumm
key-name-mic-mute = Mikrofon stumm
key-name-play = Wiedergabe
key-name-pause = Pause
key-name-next-track = Nächster Titel
key-name-previous-track = Vorheriger Titel
key-name-stop = Stopp
# The shortcuts table in the Keyboard pane and its New Shortcut sheet.
settings-shortcuts-title = Tastaturkurzbefehle
settings-shortcuts-done = Fertig
settings-shortcuts-row = Tastaturkurzbefehle
settings-shortcuts-row-detail = Die Tasten, die Apps starten, Fenster bewegen und mehr.
settings-shortcuts-customise = Anpassen …
settings-shortcuts-search = Tastenkombinationen suchen
# Above the shortcuts table: how a shortcut is changed.
# Where a shortcut has no keys. Lower case: it reads as a value.
settings-shortcuts-unset = keine
settings-shortcuts-listening = Tasten drücken …
settings-shortcuts-none = Noch keine Tastenkombinationen
settings-shortcuts-no-match = Keine Treffer für diese Suche
settings-shortcuts-restore = Standard wiederherstellen
# $keys is a combination drawn as symbols, $action the label of the
# shortcut that has it now.
settings-shortcuts-conflict = { $keys } gehört zu „{ $action }“.
settings-shortcuts-replace = Ersetzen
settings-shortcuts-name = Name
settings-shortcuts-kind-run = Befehl ausführen
settings-shortcuts-kind-open = App öffnen
settings-shortcuts-kind-action = Otto-Aktion
settings-shortcuts-command = Befehl
settings-shortcuts-app = App
settings-shortcuts-record = Aufnehmen
settings-shortcuts-add-line = Hinzufügen
settings-shortcuts-edit = Bearbeiten …
settings-shortcuts-choose-action = Aktion wählen …
settings-shortcuts-draft-conflict = { $keys } wird für „{ $action }“ verwendet. Diese Tastenkombination übernimmt sie.
# browser, terminal, files and firefox.desktop are literal values: keep them.
# The groups the shortcuts table lists actions under.
settings-shortcuts-group-launch = Starten
settings-shortcuts-group-windows = Fenster
settings-shortcuts-group-tiling = Kacheln
settings-shortcuts-group-apps = Apps
settings-shortcuts-group-workspaces = Arbeitsbereiche und Exposé
settings-shortcuts-group-capture = Aufnahme und Sprache
settings-shortcuts-group-media = Medien und Helligkeit
settings-shortcuts-group-system = System
settings-shortcuts-group-custom = Eigene
# What each shortcut does, as the shortcuts table lists it.
settings-shortcut-canvas-toggle = Seitenleiste ein- oder ausblenden
settings-shortcut-close-window = Fenster schließen
settings-shortcut-maximize-window = Fenster maximieren
settings-shortcut-tile-left = Fenster links anordnen
settings-shortcut-tile-right = Fenster rechts anordnen
settings-shortcut-tiling-toggle = Kacheln ein- oder ausschalten
settings-shortcut-focus-left = Kachel links fokussieren
settings-shortcut-focus-right = Kachel rechts fokussieren
settings-shortcut-focus-up = Kachel oben fokussieren
settings-shortcut-focus-down = Kachel unten fokussieren
settings-shortcut-move-left = Fenster nach links
settings-shortcut-move-right = Fenster nach rechts
settings-shortcut-move-up = Fenster nach oben
settings-shortcut-move-down = Fenster nach unten
settings-shortcut-split-horizontal = Nächstes Fenster nebeneinander teilen
settings-shortcut-split-vertical = Nächstes Fenster übereinander teilen
settings-shortcut-grow-width = Kachel breiter
settings-shortcut-shrink-width = Kachel schmaler
settings-shortcut-grow-height = Kachel höher
settings-shortcut-shrink-height = Kachel niedriger
settings-shortcut-equalize = Kacheln gleich groß machen
settings-shortcut-floating-toggle = Fenster schweben lassen oder kacheln
settings-shortcut-focus-mode-toggle = Zwischen schwebenden und gekachelten Fenstern wechseln
settings-shortcut-focus-mode-toggle-detail = Bringt die Tastatur zwischen schwebende und gekachelte Fenster
settings-shortcut-next-app = Nächste App
settings-shortcut-previous-app = Vorherige App
settings-shortcut-next-window = Nächstes Fenster dieser App
settings-shortcut-quit-app = App im Umschalter beenden
settings-shortcut-quit-app-detail = Beendet die im App-Umschalter markierte App
settings-shortcut-show-all = Alle Fenster zeigen
settings-shortcut-show-desktop = Schreibtisch zeigen
settings-shortcut-brightness-up = Heller
settings-shortcut-brightness-down = Dunkler
settings-shortcut-volume-up = Lauter
settings-shortcut-volume-down = Leiser
settings-shortcut-mute = Stumm
settings-shortcut-play-pause = Wiedergabe oder Pause
settings-shortcut-next-track = Nächster Titel
settings-shortcut-previous-track = Vorheriger Titel
settings-shortcut-stop = Wiedergabe stoppen
settings-shortcut-quit = Otto beenden
settings-shortcut-lock = Bildschirm sperren
settings-shortcut-scale-up = Alles größer
settings-shortcut-scale-down = Alles kleiner
settings-shortcut-rotate = Bildschirm drehen
settings-shortcut-decorations = Titelleisten umschalten
settings-shortcut-decorations-detail = Schaltet jedes Fenster zwischen eigener Titelleiste und der von Otto um
settings-shortcut-scene-snapshot = Szenen-Schnappschuss speichern
settings-shortcut-skp-snapshot = Render-Schnappschuss speichern
settings-shortcut-launcher = Starter öffnen
settings-shortcut-find-window = Fenster suchen
settings-shortcut-emoji = Emoji-Auswahl
settings-shortcut-stash-add = Auswahl zu Stash hinzufügen
settings-shortcut-stash-region = Bildschirmbereich zu Stash hinzufügen
settings-shortcut-stash-send = Stash an Ask senden
settings-shortcut-stash-cancel = Stash leeren
settings-shortcut-dictate = Diktieren
settings-shortcut-dictate-ask = Per Sprache fragen
settings-shortcut-open-terminal = Terminal öffnen
settings-shortcut-open-browser = Browser öffnen
settings-shortcut-open-files = Dateien öffnen
# A command or app with no label of its own. $command and $app are
# literal, as the config writes them.
settings-shortcut-run = { $command } ausführen
settings-shortcut-open = { $app } öffnen
# $number counts from 1.
settings-shortcut-workspace = Zu Arbeitsbereich { $number }
settings-shortcut-screen = Zeiger auf Bildschirm { $number }


## Settings — Trackpad & Mouse

settings-group-trackpad = Trackpad
settings-tap-to-click = Tippen zum Klicken
settings-tap-and-drag = Tippen und Ziehen
settings-drag-lock = Ziehsperre
settings-click-method = Klickmethode
settings-ignore-while-typing = Beim Tippen ignorieren
settings-natural-scrolling = Natürliches Scrollen
settings-left-handed = Linkshändig
settings-middle-click-emulation = Mittelklick-Emulation
settings-group-pointer = Zeiger
settings-tracking-speed = Verfolgungsgeschwindigkeit
settings-pointer-acceleration = Zeigerbeschleunigung
settings-scrolling-speed = Scrollgeschwindigkeit


## Settings — Sound

settings-interface-sounds = Oberflächenklänge
settings-sound-theme = Klangschema
settings-group-sound-output = Ausgabegeräte
settings-group-sound-input = Eingabegeräte
settings-sound-output-device = Ausgabegerät
settings-sound-input-device = Eingabegerät
settings-sound-volume = Lautstärke
settings-sound-mute = Stummschalten
settings-sound-no-outputs = Keine Ausgabegeräte
settings-sound-no-inputs = Keine Eingabegeräte
settings-sound-unavailable = Kein Soundserver antwortet. Ton benötigt PipeWire mit pipewire-pulse oder PulseAudio sowie pactl.
settings-sound-show = Anzeigen
settings-sound-view-playback = Wiedergabe
settings-sound-view-recording = Aufnahme
settings-sound-view-configuration = Konfiguration
settings-sound-port = Anschluss
settings-sound-unplugged = nicht eingesteckt
settings-sound-default = Als Standard verwenden
settings-sound-profile = Profil
settings-sound-no-playback = Keine App gibt Ton wieder
settings-sound-no-recording = Keine App nimmt Ton auf
settings-sound-no-cards = Keine Soundkarten


## Settings — Power

settings-manage-lid-switch = Deckelschalter verwalten
settings-manage-lid-switch-detail = Otto legt den Computer beim Schließen des Deckels schlafen statt logind
settings-on-lid-close = Beim Schließen des Deckels
settings-on-lid-close-detail = Schläft wie im Schlafmodus eingestellt. Bleibt mit externem Monitor oder Fernzugriff wach
settings-on-power-button = Einschalttaste


## Settings — Lock & Login

settings-group-lock = Sperren
settings-lock-after = Sperren nach
settings-lock-screen = Sperrbildschirm
settings-lock-screen-detail = Gilt ab der nächsten Bildschirmsperre
settings-lock-screen-arguments = Argumente für den Sperrbildschirm
settings-lock-on-suspend = Beim Schlafen sperren
settings-group-login = Anmeldung
settings-greeter = Anmeldebildschirm
settings-greeter-detail = Gilt ab der nächsten Anmeldung
settings-greeter-arguments = Argumente für den Anmeldebildschirm
settings-group-start-at-login = Bei der Anmeldung starten
settings-startup-bar = Obere Leiste
settings-startup-bar-detail = Die Leiste am oberen Bildschirmrand
settings-startup-islands = Dynamic Island
settings-startup-islands-detail = Mitteilungen, Aktivitäten und Systemdialoge
settings-startup-dictate = Diktat
settings-startup-dictate-detail = Sprache zu Text in jedem Textfeld
settings-startup-stash = Sammlung
settings-startup-stash-detail = Die Karte, die Dinge sammelt, nach denen du in „Fragen“ fragen willst
settings-startup-canvas = Agenten-Bereich
settings-startup-canvas-detail = Die Seitenfläche, die ein Wischen vom rechten Rand hereinholt
settings-startup-add = Befehl hinzufügen
settings-startup-add-detail = Befehl eingeben und Eingabetaste drücken. Gilt ab der nächsten Anmeldung
settings-startup-choose-title = App oder Programm wählen
settings-startup-filter-apps = Anwendungen
settings-startup-filter-all = Alle Dateien
settings-startup-xdg-detail = Die Einträge in ~/.config/autostart und /etc/xdg/autostart. Gilt ab der nächsten Anmeldung
settings-startup-apps = Start-Apps
settings-startup-apps-otto = Nur Otto
settings-startup-apps-xdg = Otto + XDG
settings-startup-list = Bei der Anmeldung gestartete Apps
settings-startup-menu-app = App oder Programm …
settings-startup-menu-command = Befehl …
settings-startup-open-config = Konfigurationsdatei öffnen
settings-lock-never = Nie
settings-value-on = An
settings-value-off = Aus
settings-value-empty = Keine
settings-locked-by-admin = Von deinem Administrator festgelegt
settings-saved-for-everyone = Für alle auf diesem Computer gespeichert, nach dem Passwort eines Administrators
settings-overrides-system = Überschreibt die systemweite Einstellung: { $value }
settings-use-system-setting = Zurücksetzen
settings-system-wide-row = Für alle auf diesem Computer
settings-system-wide-detail = Diese Einstellungen als Ausgangspunkt für alle Benutzer festlegen
settings-system-wide-button = Systemweit speichern…
settings-system-wide-title = Einstellungen „{ $pane }“ für alle speichern
settings-system-wide-body = Alle auf diesem Computer starten mit diesen Werten und können sie selbst ändern, außer du sperrst sie.
settings-system-wide-lock = Anderen Benutzern das Ändern nicht erlauben
settings-system-wide-save = Für alle speichern
settings-system-wide-waiting = Warten auf das Passwort eines Administrators…
settings-system-wide-cancelled = Es wurde nichts gespeichert.
settings-login-background-failed = Hintergrund des Anmeldebildschirms konnte nicht geändert werden
settings-login-background-not-image = Kein PNG-, JPEG- oder WebP-Bild
settings-login-background-too-large = Größer als 20 MB
settings-images-filter = Bilder
# The auto-lock interval pop-up.
settings-interval-minutes =
    { $count ->
        [one] { $count } Minute
       *[other] { $count } Minuten
    }
settings-interval-hours =
    { $count ->
        [one] { $count } Stunde
       *[other] { $count } Stunden
    }
settings-interval-seconds =
    { $count ->
        [one] { $count } Sekunde
       *[other] { $count } Sekunden
    }


## Settings — Search
##
## The file index Files searches, which LocalSearch keeps. These rows show
## what it is doing and change what it looks at, through the [search] section
## of Otto's configuration.

settings-search-intro = Dateien durchsucht einen Index deiner Dateien, den LocalSearch im Hintergrund aktuell hält.
# The row showing what the indexer is doing.
settings-search-index = Dateiindex
settings-search-checking = Wird geprüft…
# $files is already written with its digits grouped, such as 48,210.
settings-search-idle = Aktuell · { $files } Dateien
settings-search-idle-uncounted = Aktuell
# $percent is how far through the indexer is, 0 to 99.
settings-search-indexing = Indexiert… { $percent } %
# $minutes is the indexer's own estimate, rounded up.
settings-search-indexing-minutes = Indexiert… { $percent } % · noch etwa { $minutes } Min.
settings-search-indexing-hours = Indexiert… { $percent } % · noch etwa { $hours } Std.
settings-search-paused = Pausiert
settings-search-paused-detail = Der Indexer pausiert bei schwachem Akku, wenig Speicherplatz oder wenn eine App darum bittet. Danach macht er von selbst weiter.
# Under a Start button. A search starts the indexer by itself too.
settings-search-stopped = Läuft nicht. Eine Suche startet ihn, oder du startest ihn jetzt.
settings-search-start = Starten
settings-search-missing = Nicht installiert
# localsearch is the package name; keep it as is.
settings-search-missing-detail = Die Dateisuche braucht das Paket localsearch. Installiere es und öffne diese Seite dann erneut.
# What goes between groups of three digits in a count: 48,210. Written as
# a string so a space survives.
settings-search-digit-separator = { "." }
# The heading over the folders, switches and Re-index.
settings-search-looks-in = Was indexiert wird
settings-search-folders = Ordner
# The home folder, in the list of folders the index looks in.
settings-search-folder-home = Persönlicher Ordner
settings-search-folders-none = Keine
# The row under the folders, whose button opens a folder picker.
settings-search-add-folder = Ordner hinzufügen
settings-search-choose = Auswählen…
settings-search-add-folder-detail = Die Suche schaut in jeden Ordner und alles darin
# $folder is the folder just chosen, named as the list names it.
settings-search-folder-duplicate = { $folder } ist schon in der Liste
# $folder is the folder just chosen; $parent is the listed folder it is in,
# such as Home.
settings-search-folder-covered = { $folder } wird schon durchsucht, als Teil von { $parent }
# Under Folders when the list is empty.
settings-search-folders-empty = Nichts wird indexiert, also findet die Suche keine Dateien
# The title of the folder picker.
settings-search-choose-folder-title = Ordner für die Suche auswählen
settings-search-picker-failed = Die Ordnerauswahl ließ sich nicht öffnen
# Leaves out folders that hold a .git folder, which is to say code.
settings-search-skip-repos = Code-Repositorys überspringen
settings-search-skip-repos-detail = Lässt jeden Ordner aus, der einen .git-Ordner enthält
settings-search-removable = Wechseldatenträger durchsuchen
settings-search-removable-detail = Indexiert USB-Sticks und andere Laufwerke, solange sie angeschlossen sind
settings-search-reindex = Persönlichen Ordner neu indexieren
# The button on the Re-index Home row.
settings-search-reindex-button = Neu indexieren
settings-search-reindex-detail = Wenn Ergebnisse veraltet wirken. Alles in deinem persönlichen Ordner wird erneut geprüft.
settings-search-reindex-asked = Der Indexer prüft deinen persönlichen Ordner erneut. Das kann eine Weile dauern.
settings-search-reindex-failed = Der Indexer ist nicht erreichbar. Läuft er?


## Settings — Agents
##
## The agents Ask sends requests to, read from agents.toml. Changes wait for
## Apply, which saves the file and restarts the agent service.

settings-agents-intro = Die Agenten, an die Ask eine Anfrage weitergeben kann. Die Berechtigungen legen fest, was passiert, wenn einer etwas tun will, und sein Ordner ist alles, was er lesen kann.
settings-agents-default = Standardagent
settings-agents-default-detail = Wer eine Anfrage bekommt, wenn du keinen wählst
settings-agents-backend = Sitzungen laufen in
settings-agents-backend-auto-herdr = In herdr, da es installiert ist
settings-agents-backend-auto-acp = In Otto, da herdr nicht installiert ist
settings-agents-backend-herdr-detail = Jeder Agent in seinem eigenen Terminal. Nur Claude Code, pi und opencode
settings-agents-backend-acp-detail = Otto führt jeden Agenten selbst aus
settings-agents-backend-auto = Automatisch
settings-agents-backend-herdr = herdr
settings-agents-backend-acp = Otto
# The row holding the Revert and Apply buttons.
settings-agents-changes = Änderungen
settings-agents-revert = Zurücksetzen
settings-agents-apply = Anwenden
settings-agents-saved = Alles ist gespeichert
settings-agents-unsaved = Noch nicht gespeichert. „Anwenden“ schreibt agents.toml und startet den Agentendienst neu.
# $error is the reason, as the system gives it.
settings-agents-failed = Speichern nicht möglich: { $error }
# The otto-agents service, which runs the agents; the row shows whether it is
# up, with Start or Restart.
settings-agents-service = Agentendienst
settings-agents-service-checking = Wird geprüft…
settings-agents-service-running = Läuft
settings-agents-service-stopped = Gestoppt. Ask erreicht keinen Agenten, bis er startet.
settings-agents-service-failed = Nach einem Fehler gestoppt. journalctl --user -u otto-agents nennt den Grund.
settings-agents-service-missing = Nicht installiert
# The system has no systemctl, so the app can't tell whether the service runs.
settings-agents-service-unmanaged = Unbekannt: Dieses System hat kein systemctl
settings-agents-start = Starten
settings-agents-restart = Neu starten
# The row that opens agents.toml. Its path is shown under it.
settings-agents-file = Konfigurationsdatei
settings-agents-none = Keine Agenten eingerichtet
settings-agents-none-detail = Füge sie in { $path } hinzu. Die Anleitung zu Ask und Agenten zeigt, wie.
# Titles an agent's section. $id is how agents.toml and the agent's sessions
# know it, such as claude.
settings-agent-id = id: { $id }
# The field that replaces that row while the agent is being renamed.
settings-agent-name = Name
settings-agents-rename = Umbenennen
# The row under the list of agents, holding its Add button.
settings-agents-add = Neuer Agent
# What an agent is called until it is renamed.
settings-agents-new-name = Neuer Agent
# The program an agent runs on: Claude Code, Codex, OpenCode and so on.
settings-agent-harness = Programm
# A harness Settings doesn't recognise, set up by its command alone.
settings-agent-harness-custom = Eigenes
settings-agent-command = Befehl
# Which agent file the agent runs as: who it is and how it answers.
settings-agent-instructions = Anweisungen
# No instructions from Otto: the harness runs as itself, Claude Code as
# Claude Code and so on.
settings-agent-instructions-default = Standard
settings-agent-instructions-detail = Agentendateien liegen in ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file the agent names, which wasn't found.
settings-agent-instructions-missing = Keine Agentendatei namens { $name }. Leg sie in ~/.local/share/otto/plugins/<plugin>/agents/ ab
# $name is the agent file; Hermes runs it in a profile of that name, which
# Hermes has to make.
settings-agent-instructions-hermes = Hermes braucht dafür ein Profil: Führe hermes profile create { $name } aus
# The row that opens the agent file. Its path is shown under it.
settings-agent-instructions-file = Anweisungsdatei
settings-agent-permissions = Berechtigungen
settings-agent-permissions-deny = Immer ablehnen
settings-agent-permissions-ask = Nachfragen
settings-agent-permissions-allow = Immer erlauben
settings-agent-model = Modell
settings-agent-folder = Ordner
# Under an agent's Folder when none is set. $path is Ask's scratch folder,
# such as ~/.local/state/otto/ask.
settings-agent-folder-unset = Nicht festgelegt: Sitzungen starten in { $path }, einem temporären Ordner
settings-agent-folder-detail = Der Agent kann alles darin lesen
# The tint of an agent's cards in Ask. None keeps the plain material.
settings-agent-colour = Farbe
settings-agent-colour-none = Keine
settings-agent-colour-red = Rot
settings-agent-colour-orange = Orange
settings-agent-colour-amber = Bernstein
settings-agent-colour-yellow = Gelb
settings-agent-colour-lime = Limette
settings-agent-colour-green = Grün
settings-agent-colour-teal = Blaugrün
settings-agent-colour-cyan = Cyan
settings-agent-colour-blue = Blau
settings-agent-colour-indigo = Indigo
settings-agent-colour-violet = Violett
settings-agent-colour-magenta = Magenta


## Settings — choices
##
## The options inside pop-up menus. Each belongs to the setting named in its
## key, so the same English word may need different translations in different
## languages depending on what it modifies.

settings-choice-light = Hell
settings-choice-dark = Dunkel
settings-choice-controls-left = Links
settings-choice-controls-right = Rechts
settings-choice-position-bottom = Unten
settings-choice-position-left = Links
settings-choice-position-right = Rechts
settings-choice-clickfinger = Mit Fingern klicken
settings-choice-buttonareas = In Ecken klicken
settings-choice-accel-flat = Konstante Geschwindigkeit
settings-choice-accel-adaptive = Geschwindigkeit folgt der Bewegung
settings-choice-lid-auto = Schlafen
settings-choice-lid-disable-internal = Weiterlaufen
settings-choice-power-ignore = Nichts tun
settings-choice-power-lock = Bildschirm sperren
settings-choice-power-suspend = Schlafen
settings-choice-power-shutdown = Herunterfahren
settings-choice-widget-none = Keins
settings-choice-widget-calendar = Kalender
# The next two name pages whose text is in English, so they stay as written.
settings-choice-widget-cross-pad = Cross pad
settings-choice-widget-grid-pad = Grid pad
# How a background image fills the screen.
settings-choice-background-fill = Bildschirm füllen
settings-choice-background-fit = An Bildschirm anpassen
settings-choice-background-stretch = Strecken
settings-choice-background-center = Zentriert
settings-choice-background-tile = Nebeneinander
settings-choice-background-span = Über alle Monitore
# The automatic option for a theme that follows the system.
settings-choice-auto = Auto


## Settings — readouts
##
## Units shown beside a slider. $value is already formatted as a number.

settings-readout-percent = { $value } %
settings-readout-pixels = { $value } px
settings-readout-milliseconds = { $value } ms
settings-readout-seconds = { $value } s
# Key repeats per second.
settings-readout-per-second = { $value } / s


## Files — windows

files-window-title = Dateien
# The Get Info panel's own window.
files-info-window-title = Informationen


## Files — commands

files-get-info = Informationen
files-open-with = Öffnen mit…
files-open-with-window-title = Öffnen mit
files-open-with-count =
    { $count ->
        [one] { $count } Datei
       *[other] { $count } Dateien
    }
files-open-with-mixed = Verschiedene Dateitypen
files-open-with-search = Apps durchsuchen
files-open-with-default = Standard
files-open-with-other-apps = Andere Apps
files-open-with-no-match = Keine passenden Apps
files-open-with-always = Diese App immer für „{ $kind }“ verwenden
files-open-with-not-remembered = Geöffnet, aber die Auswahl wurde nicht gespeichert: { $error }
files-new-folder = Neuer Ordner
files-desk-open-in-files = In Dateien öffnen
# The desk's background menu: how the icons are laid out. Grid keeps them
# sorted; Free leaves each where it was dropped.
files-desk-arrange = Anordnen
files-desk-arrange-grid = Sortiertes Raster
files-desk-arrange-free = Frei
# Puts every icon on the desk back in sorted order.
files-desk-clean-up = Aufräumen
files-desk-edit-done = Fertig
# The desk's overflow tile: the caption under it, and what a screen reader
# says for it. $count is how many items it holds.
files-desk-overflow-caption = Weitere
files-desk-overflow =
    { $count ->
        [one] 1 weiteres Objekt
       *[other] { $count } weitere Objekte
    }
files-move-to-trash = In den Papierkorb legen
# $count is always two or more; the single-item case uses files-move-to-trash.
files-move-count-to-trash =
    { $count ->
        [one] { $count } Objekt in den Papierkorb legen
       *[other] { $count } Objekte in den Papierkorb legen
    }
files-put-back = Zurücklegen
files-empty-trash = Papierkorb leeren
files-delete-immediately = Sofort löschen
# $count ist immer zwei oder mehr; für ein einzelnes Objekt gilt files-delete-immediately.
files-delete-count-immediately =
    { $count ->
        [one] { $count } Objekt sofort löschen
       *[other] { $count } Objekte sofort löschen
    }


## Files — sidebar and columns

files-places = Orte
files-recent = Zuletzt benutzt
files-home = Persönlicher Ordner
files-desktop = Schreibtisch
files-documents = Dokumente
files-downloads = Downloads
files-music = Musik
files-pictures = Bilder
files-videos = Videos
files-trash = Papierkorb

# Die Tagesüberschriften der Liste „Zuletzt benutzt“, über den jeweils darin
# gesicherten Dateien.
files-recent-today = Heute
files-recent-yesterday = Gestern
files-recent-this-week = Früher diese Woche
files-recent-this-month = Früher diesen Monat
files-recent-earlier = Früher
# Wird gezeigt, wenn ein Befehl, der einen Ordner braucht — umbenennen, öffnen,
# in den Papierkorb legen, Vorschau —, auf eine Liste angewendet wird, hinter
# der keiner steht: „Zuletzt benutzt“ oder Suchergebnisse.
files-synthetic-no-action = Hinter dieser Liste steht kein Ordner.
files-recent-grid-only = „Zuletzt benutzt“ wird als Raster gezeigt.
files-recent-not-a-folder = „Zuletzt benutzt“ ist eine Liste, kein Ordner.
files-recent-no-location = „Zuletzt benutzt“ hat keinen Ort, der geöffnet werden kann.

# Die Filterleiste zwischen Titelleiste und Liste und was sie meldet.
files-search-placeholder = „{ $folder }“ filtern
files-search-scope-folder = Dieser Ordner
files-search-scope-everywhere = Überall
files-search-found =
    { $count ->
        [one] { $count } Ergebnis
       *[other] { $count } Ergebnisse
    }
files-search-none = Nichts gefunden
files-search-no-columns = Für Ergebnisse gibt es keine Spalten.
# Wird anstelle der Ergebniszahl gezeigt, wenn die Dateiindizierung des Systems
# nicht läuft. Suche und „Zuletzt benutzt“ gehen beide durch sie hindurch, also
# kann ohne sie keine von beiden antworten — und eine leere Liste läse sich als
# „Datei nicht vorhanden“ statt als „es konnte niemand nachsehen“.
files-search-unavailable = Dateiindizierung ist aus
files-search-indexing = Indizierung läuft noch ({ $percent } %), Ergebnisse sind evtl. unvollständig
files-search-indexing-paused = Indizierung ist pausiert, Ergebnisse sind evtl. unvollständig

files-preview-dimensions = { $width } × { $height }
files-preview-animation = { $width } × { $height } · { $duration }

files-column-name = Name
files-column-size = Größe
files-column-kind = Art
files-column-date-modified = Änderungsdatum
# Die Überschrift der Spalte „Art“ im Papierkorb-Fenster, wo wichtiger ist,
# woher eine Datei kam, als um welche Art von Datei es sich handelt.
files-column-original-location = Ursprünglicher Ort


## Files — kinds
##
## The Kind column. These name what a file is, as a user would say it.

files-kind-folder = Ordner
attachments-screen-region = Bildschirmbereich
files-add-to-stash = Zur Sammlung hinzufügen
files-add-to-sidebar = Zur Seitenleiste hinzufügen
files-remove-from-sidebar = Aus der Seitenleiste entfernen
files-sidebar-show = „{ $place }“ einblenden
files-sidebar-save-failed = Die Seitenleiste konnte nicht aktualisiert werden: { $error }
files-kind-image = Bild
files-kind-movie = Film
files-kind-audio = Audio
files-kind-text = Text
files-kind-document = Dokument
files-kind-archive = Archiv
files-kind-application = Programm


## Files — status
##
## The line under the listing. It reports what just happened; it never
## apologises and never blames.

files-loading = Wird geladen…
files-empty = Leer
# The idle line: what the folder holds.
files-status-no-items = Keine Objekte
files-status-items =
    { $count ->
        [one] { $count } Objekt
       *[other] { $count } Objekte
    }
# $items is an already-formatted count from files-status-items.
files-status-items-hidden = { $items }, { $hidden } ausgeblendet
files-status-selected = { $count } von { $total } ausgewählt
files-status-opening-preview = Vorschau wird geöffnet…
files-task-copying = { $done } von { $total } werden kopiert
files-task-moving = { $done } von { $total } werden verschoben
# The status bar's fuller line: $name is the file being handled right now.
files-task-progress = { $name } — { $done } von { $total }
files-task-already-running = Eine Aktion nach der anderen — diese läuft noch
files-nothing-to-undo = Nichts rückgängig zu machen
# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undid = { $label } rückgängig gemacht
files-undo-move = Verschieben
files-undo-copy = Kopieren
files-undo-link = Verknüpfung erstellen
files-undo-delete = Löschen
files-undo-rename = Umbenennen
files-undo-rotate = Drehen
files-undo-flip = Spiegeln
files-turn-failed = „{ $name }“ konnte nicht gedreht werden: { $error }
# $name is a file or folder name, already wrapped in quotation marks.
files-renamed-to = In „{ $name }“ umbenannt
files-new-folder-created = Neuer Ordner „{ $name }“
files-gone = „{ $name }“ ist nicht mehr vorhanden
files-no-such-folder = „{ $path }“ gibt es nicht
files-rename-failed = Umbenennen nicht möglich: { $error }
files-new-folder-failed = Ordner konnte nicht erstellt werden: { $error }
files-open-failed = Datei konnte nicht geöffnet werden: { $error }
files-open-app-broken = der Startbefehl der App ist fehlerhaft
files-open-no-app = keine installierte App öffnet diese Art von Datei
files-new-window-failed = Neues Fenster konnte nicht geöffnet werden: { $error }
files-settings-open-failed = Einstellungen konnten nicht geöffnet werden: { $error }


## Files — the listing

files-folder-empty = Dieser Ordner ist leer.
files-trash-empty = Der Papierkorb ist leer.
# Eine Datei im Papierkorb zu öffnen würde eine Anwendung auf etwas starten,
# das weggeworfen wurde; angeboten wird stattdessen, sie zurückzulegen.
files-trash-cant-open = Objekte im Papierkorb können nicht geöffnet werden. Erst zurücklegen.
files-trash-cant-rename = Objekte im Papierkorb können nicht umbenannt werden.
files-folder-denied = Keine Berechtigung, den Inhalt dieses Ordners anzuzeigen.
files-folder-gone = Dieser Ordner existiert nicht mehr.
files-folder-open-failed = Dieser Ordner konnte nicht geöffnet werden: { $error }


## Files — Get Info
##
## The panel behind Get Info. The left column is a set of field names; keep
## them short, they share a narrow column with the values beside them.

files-info-where = Ort
files-info-kind = Art
files-info-text = Text
files-info-text-reading = Wird gelesen…
files-info-text-words =
    { $count ->
        [one] { $count } Wort
       *[other] { $count } Wörter
    }
files-info-text-none = Kein Text
files-info-text-unread = Noch nicht gelesen
files-info-modified = Geändert
files-info-created = Erstellt
files-info-accessed = Zuletzt geöffnet
files-info-owner = Eigentümer
files-info-links-to = Verweist auf
files-info-permissions = Zugriffsrechte
# Column headers over the permission checkboxes — narrower still.
files-perm-read = Lesen
files-perm-write = Schreiben
files-perm-exec = Ausführen
# Row labels: who each set of permissions applies to.
files-perm-owner = Eigentümer
files-perm-group = Gruppe
files-perm-everyone = Alle

## Files — the file picker
##
## Shown to other applications through the desktop portal, so these are the
## first Otto strings many users see.

files-picker-open = Öffnen
files-picker-save-as = Sichern unter
files-picker-save-files = Dateien sichern
files-picker-all-files = Alle Dateien
# The label beside the name field, so it carries its colon.
files-picker-save-as-field = Sichern unter:

# Why the Save button is refusing. Each states the situation, not the mistake.
files-save-enter-a-name = Namen eingeben
files-save-name-has-slash = Ein Name darf kein „/“ enthalten
files-save-name-reserved = Dieser Name ist reserviert
files-save-nowhere = Kein Speicherort
files-save-permission-denied = Keine Berechtigung, hier zu sichern

# Confirming an overwrite. $name is a file name, already in quotation marks;
# $count is always two or more.
files-replace-one = „{ $name }“ existiert bereits. Ersetzen?
files-replace-one-detail = Beim Ersetzen wird der aktuelle Inhalt überschrieben.
files-replace-many = { $count } dieser Dateien existieren bereits. Ersetzen?
files-replace-many-detail = Beim Ersetzen werden die aktuellen Inhalte überschrieben.
files-delete-forever-one = „{ $name }“ endgültig löschen?
files-delete-forever-many = { $count } Objekte endgültig löschen?
files-delete-forever-detail = Das lässt sich nicht rückgängig machen.
files-empty-trash-confirm = Papierkorb leeren?
files-empty-trash-detail =
    { $count ->
        [one] { $count } Objekt wird endgültig gelöscht. Das lässt sich nicht rückgängig machen.
       *[other] { $count } Objekte werden endgültig gelöscht. Das lässt sich nicht rückgängig machen.
    }


## Files — sizes
##
## Byte units. Otto counts in powers of 1000, so these are the SI units — KB,
## not KiB. Most languages keep the symbols as they are; translate only the
## spelled-out "bytes".

size-bytes =
    { $count ->
        [one] { $count } Byte
       *[other] { $count } Bytes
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

files-date-modified = { $day }. { $month } { $year } um { $time }

files-month-jan = Jan.
files-month-feb = Feb.
files-month-mar = Mär.
files-month-apr = Apr.
files-month-may = Mai
files-month-jun = Jun.
files-month-jul = Jul.
files-month-aug = Aug.
files-month-sep = Sep.
files-month-oct = Okt.
files-month-nov = Nov.
files-month-dec = Dez.


## Files — commands

files-new-folder-with-selection = Neuer Ordner mit Auswahl
# $count is always two or more; the single-item case uses
# files-new-folder-with-selection.
files-new-folder-with-count =
    { $count ->
        [one] Neuer Ordner mit { $count } Objekt
       *[other] Neuer Ordner mit { $count } Objekten
    }


## Files — command palette

# The panel opened with Ctrl+P: type a few letters of a command's name to run it.
files-palette-placeholder = Befehl ausführen
files-palette-no-matches = Kein Befehl passt
files-palette-menu-item = Befehlspalette …
# $count is how many commands the palette is offering; announced when it opens.
files-palette-opened =
    { $count ->
        [one] Befehlspalette, { $count } Befehl
       *[other] Befehlspalette, { $count } Befehle
    }

files-command-group-go = Gehe zu
files-command-group-file = Ablage
files-command-group-edit = Bearbeiten
files-command-group-view = Darstellung

files-command-back = Zurück
files-command-forward = Vorwärts
files-command-up = Nach oben
files-command-go-to-path = Gehe zu Pfad
files-command-go-to-place = Gehe zu Ort
files-command-undo = Rückgängig
files-command-select-all = Alles auswählen
files-command-select-matching = Passende auswählen
files-command-move-to = In Ordner verschieben
files-command-change-view = Darstellung ändern
files-command-sort-by = Sortieren nach
files-command-show-hidden = Versteckte Dateien einblenden
files-command-hide-hidden = Versteckte Dateien ausblenden
files-command-quick-look = Übersicht
files-command-search = Suchen
files-command-recognise-text = Texterkennung ausführen
files-recognise-no-pictures = Hier gibt es keinen Text zu lesen

# The non-editable prefix the palette's field wears while an argument is being
# typed. A colon and a space are added after it.
files-command-go-to-path-prompt = Gehe zu Pfad
files-command-go-to-place-prompt = Gehe zu Ort
files-command-rename-prompt = Umbenennen in
files-command-new-folder-prompt = Neuer Ordner namens
files-command-change-view-prompt = Darstellung
files-command-sort-by-prompt = Sortieren nach
files-command-search-prompt = Suchen nach
files-command-select-matching-prompt = Passende auswählen
files-command-move-to-prompt = Verschieben nach
files-command-rename-many-prompt = Umbenennen in

# The one-word name of what a command is asking for, shown dimmed after its
# title in the list.
files-command-arg-path = Pfad
files-command-arg-place = Ort
files-command-arg-name = Name
files-command-arg-view = Darstellung
files-command-arg-sort = Kriterium
files-command-arg-query = Text
files-command-arg-pattern = Muster

files-view-list = Liste
files-view-grid = Raster
files-view-columns = Spalten
# Refused when a name could not belong to a file — empty, or with a slash in it.
files-name-invalid = So kann eine Datei nicht heißen
files-no-pattern = Ein Muster eingeben, etwa *.png
files-nothing-matches = Nichts passt zu „{ $pattern }“

# Renaming a selection from one pattern — see `rename.rs` for the pattern.
files-rename-many = { $count } Objekte umbenennen
# The dry run's summary line under the palette's rows.
files-rename-preview = Benennt { $count } von { $total } um
files-rename-preview-unchanged = Nichts würde sich ändern
files-rename-conflicts = { $count ->
    [one] Ein Name ist bereits vergeben
   *[other] { $count } Namen sind bereits vergeben
}
files-rename-invalid = { $count ->
    [one] Ein Name wäre leer
   *[other] { $count } Namen wären leer
}
files-renamed-count = { $count } Objekte umbenannt

# Scripts in ~/.config/otto/files-scripts/; see components/otto-files/src/scripts.rs.
files-script-running = { $title } wird ausgeführt…
files-script-failed-quietly = Das Skript ist ohne Begründung fehlgeschlagen
files-script-timed-out = Das Skript hat zu lange gebraucht
files-nothing-selected = Nichts ist ausgewählt
files-cant-move-into-itself = Ein Ordner kann nicht in sich selbst verschoben werden
# $count is how many entries a pattern selected.
files-selected-count =
    { $count ->
        [one] { $count } Objekt ausgewählt
       *[other] { $count } Objekte ausgewählt
    }
files-name-taken = „{ $name }“ ist dort bereits vorhanden


## Files — status

files-undo-new-folder-with-selection = Neuer Ordner mit Auswahl


## Bar
##
## The menu bar across the top of the screen.

# The clock's format, as chrono specifiers — NOT prose. Rewrite it to the
# locale's own convention: 24-hour here, 12-hour with %p for en-US, and the
# day before the month everywhere except en-US. Do not add or remove %S:
# whether seconds show is a user setting, and it changes how often the bar
# redraws.
bar-clock-format = %A, %-d. %B  %H:%M

## Top bar — battery

bar-battery-percent = Akku { $percent } %
bar-battery-remaining = Akku { $percent } % — noch { $time }
bar-battery-charging-time = Akku { $percent } % — voll in { $time }
bar-battery-full = Akku { $percent } % — vollständig geladen
bar-battery-charging = Akku { $percent } % — wird geladen
bar-battery-plugged = Akku { $percent } % — angeschlossen, wird nicht geladen
bar-cpu-frequency = CPU { $avg } GHz im Mittel, { $max } GHz Spitze
bar-cpu-governor = Governor: { $governor }
bar-power-saver = Energiesparen
bar-power-balanced = Ausgeglichen
bar-power-performance = Leistung
bar-power-settings = Energieeinstellungen…
bar-keyboard-settings = Tastatureinstellungen…
bar-notifications-do-not-disturb = Nicht stören
bar-notifications-settings = Mitteilungseinstellungen …
bar-notifications-label = Mitteilungen
bar-notifications-label-dnd = Mitteilungen, Nicht stören an
bar-keyboard-layout-label = Tastaturlayout: { $layout }
bar-otto-menu = Otto
bar-otto-update-available = Neue Version verfügbar…
bar-otto-about = Über Otto
bar-otto-settings = Einstellungen…
bar-otto-lock = Bildschirm sperren
bar-otto-lock-shortcut = Strg+Alt+Esc
bar-otto-log-out = Abmelden
# The menu under the focused application's name in the top bar.
bar-app-minimize = Minimieren
bar-app-quit = { $app } beenden
bar-logout-title = Jetzt abmelden?
bar-logout-body = Deine Apps werden zuerst gebeten, sich zu schließen, damit Ungespeichertes noch gesichert werden kann.


## Menus
##
## Parts of the menus every app shares.

# Beside a slider in a menu, such as a volume. $percent is a whole number,
# 0 to 100.
menu-slider-percent = { $percent } %


## Settings — widgets
##
## The controls themselves, rather than the settings they edit.

# Shown in a text field that has no value yet.
settings-not-set = Nicht festgelegt
# The button that opens the file picker, and the field beside it before a file
# has been chosen.
settings-choose = Wählen…
settings-no-file-chosen = Keine Datei gewählt
settings-choose-background-image = Hintergrundbild wählen

# The settings window's title bar. $pane is the selected pane's name.
settings-window-title = Otto-Einstellungen — { $pane }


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
schema-screen-scale-label = Bildschirmskalierung
schema-screen-scale-description = Globaler Skalierungsfaktor für den Schreibtisch.
schema-theme-scheme-label = Farbschema
schema-theme-scheme-description = Helles oder dunkles Farbschema.
schema-accent-color-label = Akzentfarbe
schema-accent-color-description = Ein Palettenname, der dem hellen und dunklen Farbschema folgt, oder eine Farbe als #RRGGBB.
schema-rounded-corners-label = Abgerundete Ecken
schema-rounded-corners-description = Dock, obere Leiste, Fensterdekorationen und die Panels des Desktops.
schema-frosting-label = Milchglas
schema-frosting-description = Das durchscheinende, unscharfe Material hinter Dock, oberer Leiste, Launcher und den Panels des Desktops.
schema-window-controls-side-label = Fenstersteuerelemente
schema-window-controls-side-description = An welchem Ende der Titelleiste die Knöpfe zum Schließen, Minimieren und Zoomen sitzen.
schema-show-maximize-button-label = Maximieren-Knopf
schema-show-maximize-button-description = Zeigt das Zoom-Steuerelement in der Titelleiste eines Fensters. Standardmäßig aus: Ein Doppelklick auf die Titelleiste maximiert das Fenster ohnehin.
schema-font-family-label = Oberflächenschrift
schema-font-family-description = Schriftfamilie für Ottos eigene Oberfläche.
schema-desk-enabled-label = Dateien auf dem Schreibtisch anzeigen
schema-desk-enabled-description = Die Dateien im Ordner „Schreibtisch“, hinter den Fenstern.
schema-canvas-width-label = Breite der Seitenleinwand
schema-canvas-width-description = Breite der Seitenleinwand in logischen Punkten. Alles darin wird in dieser Breite gezeichnet.
schema-canvas-show-in-expose-label = Seitenleinwand in Exposé zeigen
schema-canvas-show-in-expose-description = Die Seitenleinwand am rechten Rand von Exposé zeigen. Aus, blendet sie aus, solange Exposé offen ist.
schema-desktop-widget-label = Hintergrund-Widget
schema-desktop-widget-description = Eine bildschirmfüllende Seite über dem Hintergrundbild, hinter den Fenstern. Braucht ewwii.
schema-topbar-show-clock-label = Datum und Uhrzeit anzeigen
schema-topbar-show-clock-description = Die Uhr am rechten Ende der oberen Leiste.
schema-topbar-clock-format-label = Uhrformat
schema-topbar-clock-format-description = Wie die obere Leiste Datum und Uhrzeit schreibt, als strftime-Format. Leer folgt der Sprache.
schema-topbar-show-app-menu-label = Programmmenüs anzeigen
schema-topbar-show-app-menu-description = Die Menüs des aktiven Programms neben seinem Namen in der oberen Leiste.
schema-background-color-label = Hintergrundfarbe
schema-background-color-description = Hintergrundfarbe des Schreibtischs, als Hex-Zeichenfolge: der Verlauf ohne Bild und was um ein angepasstes oder zentriertes Bild herum zu sehen ist.
schema-background-image-label = Hintergrundbild
schema-background-image-description = Pfad zum Hintergrundbild des Schreibtischs. Leer für keins.
schema-background-mode-label = Hintergrundanpassung
schema-background-mode-description = Wie das Hintergrundbild den Bildschirm füllt.
schema-background-position-x-label = Horizontale Hintergrundposition
schema-background-position-x-description = Welcher Teil eines beschnittenen Hintergrundbilds zu sehen ist und wo ein kleineres sitzt, von 0 (links) bis 1 (rechts).
schema-background-position-y-label = Vertikale Hintergrundposition
schema-background-position-y-description = Welcher Teil eines beschnittenen Hintergrundbilds zu sehen ist und wo ein kleineres sitzt, von 0 (oben) bis 1 (unten).
schema-background-zoom-label = Hintergrundzoom
schema-background-zoom-description = Vergrößerung eines füllenden oder monitorübergreifenden Hintergrundbilds, ab 1 (deckt den Bildschirm gerade ab).
schema-cursor-theme-label = Zeigerdesign
schema-cursor-theme-description = Name des XCursor-Designs.
schema-cursor-size-label = Zeigergröße
schema-cursor-size-description = Zeigergröße in logischen Pixeln.
schema-icon-theme-label = Symboldesign
schema-icon-theme-description = Name des Symboldesigns. Leer erkennt automatisch.
schema-gtk-theme-label = GTK-Thema
schema-gtk-theme-description = GTK-Themenname, der an Clients weitergegeben wird. Leer erkennt automatisch.
schema-locales-label = Gebietsschemas
schema-locales-description = Bevorzugte Gebietsschemas, in Reihenfolge der Präferenz.

# --- tiling ---
schema-tiling-decoration-label = Dekoration gekachelter Fenster
schema-tiling-decoration-description = Wie viel Dekoration ein Fenster behält, während es gekachelt ist: eine Leiste in Höhe einer Textzeile mit Titel und Schließen-Knopf oder gar keine Leiste, wobei die aktive Kachel durch eine haarfeine Linie markiert wird.
schema-tiling-inner-gap-label = Abstand zwischen den Kacheln
schema-tiling-inner-gap-description = Logische Pixel zwischen zwei benachbarten Kacheln.
schema-tiling-outer-gap-label = Abstand um die Kacheln
schema-tiling-outer-gap-description = Logische Pixel zwischen den Kacheln und dem Bildschirmrand.
schema-tiling-smart-gaps-label = Abstände bei einer einzelnen Kachel weglassen
schema-tiling-smart-gaps-description = Ein Schreibtisch mit einer einzigen Kachel lässt gar keine Abstände, damit ein einzelnes Fenster nicht ohne Grund eingerückt wirkt.
schema-tiling-resize-step-label = Schrittweite
schema-tiling-resize-step-description = Um wie viel sich ein Container pro Tastaturschritt ändert, als Anteil seiner Breite oder Höhe.
schema-tiling-layout-duration-label = Layout-Animation
schema-tiling-layout-duration-description = Sekunden, die ein Layoutwechsel dauert: ein Fenster kommt zum Baum hinzu oder verlässt ihn, ein Verschieben, ein Tausch, ein Ausgleichen. Null schaltet sofort um.
schema-tiling-layout-bounce-label = Layout-Überschwingen
schema-tiling-layout-bounce-description = Wie weit ein Layoutwechsel überschwingt, bevor er sich beruhigt. Null schwingt gar nicht über.
schema-tiling-mode-duration-label = Animation des Kachelmodus
schema-tiling-mode-duration-description = Sekunden, die der Schreibtisch zum Umordnen braucht, wenn das Kacheln ein- oder ausgeschaltet wird und jedes Fenster an seinen Platz fliegt. Null schaltet sofort um.
schema-tiling-mode-bounce-label = Überschwingen im Kachelmodus
schema-tiling-mode-bounce-description = Wie weit dieses Umordnen überschwingt, bevor es sich beruhigt.

# --- dock ---
schema-dock-size-label = Größe
schema-dock-size-description = Größenfaktor des Docks.
schema-dock-position-label = Position auf dem Bildschirm
schema-dock-position-description = Bildschirmkante, an der sich das Dock befindet.
schema-dock-autohide-label = Automatisch ausblenden
schema-dock-autohide-description = Dock ausblenden, bis der Zeiger seine Bildschirmkante erreicht.
schema-dock-magnification-label = Vergrößerung
schema-dock-magnification-description = Symbole unter dem Zeiger vergrößern.
schema-dock-genie-scale-label = Vergrößerungsgrad
schema-dock-genie-scale-description = Wie stark die Symbole unter dem Zeiger wachsen.
schema-dock-genie-span-label = Vergrößerungsreichweite
schema-dock-genie-span-description = Wie viele benachbarte Symbole die Vergrößerung erreicht.
schema-dock-colorize-icons-label = Symbole einfärben
schema-dock-colorize-icons-description = Dock-Symbole mit einer einzelnen Farbe einfärben.
schema-dock-colorize-color-label = Farbton
schema-dock-colorize-color-description = Farbe zum Einfärben der Dock-Symbole, als Hex-Zeichenfolge.
schema-dock-colorize-intensity-label = Farbtonstärke
schema-dock-colorize-intensity-description = Wie stark der Farbton angewendet wird.

# --- general ---
schema-keyboard-repeat-delay-label = Verzögerung bis zur Wiederholung
schema-keyboard-repeat-delay-description = Millisekunden, die eine Taste gehalten wird, bevor sie zu wiederholen beginnt.
schema-keyboard-repeat-rate-label = Wiederholungsrate
schema-keyboard-repeat-rate-description = Wiederholungen pro Sekunde, während eine Taste gehalten wird.

# --- input ---
schema-input-xkb-layout-label = Tastaturlayout
schema-input-xkb-layout-description = XKB-Layoutnamen, durch Kommas getrennt, das erste ist beim Start aktiv. Leer verwendet die Systemvorgabe.
schema-input-xkb-variant-label = Tastaturvariante
schema-input-xkb-variant-description = XKB-Variantennamen, durch Kommas getrennt, eine pro Layout. Leer verwendet die Standardvariante jedes Layouts.
schema-input-xkb-options-label = Tastaturoptionen
schema-input-xkb-options-description = XKB-Optionszeichenfolgen.
schema-input-show-layout-in-bar-label = Layout in der Leiste anzeigen
schema-input-show-layout-in-bar-description = Zeigt das aktive Tastaturlayout in otto-bar, wenn es mehr als eines gibt.
schema-input-press-and-hold-accents-label = Akzente beim Halten
schema-input-press-and-hold-accents-description = Hält man einen Buchstaben wie e oder n gedrückt, erscheinen seine Akzentformen am Textcursor, statt dass er sich wiederholt.
schema-input-caps-lock-dictation-label = Mit der Feststelltaste diktieren
schema-input-caps-lock-dictation-description = Die Feststelltaste startet und stoppt das Diktat, statt Großbuchstaben festzustellen, und ihr Licht leuchtet, solange das Diktat zuhört.
schema-input-tap-enabled-label = Tippen zum Klicken
schema-input-tap-enabled-description = Ein Tippen auf dem Trackpad als Klick behandeln.
schema-input-tap-drag-enabled-label = Tippen und Ziehen
schema-input-tap-drag-enabled-description = Ein Ziehen mit einem Tippen, gefolgt von einer gehaltenen Berührung, beginnen.
schema-input-tap-drag-lock-enabled-label = Ziehsperre
schema-input-tap-drag-lock-enabled-description = Ein Tipp-Ziehen über ein kurzes Abheben des Fingers hinweg fortsetzen.
schema-input-touchpad-click-method-label = Klickmethode
schema-input-touchpad-click-method-description = Ob ein Klick über die Fingerzahl oder über Ecken bestimmt wird.
schema-input-touchpad-dwt-enabled-label = Beim Tippen ignorieren
schema-input-touchpad-dwt-enabled-description = Das Trackpad ignorieren, während die Tastatur benutzt wird.
schema-input-touchpad-natural-scroll-enabled-label = Natürliches Scrollen
schema-input-touchpad-natural-scroll-enabled-description = Der Inhalt folgt den Fingern.
schema-input-touchpad-left-handed-label = Linkshändig
schema-input-touchpad-left-handed-description = Primäre und sekundäre Taste vertauschen.
schema-input-touchpad-middle-emulation-enabled-label = Mittelklick-Emulation
schema-input-touchpad-middle-emulation-enabled-description = Beide Tasten gleichzeitig gedrückt ergibt einen Mittelklick.
schema-input-scroll-speed-label = Scrollgeschwindigkeit
schema-input-scroll-speed-description = Software-Multiplikator für Scrollereignisse.
schema-input-pointer-accel-speed-label = Verfolgungsgeschwindigkeit
schema-input-pointer-accel-speed-description = Zeigerbeschleunigung, von -1 (langsamste) bis 1 (schnellste).
schema-input-pointer-accel-profile-label = Zeigerbeschleunigung
schema-input-pointer-accel-profile-description = „Konstante Geschwindigkeit“ ist die reine Geschwindigkeit, „Geschwindigkeit folgt der Bewegung“ folgt der Kurve von libinput.

# --- audio ---
schema-audio-sound-enabled-label = Oberflächenklänge
schema-audio-sound-enabled-description = Klangrückmeldung für Oberflächenereignisse abspielen.
schema-audio-sound-theme-label = Klangschema
schema-audio-sound-theme-description = Name des XDG-Klangschemas. Leer erkennt automatisch.

# --- power_management ---
schema-power-management-manage-lid-switch-label = Deckelschalter verwalten
schema-power-management-manage-lid-switch-description = Otto reagiert auf den Deckel, statt es logind zu überlassen.
schema-power-management-on-lid-close-label = Beim Schließen des Deckels
schema-power-management-on-lid-close-description = Was geschieht, wenn der Laptop-Deckel geschlossen wird. Er schläft wie im Schlafmodus eingestellt.
schema-power-management-on-power-button-label = Beim Drücken der Einschalttaste
schema-power-management-on-power-button-description = Was geschieht, wenn die Hardware-Einschalttaste gedrückt wird. Schlafen folgt dem Schlafmodus.

# --- lock ---
schema-lock-locker-command-label = Sperrbildschirm-Befehl
schema-lock-locker-command-description = Der Sperrbildschirm, der zum Sperren der Sitzung gestartet wird.
schema-lock-locker-args-label = Argumente für den Sperrbildschirm
schema-lock-locker-args-description = An den Sperrbildschirm übergebene Argumente.
schema-lock-on-suspend-label = Sperren, wenn der Computer schläft
schema-lock-on-suspend-description = Den Bildschirm sperren, bevor der Computer in den Ruhezustand geht, damit er mit dem Sperrbildschirm aufwacht.

# --- login ---
schema-login-greeter-command-label = Anmeldebildschirm-Befehl
schema-login-greeter-command-description = Der im Anmeldemodus gestartete Anmeldebildschirm.
schema-login-greeter-args-label = Argumente für den Anmeldebildschirm
schema-login-greeter-args-description = An den Anmeldebildschirm übergebene Argumente.

# --- search ---
schema-search-folders-label = Indexierte Ordner
schema-search-folders-description = Ordner, in denen der Dateiindex sucht, mit allem darunter. ~ ist dein persönlicher Ordner.
schema-search-skip-code-repositories-label = Code-Repositorys überspringen
schema-search-skip-code-repositories-description = Jeden Ordner auslassen, der einen .git-Ordner enthält.
schema-search-index-removable-drives-label = Wechseldatenträger durchsuchen
schema-search-index-removable-drives-description = USB-Sticks und andere Laufwerke indexieren, solange sie angeschlossen sind.

# --- rendering ---
schema-rendering-renderer-label = Renderer
schema-rendering-renderer-description = Die GPU-API, mit der Otto in einer Sitzung vom Anmeldebildschirm zeichnet. Sitzungen im Fenster nutzen immer OpenGL.

# --- appswitcher ---
schema-appswitcher-follow-cursor-label = Umschalter folgt dem Zeiger
schema-appswitcher-follow-cursor-description = Fensterumschalter auf dem Bildschirm anzeigen, auf dem sich der Zeiger befindet.
schema-appswitcher-colorize-icons-label = Symbole im Umschalter einfärben
schema-appswitcher-colorize-icons-description = Die Symbolfärbung des Docks auch im Fensterumschalter anwenden. Ohne Wirkung, solange die Dock-Färbung aus ist.

## Late additions

# The auto-detect entry in a theme pop-up, offered when no theme is set.
settings-choice-automatic = Automatisch
settings-choice-system-language = Systemsprache


## Accent colour names
##
## The named accents Otto offers. Colour names, translated the way the
## platform names colours — not invented.

settings-choice-accent-blue = Blau
settings-choice-accent-purple = Lila
settings-choice-accent-pink = Pink
settings-choice-accent-red = Rot
settings-choice-accent-orange = Orange
settings-choice-accent-yellow = Gelb
settings-choice-accent-green = Grün
settings-choice-accent-mint = Mint
settings-choice-accent-teal = Petrol
settings-choice-accent-cyan = Cyan
settings-choice-accent-indigo = Indigo
settings-choice-accent-brown = Braun
settings-choice-accent-graphite = Graphit
# A workspace nobody has named, in the switcher and expose. `number` counts
# from 1. Follow the platform's own word for a virtual desktop.
workspace-numbered = Schreibtisch { $number }


## Launcher

# What the search field says when empty. It names the mode, because the
# launcher has three and the field is the only thing that says which is up.
launcher-search-everything = Apps und Fenster durchsuchen…
launcher-search-apps = Apps durchsuchen…
launcher-search-windows = Fenster durchsuchen…
# What is typed matched nothing.
launcher-no-results = Keine Ergebnisse
# Ask mode: what is typed is a request for an AI agent, not a search.
launcher-search-ask = Einen Agenten fragen…
# Ask mode, with an agent picked from the list: the empty field says whose
# request it is. { $agent } is the agent's name.
launcher-search-ask-agent = Frag @{ $agent }…
# Ask mode, once a request has been sent: the empty field takes the next one.
launcher-search-ask-more = Weitere Frage stellen…
# Agents mode: what is typed narrows the list of agent sessions to pick one
# to open.
launcher-search-agents = Agent-Sitzungen durchsuchen…
# Agents mode: a session in the list. Its title, when it has none yet.
launcher-agents-untitled = Unbenannte Sitzung
# Agents mode: what a session in the list is doing, before its folder.
launcher-agents-idle = Inaktiv
launcher-agents-done = Fertig
launcher-agents-working = Arbeitet
launcher-agents-needs-input = Wartet auf Antwort
launcher-agents-error = Fehlgeschlagen
launcher-agents-none = Noch keine Agent-Sitzungen
canvas-sessions-heading = Agenten
stash-drop-invite = Dateien hier ablegen, um sie zu sammeln
# Ask mode: the files that go with a request, under it in the log, or above
# the field before it is sent. { $files } is their names, comma-separated.
# Ask mode, while an existing session is being opened to continue it.
launcher-ask-opening = Sitzung wird geöffnet…
launcher-ask-loading = Unterhaltung wird geladen…
# The session is going to its terminal window.
launcher-ask-handing-over = Weiter im Terminal…
launcher-ask-handing-over-busy = Erst wird der laufende Vorgang beendet, dann weiter im Terminal…
# The terminal window's title, as the dock shows it.
launcher-ask-window-title = Ask: @{ $agent }: { $title }
launcher-ask-window-title-agent = Ask: @{ $agent }
launcher-ask-window-title-plain = Ask: { $title }
launcher-ask-window-title-bare = Ask
# Ask mode: the last line of the log above the field, saying what the agent is
# doing now.
launcher-ask-starting = { $agent } wird gestartet…
launcher-ask-starting-agent = Agent wird gestartet…
launcher-ask-thinking = Denkt nach…
launcher-ask-writing = Schreibt…
launcher-ask-running = { $tool } wird ausgeführt…
launcher-ask-working = Arbeitet…
launcher-ask-sending = Nächste Nachricht wird gesendet…
# The agent asked for permission; its answers are the rows under the field.
launcher-ask-waiting = Wartet unten auf eine Antwort
# Ask mode: the line under the status naming the agent and the mode it is in.
# The agent is shown as a handle, like "@Claude"; the mode's name follows in a
# pill of its own, and the hint after it, only when the agent has more than one
# mode. Keep the hint's brackets: they hold it apart from the mode.
launcher-ask-agent = @{ $agent }
launcher-ask-mode-hint = (Shift+Tab zum Wechseln)
# Ask mode: a tool call the agent made, in the log. { $tool } is the command or
# file, as the agent names it.
launcher-ask-step-running = ▸ { $tool }
launcher-ask-step-done = ✓ { $tool }
launcher-ask-step-failed = ✗ { $tool }
launcher-ask-step-denied = Abgelehnt: { $tool }
# Ask mode: under a request in the log, what became of it.
launcher-ask-queued = In Warteschlange
launcher-ask-cancelled = Abgebrochen
launcher-ask-failed = Fehlgeschlagen: { $error }
# Ask mode, when the agent service is not running to take a request.
launcher-ask-unreachable = Der Agent-Dienst läuft nicht
# Ask mode: the agent asked the person something (a choice, a value, a link to
# open). The rows under the field are the answers; these are their labels.
launcher-input-yes = Ja
launcher-input-no = Nein
launcher-input-continue = Weiter
launcher-input-skip = Diese überspringen
launcher-input-decline = Nicht antworten
launcher-input-open-link = Link öffnen
# Sends a request that only asked to open a link.
launcher-input-done = Fertig
launcher-input-send = Antworten senden
# Beside an option the agent suggests.
launcher-input-suggested = Vorgeschlagen
# What the empty field says while it takes the answer.
launcher-input-type-answer = Deine Antwort…
launcher-input-type-number = Eine Zahl…
launcher-input-type-other = Oder eine eigene Antwort…
# In the log, above a question when the agent asked several.
launcher-input-progress = Frage { $current } von { $total }
# In the log, a question already answered, and its answer.
launcher-input-answer = { $question }: { $answer }
launcher-input-skipped = Übersprungen
# In the log, under a request nobody answered the usual way.
launcher-input-declined = Abgelehnt
launcher-input-dismissed = Verworfen
launcher-input-unanswered = Nicht beantwortet
# In the log, under a question, when the answer typed can’t be taken.
launcher-input-error-empty = Hier fehlt eine Antwort
launcher-input-error-number = Das muss eine Zahl sein
launcher-input-error-integer = Das muss eine ganze Zahl sein
launcher-input-error-min = Mindestens { $min }
launcher-input-error-max = Höchstens { $max }
launcher-input-error-short = Mindestens { $min } Zeichen
launcher-input-error-long = Höchstens { $max } Zeichen
launcher-input-error-pick-min = Auswahl: mindestens { $min }
launcher-input-error-pick-max = Auswahl: höchstens { $max }

# The badge on a result row, saying what kind of thing it is. Very short —
# it sits in a small pill beside the result.
launcher-badge-app = App
launcher-badge-window = Fenster
launcher-badge-calc = Rechner


## Agent service

## The dialog otto-agents puts up when an agent asks to use a tool. The
## sentence is composed by the service and drawn by the islands.

# { $agent } is the agent's name; { $action } one of the phrases below.
agents-permission-title = { $agent } möchte { $action }
# What the tool does, by kind. Each completes "{ $agent } wants to …".
agents-permission-read = eine Datei lesen
agents-permission-edit = eine Datei bearbeiten
agents-permission-delete = eine Datei löschen
agents-permission-move = eine Datei verschieben
agents-permission-search = suchen
agents-permission-execute = einen Befehl ausführen
agents-permission-fetch = etwas aus dem Web laden
agents-permission-switch-mode = die Arbeitsweise ändern
agents-permission-tool = ein Werkzeug verwenden
# The dialog's body: the session's folder, as ~/… when it is under home.
agents-permission-in-folder = in { $folder }
# The dialog's own words for the answer buttons, chosen by the option's kind
# rather than the agent's label, which the agent could word misleadingly.
agents-permission-allow = Erlauben
agents-permission-allow-always = Immer erlauben
agents-permission-reject = Ablehnen
agents-permission-reject-always = Nie erlauben
# The button that hands the question to the Ask window instead.
agents-permission-open-in-ask = In Ask öffnen
# The same button for a session started in Preview about a file: the
# question opens there, beside the file. Use the app's name as in its menu entry.
agents-permission-open-in-preview = In Studio öffnen


## Emoji picker

# What the search field says when empty.
emoji-search = Emoji suchen…
# Shown in the grid when nothing matches what was typed.
emoji-no-results = Keine Emojis gefunden
# The section and tab titles. These are Unicode's own category names, and
# the CLDR translations of them are the reference where one exists.
emoji-group-recent = Zuletzt verwendet
emoji-group-smileys = Smileys und Emotionen
emoji-group-people = Menschen und Körper
emoji-group-nature = Tiere und Natur
emoji-group-food = Essen und Trinken
emoji-group-travel = Reisen und Orte
emoji-group-activities = Aktivitäten
emoji-group-objects = Objekte
emoji-group-symbols = Symbole
emoji-group-flags = Flaggen


## Login, lock and authentication
##
## The greeter, the lock screen, and the panel both of them draw. Text that
## arrives from PAM or greetd at runtime is not here: those localise
## themselves, and restating them would be guessing at another program's words.
# Button under the login/lock card, offered only while the fingerprint reader
# is being waited on: it abandons the finger and asks for a password instead.
# The button sizes itself to the text, but it sits on a card 380pt wide — keep
# it to roughly 20 characters so it does not overhang.
auth-enter-password = Passwort eingeben

# Stands in for the person's name above the field when nobody has been
# identified yet — the greeter before a username is typed. Drawn 22pt bold and
# centred on a 380pt card; two or three words at most.
auth-sign-in = Anmelden

# strftime pattern for the time in the large clock above the login/lock card,
# not prose: only the %-codes and the separators between them are yours.
# Change it where the local convention differs — %-I:%M %p for a 12-hour
# locale. The digits render at 46pt, so keep the result short.
auth-clock-time-format = %H:%M

# strftime pattern for the date under that clock, again not prose. Reorder the
# parts and change the punctuation to suit the locale (German would be
# "%A, %-d. %B"); the weekday and month names are translated by the system, so
# do not spell them out here. Renders at 15pt in a 360pt box.
auth-clock-date-format = %A, %-d. %B

### otto-greeter — the login screen shown before any session exists.
### Everything here is drawn on the login card, centred on the wallpaper.
### The card is narrow: prompts sit above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field while the login screen is asking who is logging
# in. One line, above a text field roughly 20 characters wide — keep it to one
# or two words.
greeter-prompt-username = Benutzername

# Label above the input field once a password is what is being asked for.
# Replaces the username label in the same place, same width.
greeter-prompt-password = Passwort

# Label above the field during the pause between the username being submitted
# and the login service asking its first question. It replaces the prompt, so
# it must fit the same one-line slot. Ends in an ellipsis: work is in progress.
greeter-prompt-authenticating = Authentifizierung…

# Status line under the field: the login service (greetd) could not be reached
# or stopped responding mid-login. { $error } is the operating system's own
# error text and arrives in English. The line is clipped, not wrapped, so keep
# the part before the error short.
greeter-error-service-unavailable = Anmeldedienst nicht erreichbar: { $error }

# Status line under the field: the login service closed the connection while a
# login was in progress. The screen has returned to the username field.
greeter-error-service-gone = Anmeldedienst nicht mehr verfügbar

# Status line under the field: the session was asked to start and the login
# screen is still here several seconds later, so the session did not launch.
# { $session } is the session's own name from its .desktop file ("Otto",
# "GNOME") and is never translated.
greeter-error-session-did-not-start = { $session } wurde nicht gestartet

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the session starts. One short line.
greeter-status-authenticated = Authentifiziert

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
greeter-status-place-finger = Finger auf den Sensor legen

# As above, for a swipe reader rather than one you rest a finger on.
greeter-status-swipe-finger = Finger über den Sensor ziehen

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names, in the middle of the sentence
# — reorder the line freely, but keep it to the same one clipped line. The
# lock screen says the same thing in lock-status-*-named-finger; the two are
# separate keys because the two screens are separate places.
greeter-status-place-named-finger = { $finger } auf den Sensor legen
greeter-status-swipe-named-finger = { $finger } über den Sensor ziehen

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
greeter-status-no-match = Fingerabdruck nicht erkannt

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
greeter-status-waiting-for-reader = Warten auf den Fingerabdrucksensor…

# Replaces the input field entirely once the login has succeeded and the
# session is being launched. Centred on the card, one short line.
greeter-status-starting-session = Sitzung wird gestartet…

# Status line under the field: the system refused the suspend request from the
# login screen (a policy decision, not a failure). One short line.
greeter-power-suspend-denied = Ruhezustand nicht erlaubt

# As above, for the restart request.
greeter-power-restart-denied = Neustart nicht erlaubt

# As above, for the shut down request.
greeter-power-shutdown-denied = Herunterfahren nicht erlaubt

# Status line under the field: the suspend request could not be run at all —
# the system tool behind it is missing or failed to launch. One short line.
greeter-power-suspend-failed = Ruhezustand nicht möglich

# As above, for the restart request.
greeter-power-restart-failed = Neustart nicht möglich

# As above, for the shut down request.
greeter-power-shutdown-failed = Herunterfahren nicht möglich

### otto-lock — the lock screen shown over a running session.
### Everything here is drawn on the unlock card, centred on each screen.
### The card is narrow: the prompt sits above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field on the lock screen. Also the fallback when the
# authentication stack asks a question with no readable text of its own.
# One line, above a field roughly 20 characters wide — one or two words.
lock-prompt-password = Passwort

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the screen unlocks. One short line.
lock-status-authenticated = Authentifiziert

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
lock-status-place-finger = Finger auf den Sensor legen

# As above, for a swipe reader rather than one you rest a finger on.
lock-status-swipe-finger = Finger über den Sensor ziehen

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names below, in the middle of the
# sentence — reorder the line freely, but keep it to the same one clipped line.
lock-status-place-named-finger = { $finger } auf den Sensor legen
lock-status-swipe-named-finger = { $finger } über den Sensor ziehen

# The ten fingers a fingerprint reader can ask for by name, as they appear
# inside the two lines above and nowhere else. Lower case, no article: the
# sentence supplies it. If the local grammar needs an article or a possessive
# glued to the name, move it out of the sentence and into these instead.
auth-finger-left-thumb = Linken Daumen
auth-finger-left-index = Linken Zeigefinger
auth-finger-left-middle = Linken Mittelfinger
auth-finger-left-ring = Linken Ringfinger
auth-finger-left-little = Linken kleinen Finger
auth-finger-right-thumb = Rechten Daumen
auth-finger-right-index = Rechten Zeigefinger
auth-finger-right-middle = Rechten Mittelfinger
auth-finger-right-ring = Rechten Ringfinger
auth-finger-right-little = Rechten kleinen Finger

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
lock-status-no-match = Fingerabdruck nicht erkannt

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
lock-status-waiting-for-reader = Warten auf den Fingerabdrucksensor…

# Status line under the field: the lock screen could not work out whose
# session it is locking, so there is no account to authenticate against.
# Rare, and not recoverable from the lock screen. One line.
lock-error-no-user = Kein Benutzer zur Authentifizierung

# Status line under the field: the authentication stack stopped answering
# part-way through an attempt. The card offers another try afterwards.
lock-error-service-failed = Authentifizierungsdienst antwortet nicht

# Status line under the field: the account name of the locked session cannot
# be used for authentication (it contains something the stack rejects).
lock-error-invalid-user = Ungültiger Benutzername

# Status line under the field: the authentication stack could not be started
# at all, so no password can be checked.
lock-error-unavailable = Authentifizierung nicht verfügbar

# Status line under the field: an attempt failed and the authentication stack
# gave no reason. { $status } is its numeric result code, shown so a support
# request has something to quote; do not translate it.
lock-error-auth-failed = Authentifizierung fehlgeschlagen ({ $status })

# Status line under the field: the system refused the suspend request from the
# lock screen (a policy decision, not a failure). One short line.
lock-power-suspend-denied = Ruhezustand nicht erlaubt

# As above, for the restart request.
lock-power-restart-denied = Neustart nicht erlaubt

# As above, for the shut down request.
lock-power-shutdown-denied = Herunterfahren nicht erlaubt

# Status line under the field: the suspend request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
# The line is clipped, not wrapped, so keep the part before the error short.
lock-power-suspend-failed = Ruhezustand nicht möglich: { $error }

# As above, for the restart request.
lock-power-restart-failed = Neustart nicht möglich: { $error }

# As above, for the shut down request.
lock-power-shutdown-failed = Herunterfahren nicht möglich: { $error }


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
peek-fact-kind = Art
# Column heading for the file's size on disk. Max ~12 characters.
peek-fact-size = Größe
# Column heading for an image's or a video's pixel dimensions. Max ~12 characters.
peek-fact-dimensions = Abmessungen
# Column heading for a video's or an audio track's running time. Max ~12 characters.
peek-fact-duration = Dauer
# Column heading for an image's total pixel count, in megapixels. Max ~12 characters.
peek-fact-pixels = Pixel
# Column heading for a PDF's page count. Max ~12 characters.
peek-fact-pages = Seiten
# Column heading for a PDF's document title, taken from the document itself.
# Max ~12 characters.
peek-fact-title = Titel
# Column heading for a song's performer, from its ID3 tags. Max ~12 characters.
peek-fact-artist = Interpret
# Column heading for a song's album, from its ID3 tags. Max ~12 characters.
peek-fact-album = Album
# Column heading for a song's year of release, from its ID3 tags. Max ~12 characters.
peek-fact-year = Jahr

# Subtitle of the card for a file that is zero bytes long. Shown under the
# file's name in place of its type.
peek-empty-file = Leere Datei
# Subtitle for an image with too many pixels to decode safely. Its real
# dimensions are still listed below it.
peek-image-too-large = Zu groß für eine Vorschau
# The value beside "Pixels" on that card. $count is a whole number of
# megapixels.
peek-megapixels = { $count } Megapixel
# Subtitle for a PDF when no page rasteriser is installed. $packages is a
# comma-separated list of package names — pdftoppm's package and so on — and
# is not translated. Wraps to two lines if it has to.
peek-pdf-install-rasteriser = Eines davon installieren: { $packages } — dann erscheinen die Seiten
# Which page of a PDF the panel is showing, in the corner of its title strip.
# $page and $pages are whole numbers. Very little room — keep it to a few
# characters, and drop the word for "page" if the language can.
peek-page-of = { $page } / { $pages }


## Preview — chat

# The chat field beside a file in Preview, before anything is typed.
# $name is the file's name.
preview-chat-placeholder = Frage zu { $name }
# Shown in the empty chat beside a file, until something is asked.
preview-chat-empty = Frag einen Agenten zu dieser Datei oder lass sie ändern.
# Over the chat field in Preview, when marks drawn on the file will go with
# the next message. $marks lists their numbers ("1, 2"); $count is how many.
preview-chat-marks = { $count ->
    [one] Markierung { $marks } geht mit deiner Nachricht mit
   *[other] Markierungen { $marks } gehen mit deiner Nachricht mit
}


## Peek — listings
##
## A folder or an archive is previewed as a list of what is inside, with one
## summary line under it.

# Summary line for a folder with nothing in it.
peek-empty-folder = Leerer Ordner
# Summary line for a folder or archive: how many entries it holds. Hidden
# entries are counted.
peek-item-count =
    { $count ->
        [one] { $count } Objekt
       *[other] { $count } Objekte
    }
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
peek-error-not-previewable = dies ist keine Datei, die sich in der Vorschau zeigen lässt
# The file's metadata could not be read.
peek-error-stat-file = die Dateiinformationen sind nicht lesbar: { $error }
# The file's bytes could not be read. Also used by the text previewer.
peek-error-read-file = die Datei ist nicht lesbar: { $error }
# The file cannot be rewound, so it cannot be identified and then read.
peek-error-not-seekable = in der Datei lässt sich nicht zurückspringen
# The worker refused to parse the file because it could not confine itself
# first. Parsing an untrusted file uncontained is not something Otto does.
peek-error-sandbox = das Vorschauprogramm ließ sich nicht isolieren: { $error }

# Image previewer.
peek-error-read-image = das Bild ist nicht lesbar: { $error }
# The bytes are an image format this build has no decoder for.
peek-error-image-unsupported = kein Bildformat, das dieser Build decodieren kann
peek-error-image-no-size = das Bild gibt keine Größe an
peek-error-image-decode = das Bild ließ sich nicht decodieren: { $error }
peek-error-image-readback = das decodierte Bild ließ sich nicht zurücklesen

# SVG previewer. "the drawing" means the SVG, as distinct from a photograph.
peek-error-read-drawing = die Zeichnung ist nicht lesbar: { $error }
peek-error-drawing-parse = die Zeichnung ließ sich nicht auswerten
peek-error-drawing-surface = keine Fläche, um sie darzustellen
peek-error-drawing-readback = die Zeichnung ließ sich nicht zurücklesen

# Text previewer: the bytes are not text in UTF-8 or in Latin-1.
peek-error-not-text = diese Datei ist in keiner gelesenen Codierung Text

# PDF previewer.
peek-error-read-document = das Dokument ist nicht lesbar: { $error }
peek-error-page-readback = die gerenderte Seite ließ sich nicht lesen

# Folder listing.
peek-error-read-folder = der Ordner ist nicht lesbar

## The worker process itself failed. "the previewer" is the separate program
## that parses the file; a person never sees it by name anywhere else, so
## describing it as "the previewer" rather than naming it is deliberate.

peek-error-previewer-missing = das Vorschauprogramm ist nicht auffindbar: { $error }
peek-error-previewer-start = das Vorschauprogramm ließ sich nicht starten: { $error }
peek-error-previewer-no-output = das Vorschauprogramm lieferte keine Ausgabe
peek-error-previewer-unreadable = das Vorschauprogramm lieferte etwas Unlesbares
peek-error-previewer-failed = das Vorschauprogramm brach ab: { $error }
# The worker was still going after the deadline and was killed.
peek-error-timeout = diese Datei brauchte zu lange für eine Vorschau

## Islands
##
## The dynamic island: the small dark bubble at the top of the screen that
## grows into a notification card, and the permission dialogs the portal
## raises through it. Space is very tight — a card is about 320 px wide and
## 64 px tall, drawn at 9–13 px.


## Islands — notification card

islands-music-elsewhere = Wird auf einem anderen Gerät abgespielt
islands-dictation = Hört zu…
islands-dictation-sending = Wird gesendet …
islands-dictation-needs-model = Diktieren braucht ein Modell
islands-dictation-needs-model-body = Klicken, um eines in den Einstellungen zu laden

# The button that dismisses a notification card. Drawn inside a fixed 40 px
# column at 9 px, so it must fit in roughly 7 characters — a shorter word is
# better than a truer one here.
islands-close = Schließen

# Age of a notification, shown at the bottom right of its card. Under a
# minute old.
islands-elapsed-just-now = gerade eben
# Age of a notification between one minute and an hour old. $count is whole
# minutes. English abbreviates hard ("5m ago") because there is no room for
# more; keep it to about 7 characters.
islands-elapsed-minutes = vor { $count } Min.
# Age of a notification an hour or more old. $count is whole hours. Same
# width constraint as above.
islands-elapsed-hours = vor { $count } Std.


## Islands — permission dialogs
##
## Default button labels for a dialog raised by the desktop portal — screen
## sharing, file access. An application may supply its own labels instead, in
## which case these are not used. Buttons are side by side and narrow: one
## word each.

# Grants the request outright, when the dialog asks nothing else.
islands-dialog-allow = Erlauben
# Grants the request when the dialog also asks the person to choose something
# — which screen to share, for instance — so it carries them onward rather
# than simply consenting.
islands-dialog-continue = Fortfahren
# Refuses the request.
islands-dialog-deny = Ablehnen


## Islands — agents' questions
##
## An agent (Claude, say) asking the person something: one question a page,
## with the options as rows beneath it. The dialog owns these words, not the
## agent — only the question and its options come from the agent itself.
## Buttons sit side by side and narrow: one word each.

# Sends the answers back to the agent, on the last (or only) question.
islands-dialog-answer = Antworten
# Leaves every question unanswered and lets the agent carry on without them.
islands-dialog-skip = Überspringen
# Goes on to the next question, keeping what has been picked so far. Shown in
# the place of "Answer" until the last question.
islands-dialog-next = Weiter
# Goes back to the question before. A small button at the top-left corner; the
# chevron pointing back is drawn, so the word alone belongs here.
islands-dialog-back = Zurück
# Which question of how many this is: a caption on its own line between the
# options and the buttons, shown whenever there is more than one question.
islands-dialog-page = { $current } von { $total }
# Under a question that takes any number of answers, where the rows are
# toggles rather than a single choice. No full stop: it is a hint, not a
# sentence of instructions.
islands-dialog-multi-hint = Zutreffendes auswählen


## Accessibility
##
## Spoken by a screen reader, never drawn on screen, so these are the only
## strings in the catalogue with no width limit — say the whole thing rather
## than abbreviating. They name parts of the desktop a sighted person
## recognises by shape: read them as answers to "what is this?".

a11y-dock = Dock
a11y-app-running = Läuft
a11y-app-not-running = Läuft nicht
a11y-app-switcher = Programmumschalter
a11y-windows = Fenster
a11y-workspaces = Schreibtische
a11y-untitled-window = Fenster ohne Titel
a11y-menu-bar = Menüleiste
a11y-status = Status
a11y-tray-item = Symbol { $number }
a11y-notifications = Mitteilungen
a11y-categories = Kategorien
a11y-search-settings = Einstellungen durchsuchen
a11y-results = Ergebnisse
a11y-settings = Einstellungen
a11y-preview = Vorschau
a11y-preview-page = Vorschau, Seite { $page } von { $pages }
a11y-preview-pages = Vorschau, { $pages } Seiten
a11y-preview-shortened = Vorschau, gekürzt

## The Photos view

files-view-photos = Fotos
files-photos-day = { $weekday }, { $day }. { $month }
files-photos-day-year = { $weekday }, { $day }. { $month } { $year }
files-photos-undated = Ohne Datum
files-photos-other = Andere Dateien
files-photos-summary = { $images }, { $folders }
files-photos-images =
    { $count ->
        [one] 1 Bild
       *[other] { $count } Bilder
    }
files-photos-folders =
    { $count ->
        [one] 1 Ordner
       *[other] { $count } Ordner
    }

files-weekday-sun = Sonntag
files-weekday-mon = Montag
files-weekday-tue = Dienstag
files-weekday-wed = Mittwoch
files-weekday-thu = Donnerstag
files-weekday-fri = Freitag
files-weekday-sat = Samstag

files-month-long-jan = Januar
files-month-long-feb = Februar
files-month-long-mar = März
files-month-long-apr = April
files-month-long-may = Mai
files-month-long-jun = Juni
files-month-long-jul = Juli
files-month-long-aug = August
files-month-long-sep = September
files-month-long-oct = Oktober
files-month-long-nov = November
files-month-long-dec = Dezember
files-photos-month = { $month } { $year }
files-photos-folders-title = Ordner
files-photos-group-day = Nach Tag
files-photos-group-month = Nach Monat
files-photos-group-none = Nicht gruppieren
files-photos-info-kind = { $format }-Bild
files-photos-info-copied = Kopiert
files-photos-info-dimensions = Abmessungen
files-photos-info-modified = Geändert
files-photos-info-taken = Aufgenommen
files-photos-info-where = Ort
files-photos-info-camera = Kamera
files-photos-info-lens = Objektiv
files-photos-info-exposure = Belichtung
files-photos-info-location = Ort
files-photos-info-many =
    { $count ->
        [one] 1 Objekt
       *[other] { $count } Objekte
    }


## otto-authorize — the panel that asks for the password before a sensitive setting changes.
## The reason line is composed by Otto from the setting and the value asked for; { $value } is the program or options, quoted.

authorize-cancel = Abbrechen
authorize-error-failed = Authentifizierung fehlgeschlagen
authorize-path-in = { $name } (in { $dir })
polkit-unknown-program = Ein unbekanntes Programm

## Settings › Privacy: what apps were allowed, read from xdg-permission-store.

settings-pane-notifications = Mitteilungen
notifications-do-not-disturb = Nicht stören
notifications-do-not-disturb-detail = Neue Mitteilungen landen direkt in ihrem Stapel, ohne sich zu öffnen – außer sie sind dringend
notifications-show-in-top-bar = In der oberen Leiste zeigen
notifications-show-in-top-bar-detail = Eine Glocke mit einem Menü, um Nicht stören ein- und auszuschalten
notifications-group-apps = Apps
notifications-apps-none = Noch keine App hat eine Mitteilung gesendet
notifications-delivery-banners = Banner
notifications-delivery-stack-only = Nur Stapel
notifications-delivery-off = Aus

privacy-applies-to-unsandboxed = gilt für alle Apps außerhalb einer Sandbox
privacy-app-unsandboxed = Apps außerhalb einer Sandbox
privacy-decision-allow = Erlauben
privacy-decision-ask = Fragen
privacy-decision-deny = Nicht erlauben
privacy-forget = Vergessen
privacy-group-screen = Bildschirmfreigabe
privacy-reading = Wird gelesen …
privacy-remembered-by = gemerkt von { $desktop }
privacy-remote-desktop = Steuert Maus und Tastatur und sieht deinen Bildschirm
privacy-reset = Zurücksetzen
privacy-screencast = Nimmt deinen Bildschirm auf
privacy-screencast-monitor = Nimmt den Bildschirm { $screen } auf
privacy-screencast-window = Nimmt ein Fenster auf
privacy-screen-none = Für keine App ist gespeichert, dass sie deinen Bildschirm freigeben darf
privacy-screenshot = Macht Bildschirmfotos
privacy-screenshot-allowed = Macht Bildschirmfotos, ohne zu fragen
privacy-screenshot-denied = Darf keine Bildschirmfotos machen
privacy-store-unavailable = Freigaben können nicht gelesen werden
privacy-store-unavailable-detail = Der Berechtigungsspeicher (xdg-permission-store, Teil von xdg-desktop-portal) ist nicht verfügbar
settings-pane-privacy = Datenschutz

screencast-picker-remember = Für { $app } merken

## Users pane

settings-pane-account = Benutzer
settings-account-picture = Bild
settings-account-picture-detail = Wird auf dem Anmelde- und Sperrbildschirm angezeigt
settings-account-choose-picture = Bild auswählen
settings-account-picture-unreadable = Diese Datei ist kein Bild, das Otto lesen kann
settings-account-full-name = Vollständiger Name
settings-account-name = Accountname
settings-account-type = Accounttyp
settings-account-type-administrator = Administrator
settings-account-type-standard = Standard
settings-account-no-accountsservice = Kann hier nicht geändert werden: AccountsService läuft nicht
settings-account-not-permitted = Das System hat diese Änderung nicht erlaubt
settings-group-password = Passwort
settings-account-current-password = Aktuelles Passwort
settings-account-new-password = Neues Passwort
settings-account-confirm-password = Neues Passwort bestätigen
settings-account-change-password = Passwort ändern
settings-account-change-password-ellipsis = Passwort ändern …
settings-account-password-detail = Zum Anmelden, Entsperren des Bildschirms und Bestätigen von Änderungen
settings-account-password-changing = Passwort wird geändert …
settings-account-password-changed = Passwort geändert
settings-account-password-missing = Gib dein aktuelles und ein neues Passwort ein
settings-account-password-mismatch = Die neuen Passwörter stimmen nicht überein
settings-account-password-same = Das neue Passwort ist dasselbe wie das aktuelle
settings-account-password-wrong-current = Das aktuelle Passwort ist falsch
settings-account-password-failed = Das Passwort konnte nicht geändert werden
settings-account-reset-password-ellipsis = Passwort zurücksetzen …
settings-account-reset-detail = Ein neues Passwort für diesen Account festlegen
settings-account-working = Warten auf das System …
settings-users-you = { $kind } · Du
settings-users-reset-title = Passwort für { $name } zurücksetzen
settings-users-reset-action = Passwort zurücksetzen
settings-users-add-title = Benutzer hinzufügen
settings-users-add-action = Benutzer hinzufügen
settings-users-delete-title = { $name } löschen?
settings-users-delete-body = Die Person kann sich dann nicht mehr anmelden. Ihr persönlicher Ordner bleibt erhalten.
settings-users-delete-action = Benutzer löschen
settings-users-invalid-name = Accountnamen beginnen mit einem Kleinbuchstaben und enthalten nur a–z, 0–9, - und _
settings-users-name-taken = Es gibt bereits einen Account mit diesem Namen
settings-users-password-missing = Gib ein Passwort für den Account ein

## Einstellungen › Diktat

settings-pane-dictation = Diktat
settings-dictation-intro = Gesprochenes wird in ein Textfeld geschrieben und auf diesem Computer erkannt. Strg+D diktiert im Launcher, Strg+Alt+M in anderen Apps. Ist kein Textfeld aktiv, gehen die Worte an Ask.
settings-dictation-model = Modell
settings-dictation-model-missing = { $name } ist noch nicht geladen ({ $size }). Lade es herunter, um zu diktieren.
settings-dictation-models = Modelle
settings-dictation-models-checking = Wird geprüft…
settings-dictation-models-unavailable = Der Sprachdienst otto-stt ist nicht installiert oder ist nicht gestartet.
settings-dictation-download = Laden
settings-dictation-cancel = Abbrechen
settings-dictation-use = Verwenden
settings-dictation-remove = Entfernen
settings-dictation-show = Zeigen
settings-dictation-hide = Ausblenden
settings-dictation-more-models = { $count } weitere Modelle
settings-dictation-fewer-models = Weniger Modelle
settings-dictation-more-models-detail = Für andere Sprachen, oder größer und genauer.
settings-dictation-in-use = In Verwendung
settings-dictation-downloading = Wird geladen… { $done } von { $total }
settings-dictation-download-failed = Der Download wurde nicht abgeschlossen: { $error }
settings-dictation-language = Sprache
settings-dictation-language-auto = Automatisch
settings-dictation-language-detail = Die gesprochene Sprache. Mehrsprachige Modelle erkennen sie bei Automatisch selbst.
settings-dictation-sounds = Töne
settings-dictation-sounds-detail = Ein Ton, wenn das Mikrofon angeht, und ein anderer, wenn es ausgeht
settings-dictation-caps-lock = Mit der Feststelltaste diktieren
settings-dictation-caps-lock-detail = Die Feststelltaste startet und stoppt das Diktat, statt Großbuchstaben festzustellen. Ihr Licht leuchtet, solange das Diktat zuhört
settings-dictation-caps-lock-remapped = Deine Tastaturoptionen geben der Feststelltaste schon eine andere Aufgabe, und dabei bleibt es
settings-dictation-autostart = Diktat beim Anmelden starten
settings-dictation-autostart-detail = Startet otto-dictate mit der Sitzung, wie die obere Leiste. Gilt ab der nächsten Anmeldung

## Studio — menus and the keyboard shortcuts sheet

studio-menu-file = Ablage
studio-menu-edit = Bearbeiten
studio-menu-marks = Markierungen
studio-menu-view = Darstellung
studio-menu-help = Hilfe
studio-close = Fenster schließen
studio-undo = Widerrufen
studio-redo = Wiederholen
studio-copy = Kopieren
studio-select-all = Alles auswählen
studio-pen = Dem Agenten zeigen
studio-show-marks = Markierungen zeigen
studio-delete-mark = Letzte Markierung löschen
studio-zoom-in = Vergrößern
studio-zoom-out = Verkleinern
studio-zoom-fit = In Fenster einpassen
studio-previous-page = Vorherige Seite
studio-next-page = Nächste Seite
studio-sidebar = Seiten zeigen
studio-chat = Chat zeigen
studio-shortcuts = Tastaturkurzbefehle
studio-sheet-document = Dokument
studio-sheet-chat = Chat
studio-sheet-scroll = Blättern
studio-sheet-page = Nächster Bildschirm
studio-sheet-ends = Anfang und Ende
studio-sheet-zoom-pointer = Am Zeiger zoomen
studio-sheet-stop = Stift weglegen
studio-sheet-send = Senden
studio-sheet-dictate = Diktieren
studio-sheet-stop-agent = Agent anhalten
studio-sheet-to-document = Zurück zum Dokument
studio-sheet-cmd = Cmd wirkt überall wie Strg
# Toggle: the strip of tools that fill in and mark up a PDF, written into
# the file itself.
studio-markup = Markup-Werkzeuge
# Writes a PDF's form and markup changes over the file.
studio-save = Sichern
# Saves the PDF under another name or in another folder, and carries on with that file.
studio-save-as = Sichern unter …
# The save dialog's title.
studio-save-as-title = Kopie sichern
studio-open-title = In Studio öffnen
studio-open-filter-all = Bilder und Dokumente
studio-open-filter-pictures = Bilder
studio-pick-hint = Wähle eine Datei zum Öffnen
# The line under the file's name in the header: how many pages it has.
studio-subtitle-pages =
    { $count ->
        [one] { $count } Seite
       *[other] { $count } Seiten
    }
# The same line, while the file holds changes not yet saved.
studio-subtitle-edited = Bearbeitet
# Asked when a window with unsaved changes is closed. $name is the file's name.
studio-close-title = Änderungen an „{ $name }“ sichern?
studio-close-body = Deine Änderungen gehen verloren, wenn du sie nicht sicherst.
studio-close-discard = Nicht sichern
studio-close-cancel = Abbrechen
# Asked when saving would replace changes made to the file by another app
# since it was opened. $name is the file's name.
studio-changed-title = „{ $name }“ wurde auf dem Datenträger geändert
studio-changed-body = Beim Sichern werden die anderswo vorgenommenen Änderungen ersetzt.
# Saves over the file anyway, replacing the changes made elsewhere.
studio-changed-overwrite = Trotzdem sichern
# Shown when a PDF's changes couldn't be written; the reason follows on its
# own line. $name is the file's name.
studio-save-failed-title = „{ $name }“ konnte nicht gesichert werden
studio-save-failed-body = Sichere eine Kopie an einem anderen Ort, um deine Änderungen zu behalten.
# Deletes the highlight, drawing, text or signature selected on the page.
studio-delete-selection = Auswahl löschen
studio-sheet-next-field = Nächstes Formularfeld
# The card a signature is drawn on, once, before it is placed on a PDF.
studio-signature-title = Unterschrift zeichnen
studio-signature-hint = Über der Linie unterschreiben
studio-signature-clear = Löschen
studio-signature-cancel = Abbrechen
studio-signature-done = Fertig
studio-menu-markup = Markup
studio-markup-select = Auswählen
studio-markup-highlight = Hervorheben
studio-markup-underline = Unterstreichen
studio-markup-strike-out = Durchstreichen
studio-markup-draw = Zeichnen
studio-markup-text = Text
studio-markup-signature = Unterschrift
studio-new-signature = Neue Unterschrift zeichnen…
studio-signature-from-photo = Foto aufnehmen…
studio-manage-signatures = Unterschriften verwalten…
studio-signature-row = Unterschrift { $number }
studio-photo-title = Unterschrift von einem Foto
studio-photo-hint = Unterschreib auf weißem Papier und halt es vor die Kamera.
studio-photo-asking = Kamera wird angefragt…
studio-photo-starting = Kamera wird gestartet…
studio-photo-no-camera = Keine Kamera gefunden
studio-photo-refused = Studio darf die Kamera nicht verwenden
studio-photo-failed = Die Kamera funktioniert nicht mehr
studio-photo-picture-failed = Das Bild konnte nicht geöffnet werden
studio-photo-result-empty = Hier erscheint deine Unterschrift
studio-photo-contrast = Kontrast
studio-photo-choose = Bild auswählen…
studio-photo-use = Verwenden
studio-photo-open-title = Bild deiner Unterschrift auswählen
studio-manage-title = Deine Unterschriften
studio-manage-empty = Noch keine Unterschriften
studio-manage-delete = Löschen

## Network: the top bar's indicator, its password dialog, and the Settings pane

settings-pane-network = Netzwerk
settings-network-reading = Netzwerk wird gelesen …
settings-network-unavailable = NetworkManager läuft nicht
settings-network-unavailable-detail = Otto zeigt und ändert das Netzwerk über NetworkManager. Starte ihn oder nutze die Werkzeuge deines Netzwerkdienstes.
settings-network-wifi = WLAN
settings-network-wifi-hard-blocked = Mit dem Funkschalter am Computer ausgeschaltet
settings-network-wifi-soft-blocked = Durch den Flugmodus ausgeschaltet. WLAN einschalten beendet ihn.
settings-network-current = Netzwerk
settings-network-not-connected = Nicht verbunden
settings-show-network = Netzwerkstatus in der oberen Leiste anzeigen
settings-show-sound = Ton in der oberen Leiste anzeigen
settings-group-network-status = Status
settings-group-network-known = Bekannte Netzwerke
settings-network-kind-wifi = WLAN
settings-network-kind-ethernet = Ethernet
settings-network-kind-vpn = VPN
settings-network-state-connected = Verbunden
settings-network-state-connecting = Verbinden …
settings-network-state-disconnecting = Trennen …
settings-network-state-disconnected = Nicht verbunden
settings-network-state-unplugged = Kabel nicht angeschlossen
settings-network-state-off = Aus
settings-network-state-failed = Verbindung nicht hergestellt
settings-network-ipv4 = IPv4-Adresse
settings-network-router = Router
settings-network-dns = DNS-Server
settings-network-ipv6 = IPv6-Adresse
settings-network-hardware-address = Hardwareadresse
settings-network-limited = Verbunden, aber das Internet ist nicht erreichbar. Vielleicht wartet eine Anmeldeseite im Browser.
settings-network-known-none = Keine gesicherten Netzwerke
settings-network-known-detail = Automatisch verbinden
settings-network-known-in-use = In Verwendung · Automatisch verbinden
settings-network-forget = Ignorieren
settings-group-network-connection = Verbindung
settings-network-signal = Signal
settings-network-signal-weak = Schwach
settings-network-signal-fair = Mittel
settings-network-signal-good = Gut
settings-network-signal-excellent = Ausgezeichnet
settings-network-band = Band
settings-network-band-value = { $band }, Kanal { $channel }
settings-network-link-rate = Übertragungsrate
settings-network-security = Sicherheit
settings-network-security-open = Keine
settings-network-security-wpa2 = WPA2 Personal
settings-network-security-wpa3 = WPA3 Personal
settings-network-security-enterprise = WPA Enterprise
settings-network-bssid = Zugangspunkt
settings-group-network-tcpip = TCP/IP — { $name }
settings-group-network-options = Optionen — { $name }
settings-network-mac-wifi = Private WLAN-Adresse
settings-network-mac-wired = Private Adresse
settings-network-mac-off = Aus
settings-network-mac-stable = Fest für dieses Netzwerk
settings-network-mac-random = Wechselt mit der Zeit
settings-network-mac-unset = Standard
settings-network-mac-preserve = Wie das Gerät sie hat
settings-network-mac-detail = Gilt ab der nächsten Verbindung
settings-network-metered = Getaktete Verbindung
settings-network-metered-detail = Apps, die darauf achten, halten große Downloads zurück
settings-network-metered-auto = Automatisch
settings-network-metered-on = Ein
settings-network-metered-off = Aus
settings-network-metered-now = Getaktet
settings-network-metered-yes = Ja
settings-network-metered-guessed = Ja (vermutet)
settings-network-password = Passwort
settings-network-password-show = Zeigen…
settings-network-password-detail = Ansehen oder mit einem QR-Code teilen
settings-network-password-reading = Passwort wird gelesen…
settings-network-password-not-stored = Das Passwort ist nicht mit diesem Netzwerk gespeichert und kann nicht gezeigt werden
settings-network-password-enterprise = Dieses Netzwerk meldet sich mit einem Konto an, es gibt kein Passwort zum Teilen
settings-network-password-denied = Das Passwort dieses Netzwerks darf nicht gelesen werden
settings-network-share-body = Richte die Kamera eines Handys auf den Code, um diesem Netzwerk beizutreten.
settings-network-share-open = Dieses Netzwerk hat kein Passwort. Richte die Kamera eines Handys auf den Code, um beizutreten.
settings-network-share-too-long = Name und Passwort sind zu lang für einen Code.
settings-network-share-done = Fertig
settings-network-settings-for = Einstellungen für
settings-network-configure-ipv4 = IPv4 konfigurieren
settings-network-configure-ipv6 = IPv6 konfigurieren
settings-network-method-dhcp = Automatisch (DHCP)
settings-network-method-auto = Automatisch
settings-network-method-dhcp-only = Automatisch, nur DHCP
settings-network-method-manual = Manuell
settings-network-method-link-local = Nur lokale Verbindung
settings-network-method-shared = Verbindung freigeben
settings-network-method-off = Aus
settings-network-router-v6 = IPv6-Router
settings-network-address-detail-v4 = Mit Präfix, etwa 192.168.1.20/24
settings-network-address-detail-v6 = Mit Präfix, etwa fd00::20/64
settings-group-network-dns = DNS
settings-network-dns-auto = Automatisches DNS
settings-network-dns-auto-detail = Auch die Server des Netzwerks fragen
settings-network-dns-detail = Werden zuerst gefragt. Mehrere durch Kommas trennen.
settings-network-dns-search = Suchdomains
settings-network-dns-search-detail = An Namen ohne Punkt angehängt. ~domain leitet nur weiter.
settings-network-dns-in-use = Verwendete Server
settings-network-changes = Änderungen
settings-network-revert = Zurücksetzen
settings-network-apply = Anwenden
settings-network-unsaved = Noch nicht angewendet
settings-network-applying = Wird angewendet …
settings-network-apply-failed = NetworkManager hat die Änderung abgelehnt: { $reason }
settings-network-error-no-address = { $family } ist auf „Manuell“ gestellt, hat aber keine Adresse.
settings-network-error-bad-address = { $family }: „{ $value }“ ist keine Adresse mit Präfix.
settings-network-error-bad-router = { $family }: „{ $value }“ ist keine Router-Adresse.
settings-network-error-address-v4 = Eine IPv4-Adresse ist noch nicht vollständig.
settings-network-error-address-v6 = Eine IPv6-Adresse ist noch nicht vollständig.
settings-network-error-bad-dns = „{ $value }“ ist keine DNS-Server-Adresse.
settings-network-error-bad-domain = „{ $value }“ ist kein Domainname.
settings-network-ethernet-no-profile = Noch keine kabelgebundene Verbindung gesichert. Mit angeschlossenem Kabel legt NetworkManager eine an.
settings-group-network-vpn = VPN
settings-network-vpn-none = Keine VPN-Verbindungen
settings-network-vpn-add = VPN hinzufügen
settings-network-vpn-add-detail = Eine WireGuard-.conf- oder OpenVPN-.ovpn-Datei
settings-network-vpn-import = Importieren …
settings-network-vpn-import-title = VPN importieren
settings-network-vpn-import-filter = VPN-Konfigurationen
settings-network-vpn-import-unknown = Nur WireGuard-.conf- und OpenVPN-.ovpn-Dateien lassen sich importieren
settings-network-vpn-import-failed = Nicht importiert: { $reason }
settings-network-vpn-import-no-nmcli = Nicht importiert: nmcli ist nicht installiert
bar-network-wifi = WLAN
bar-network-wifi-hard-blocked = WLAN — mit dem Funkschalter ausgeschaltet
bar-network-wifi-soft-blocked = Durch den Flugmodus ausgeschaltet
bar-network-connecting = { $name } — verbinden …
bar-network-secured = Gesichert
bar-network-joining = Verbinden…
bar-network-join-failed = Verbinden fehlgeschlagen
bar-network-none-found = Keine Netzwerke gefunden
bar-network-other = Andere Netzwerke
bar-network-ethernet-connected = Ethernet — verbunden
bar-network-ethernet-connecting = Ethernet — verbinden …
bar-network-ethernet-unplugged = Ethernet — Kabel nicht angeschlossen
bar-network-ethernet-disconnected = Ethernet — nicht verbunden
bar-network-disconnect = Von „{ $name }“ trennen
bar-network-settings = Netzwerkeinstellungen …
bar-network-join-other = Mit anderem Netzwerk verbinden …
bar-network-ethernet-connected-speed = Ethernet — verbunden, { $speed }
bar-network-channel = Kanal { $channel }

## Top bar — sound
##
## The speaker in the top bar and the menu under it.

# Captions over the menu's groups: where sound plays, where it is recorded
# from, and the apps playing.
bar-sound-output = Ausgabe
bar-sound-input = Eingabe
bar-sound-apps = Apps
# Screen-reader names of the sliders. $app is an app's name, e.g. Firefox.
bar-sound-output-volume = Ausgabelautstärke
bar-sound-input-volume = Eingabelautstärke
bar-sound-app-volume = Lautstärke von { $app }
# Screen-reader names of the round mute buttons beside the sliders.
bar-sound-mute-output = Ausgabe stummschalten
bar-sound-mute-input = Eingabe stummschalten
bar-sound-mute-app = { $app } stummschalten
bar-sound-app-output-default = Standard
bar-sound-app-follow-default = Dem Standard folgen
bar-sound-app-output = Ausgabe für { $app }
# Beside each output and input, in the shortcut column: what kind of device
# it is. Virtual is one made in software, such as a mix or an effect.
bar-sound-kind-bluetooth = Bluetooth
bar-sound-kind-usb = USB
bar-sound-kind-hdmi = HDMI
bar-sound-kind-virtual = Virtuell
bar-sound-kind-built-in = Integriert
bar-sound-kind-airplay = AirPlay
# The menu's last row, which opens the Mixer app.
bar-sound-open-mixer = Mixer öffnen …
bar-sound-recording = Aufnahme
bar-sound-recording-stop-dictation = Diktat beenden
bar-sound-recording-dictation-settings = Diktateinstellungen …
# What a screen reader calls the indicator. $percent is a whole number and
# $device the output's name.
bar-sound-label = Ton, { $percent } %, { $device }
bar-sound-label-muted = Ton stumm, { $device }
bar-sound-label-none = Ton, keine Ausgabe
bar-sound-label-recording = Mikrofon wird verwendet von { $apps }
bar-join-title = Mit „{ $name }“ verbinden
bar-join-body = Gib das Passwort für dieses WLAN ein.
bar-join-body-wep = Gib den WEP-Schlüssel für dieses WLAN ein.
bar-join-body-retry = Das Passwort wurde nicht akzeptiert. Gib es erneut ein.
bar-join-hidden-title = Mit verborgenem Netzwerk verbinden
bar-join-hidden-body = Gib den Namen des Netzwerks und seine Sicherheit an.
bar-join-name = Netzwerkname
bar-join-password = Passwort
bar-join-show-password = Passwort einblenden
bar-join-security-none = Keine
bar-join-cancel = Abbrechen
bar-join-join = Verbinden
bar-network-label-disconnected = Netzwerk: nicht verbunden
bar-network-label-off = Netzwerk: WLAN aus
bar-network-label-hard-blocked = Netzwerk: WLAN mit dem Funkschalter ausgeschaltet
bar-network-label-connecting = Netzwerk: verbinden
bar-network-label-wired = Netzwerk: kabelgebunden, verbunden
bar-network-label-wifi = WLAN: verbunden mit { $name }, Signal { $signal }
bar-network-label-limited = { $state }, kein Internet
bar-network-signal-weak = schwach
bar-network-signal-fair = mittel
bar-network-signal-good = gut
bar-network-signal-excellent = ausgezeichnet
schema-topbar-show-network-label = Netzwerkstatus anzeigen
schema-topbar-show-network-description = Die WLAN- und Kabelanzeige in der oberen Leiste, mit einem Menü zum Verbinden. Erscheint, wo NetworkManager läuft.
schema-topbar-show-sound-label = Ton anzeigen
schema-topbar-show-sound-description = Der Lautsprecher in der oberen Leiste, mit einem Menü für Lautstärke, Aus- und Eingabe und die Apps, die gerade abspielen. Erscheint, wo PipeWire läuft.
schema-topbar-show-notifications-label = Mitteilungen anzeigen
schema-topbar-show-notifications-description = Eine Glocke in der oberen Leiste, mit einem Menü für Nicht stören und die Mitteilungseinstellungen.
schema-notifications-do-not-disturb-label = Nicht stören
schema-notifications-do-not-disturb-description = Neue Mitteilungen landen in ihrem Stapel, ohne sich zu öffnen – außer dringende.

## otto-mixer: the PipeWire graph as a patchbay (Graph), and the sound
## server's rate and buffer size (Engine). A card is about 220 px wide; the
## toolbar and the banner share one line with their buttons.

audio-title = Mixer
audio-window-title = Otto-Mixer — { $pane }
audio-pane-graph = Graph
audio-pane-engine = Engine
audio-no-server-title = Der Soundserver läuft nicht
audio-no-server-body = Mixer verbindet sich, sobald PipeWire startet.
audio-no-server-start = PipeWire starten
audio-graph-empty = Mit diesen Filtern gibt es nichts anzuzeigen
audio-filter-audio = Audio
audio-filter-midi = MIDI
audio-filter-video = Video
# Zooms the canvas so every card is in view.
audio-fit = Einpassen
# The toolbar's key to the wires: solid ones are kept by the audio service.
audio-legend-saved = Gespeichert
audio-legend-unsaved = Ungespeichert
# Headings over the canvas's default columns.
audio-column-sources = Quellen
audio-column-between = Effekte und virtuelle Geräte
audio-column-destinations = Ziele
audio-column-midi-video = MIDI und Video
# The title bar's readout of the engine, e.g. "48 kHz · 256 · 5.3 ms".
audio-readout = { $rate } · { $frames } · { $ms } ms
# Saves every link on the canvas so the audio service puts them back.
audio-save-routing = Routing speichern
# On the selected wire.
audio-save-link = Link speichern
audio-forget-link = Vergessen
audio-remove-link = Entfernen
audio-service-down = Gespeicherte Links bleiben nicht erhalten, solange der Audiodienst aus ist.
audio-service-start = Dienst starten
# The sidebar's foot: whether the audio service is keeping saved links.
audio-service-on = Der Audiodienst läuft
audio-service-off = Der Audiodienst ist aus
# What a card stands for, under its name.
audio-role-playing = Spielt Ton ab
audio-role-recording = Nimmt auf
audio-role-output-device = Ausgabegerät
audio-role-input-device = Eingabegerät
audio-role-virtual-output = Virtuelle Ausgabe
audio-role-virtual-input = Virtuelle Eingabe
audio-role-airplay = AirPlay-Lautsprecher
audio-role-duplex = Ein- und Ausgabe
audio-role-midi = MIDI
audio-role-video = Video
audio-role-other = Andere
# A folded row with more channels than fit, e.g. "8 channels".
audio-channels = { $count } Kanäle
# A sink's monitor ports folded into one row, e.g. "Monitor FL FR".
audio-monitor = Monitor { $channels }
audio-state-running = Läuft
audio-state-idle = Inaktiv
audio-state-suspended = Angehalten
audio-state-error = Fehler
audio-state-creating = Startet
audio-detail-app = App
audio-detail-class = Medienklasse
audio-detail-state = Status
# How saved links name this node across plugs and restarts.
audio-detail-identity = Gespeichert als
# Over the details panel's name.
audio-detail-selected = Auswahl
audio-detail-format = Format
audio-detail-latency = Latenz
audio-detail-delay = Verzögerung
# A channel count in the format, e.g. "F32 · 48 kHz · 2 ch".
audio-detail-channels = { $count ->
    [one] { $count } Kanal
   *[other] { $count } Kanäle
}
audio-detail-links = Links
audio-detail-no-links = Keine Links
# A connection the audio service keeps.
audio-detail-saved = Gespeichert
# Saves one connection, from the details panel.
audio-save = Speichern
# Connections past the ones listed, e.g. "3 more".
audio-detail-more-links = { $count ->
    [one] { $count } weiterer
   *[other] { $count } weitere
}
# The node's raw PipeWire properties, folded away, e.g. "Properties (42)".
audio-detail-properties-count = Eigenschaften ({ $count })
audio-engine-title = Engine
audio-engine-rate = Abtastrate
audio-engine-rate-auto = { $rate }, von der Engine gewählt
audio-engine-rate-forced = { $rate }, hier festgelegt
# Lets the engine pick the value itself.
audio-engine-auto = Auto
# A sample rate, e.g. "48 kHz" or "44.1 kHz".
audio-khz = { $value } kHz
audio-engine-quantum = Puffergröße
# Under the buffer tiles, e.g. "Default 1024, from 32 to 2048 frames".
audio-engine-quantum-range-short = Standard { $default }, von { $min } bis { $max } Frames
audio-engine-intro = Wie oft der Soundserver läuft und wie viel Ton er jedes Mal verarbeitet.
audio-engine-latency-now = Aktuelle Latenz
# e.g. "256 frames at 48000 Hz"
audio-engine-frames-at = { $frames } Frames bei { $rate } Hz
# A value forced in this app rather than left to the engine.
audio-engine-set-here = Hier festgelegt
audio-engine-rate-note = Streams mit anderen Raten werden umgerechnet.
# Milliseconds, alone after a large number, and with one.
audio-ms = ms
audio-ms-value = { $ms } ms
# A rate in a tight control, e.g. "48k" or "44.1k".
audio-khz-short = { $value }k
audio-engine-reset = Zurücksetzen
audio-engine-note = Änderungen gelten sofort. Der Audiodienst stellt sie wieder her, wenn der Soundserver neu startet.
audio-pane-devices = Geräte
audio-devices-title = Geräte
audio-devices-intro = Änderungen gelten sofort, und der Soundserver merkt sie sich.
audio-devices-empty = Keine Audiogeräte
# Row labels on a device's card.
audio-devices-profile = Profil
audio-devices-codec = Codec
audio-devices-output-port = Ausgabeport
audio-devices-input-port = Eingabeport
# Where the device's volume is set: on its own hardware mixer, or in software.
audio-devices-volume = Lautstärkeregelung
audio-devices-volume-hardware = Hardware
audio-devices-volume-software = Software
# When output and input differ, e.g. "Output: Hardware · Input: Software".
audio-devices-volume-output = Ausgabe: { $control }
audio-devices-volume-input = Eingabe: { $control }
# A port with nothing plugged in, e.g. "Headphones (unplugged)".
audio-devices-unplugged = { $port } (nicht eingesteckt)
# Under a Bluetooth device's codecs.
audio-devices-codec-note = Ein Codecwechsel unterbricht den Ton kurz.
# Beside a device's name: the channels it records and plays now, e.g. "2 in · 2 out".
audio-devices-inputs = { $count ->
    [one] { $count } Eingang
   *[other] { $count } Eingänge
}
audio-devices-outputs = { $count ->
    [one] { $count } Ausgang
   *[other] { $count } Ausgänge
}
# Beside a device's name when its profile is Off.
audio-devices-off = Aus
# What a device is, under its name.
audio-devices-kind-bluetooth = Bluetooth-Gerät
audio-devices-kind-bluetooth-headphones = Bluetooth-Kopfhörer
audio-devices-kind-bluetooth-headset = Bluetooth-Headset
audio-devices-kind-bluetooth-speaker = Bluetooth-Lautsprecher
audio-devices-kind-usb = USB-Audio
audio-devices-kind-built-in = Integriertes Audio
audio-devices-kind-other = Soundkarte

# The AirPlay speakers card under the device cards: a switch that has the
# audio service look for AirPlay speakers on the network.
audio-airplay-title = AirPlay-Lautsprecher
audio-airplay-intro = Wiedergabe auf AirPlay-Lautsprechern und -Receivern im Netzwerk.
audio-airplay-service-down = AirPlay-Lautsprecher erscheinen nur, solange der Audiodienst läuft.
# { $package } is a package name, such as pipewire-zeroconf.
audio-airplay-missing-module = AirPlay braucht { $package }, das nicht installiert ist.
# The command is typed as is; keep it untranslated.
audio-airplay-missing-avahi = AirPlay braucht Avahi, um Lautsprecher zu finden. Einschalten mit: systemctl enable --now avahi-daemon
audio-airplay-searching = Suche nach Lautsprechern im Netzwerk…
# Beside a speaker that's playing now; the others say audio-airplay-tag.
audio-airplay-playing = Spielt
audio-airplay-tag = AirPlay
audio-airplay-delay = AirPlay-Lautsprecher spielen etwa 2 Sekunden verzögert und bleiben daher nicht synchron mit Videos.
# The value of the Delay fact in the Graph's details panel.
audio-airplay-delay-short = Etwa 2 s, über das Netzwerk

## otto-mixer — Virtual devices: outputs, inputs and loopbacks the audio
## service makes. The cards are about 260 px wide; the form's labels sit in a
## column of about 78 px.

audio-pane-virtual = Virtuelle Geräte
audio-virtual-title = Virtuelle Geräte
audio-virtual-intro = Ausgaben, Eingaben und Loopbacks, die der Audiodienst anlegt. Apps sehen sie wie jedes andere Gerät.
audio-virtual-service-down = Virtuelle Geräte gibt es nur, solange der Audiodienst läuft.
audio-virtual-new-heading = Neues virtuelles Gerät
audio-virtual-name = Name
# Greyed out in the empty name field.
audio-virtual-name-placeholder = Stream-Mix, Anrufeingang …
audio-virtual-kind = Art
audio-virtual-channels = Kanäle
audio-virtual-add = Hinzufügen
audio-virtual-kind-output = Ausgabe
audio-virtual-kind-input = Eingabe
# Plays what reaches its input straight out of its output.
audio-virtual-kind-loopback = Loopback
audio-virtual-about-output = Apps spielen hinein wie in einen Lautsprecher. Was sie spielen, kommt aus seinem Monitor, damit eine andere App es aufnehmen kann.
audio-virtual-about-input = Apps nehmen davon auf wie von einem Mikrofon. Im Graph lässt sich alles damit verbinden.
audio-virtual-about-loopback = Leitet seinen Eingang direkt an seinen Ausgang. Es startet unverbunden: Beide Seiten werden im Graph verbunden.
# Channel layouts. 5.1 and 7.1 are surround layouts; keep the numbers.
audio-virtual-mono = Mono
audio-virtual-stereo = Stereo
audio-virtual-quad = Quad
audio-virtual-surround-51 = 5.1
audio-virtual-surround-71 = 7.1
audio-virtual-made-heading = Geräte
audio-virtual-none = Noch keine virtuellen Geräte
# Under a device's name, e.g. "Output · Stereo".
audio-virtual-card-kind = { $kind } · { $channels }
# The service runs but the device has not appeared yet.
audio-virtual-state-waiting = Wird angelegt
audio-virtual-state-no-service = Wird angelegt, wenn der Audiodienst startet
audio-virtual-rename = Umbenennen
audio-virtual-remove = Entfernen
audio-virtual-save-name = Speichern
audio-virtual-cancel = Abbrechen
# Example devices the offscreen preview shows when none are saved.
audio-virtual-sample-output = Stream-Mix
audio-virtual-sample-input = Anrufeingang
audio-virtual-sample-loopback = Mikrofon-Monitor

# The Graph section's view switch, in its toolbar: cards and wires, a grid
# of sources against destinations, or one row per path the sound takes.
audio-view-patchbay = Patchbay
audio-view-matrix = Matrix
audio-view-lanes = Bahnen
# The matrix's top-left corner: rows are where sound comes from, columns
# where it goes.
audio-matrix-corner = Von ↓ · Nach →
# Over the Lanes view, which shows links but does not make them.
audio-lanes-note = Jede Bahn folgt dem Ton von seinem Anfang bis zu seinem Ende. Verbunden wird in der Patchbay oder der Matrix.
audio-lanes-empty = Mit diesen Filtern ist nichts verbunden
## otto-mixer — Effects: equalisers, limiters, compressors and noise
## suppression the audio service hosts, each sitting on a device. The list
## beside the editor is about 230 px wide; band cards are about 130 px wide.

audio-pane-effects = Effekte
audio-effects-service-down = Effekte gibt es nur, solange der Audiodienst läuft.
# List headings, shown in small capitals.
audio-effects-outputs = Ausgabeeffekte
audio-effects-inputs = Eingabeeffekte
audio-effects-none = Noch keine
audio-effects-new = Neuer Effekt
# Under an effect's name in the list, e.g. "Equaliser · Headphones".
audio-effects-caption = { $kind } · { $place }
# The list caption of an effect that is switched off.
audio-effects-caption-off = { $caption } · Aus
# Where an effect that sits on another effect is, e.g. "after Headphone EQ".
audio-effects-after = nach { $name }
audio-effects-kind-equaliser = Equalizer
audio-effects-kind-limiter = Limiter
audio-effects-kind-compressor = Kompressor
audio-effects-kind-noise = Rauschunterdrückung
audio-effects-about-equaliser = Formt den Klang mit bis zu zehn Bändern oder einem Kopfhörerprofil von AutoEQ.
audio-effects-about-limiter = Hält Spitzen unter einer Obergrenze, damit nichts lauter wird, als du es einstellst.
audio-effects-about-compressor = Gleicht laute und leise Passagen aus, für gleichmäßiges Hören.
audio-effects-about-noise = Entfernt Hintergrundgeräusche aus einer Stimme. Für Mikrofone.
audio-effects-kind-voice = Sprachbereinigung
audio-effects-about-voice = Entfernt, was die Lautsprecher abspielen, damit andere sich nicht selbst hören, und nach Wahl gleichmäßiges Rauschen, Tastaturklicks, Brummen und schwankende Lautstärke. Für Mikrofone.
audio-effects-kind-speaker = Lautsprecherkorrektur
audio-effects-about-speaker = Stimmt Lautsprecher mit einer Impulsantwort-Datei ab, wie das Lautsprecher-Tuning eines Laptopherstellers. Kann vorher die Tiefen beschneiden.
# A kind whose plugin is missing, in the new effect form. $package is a
# distribution package name; keep it as it is.
audio-effects-missing = Benötigt { $package }, das nicht installiert ist
# Over an effect whose plugin is missing.
audio-effects-missing-made = Dieser Effekt benötigt { $package }, das nicht installiert ist. Der Audiodienst kann ihn daher nicht anlegen.
audio-effects-new-heading = Neuer Effekt
# Whether the effect is for what plays (output) or what is recorded (input).
audio-effects-side = Für
audio-effects-side-output = Ausgabe
audio-effects-side-input = Eingabe
# The device the new effect sits on.
audio-effects-device = Gerät
audio-effects-no-device = Kein Gerät
audio-effects-add = Effekt hinzufügen
audio-effects-cancel = Abbrechen
# Beside the switch that turns the effect on and off.
audio-effects-on = An
audio-effects-remove = Entfernen
audio-effects-import = Importieren
# The equaliser's preset pop-up, showing the preset last applied.
audio-effects-preset-custom = Eigene
audio-effects-preset-flat = Linear
audio-effects-preset-import = AutoEQ-Datei importieren…
# A preset imported from an AutoEQ file named after the headphones.
audio-effects-preset-autoeq = { $name } (AutoEQ)
audio-effects-import-title = AutoEQ-Profil importieren
# File dialog filters.
audio-effects-import-filter = AutoEQ-Profile (ParametricEQ.txt)
audio-effects-import-all = Alle Dateien
audio-effects-imported =
    { $count ->
        [one] Ein Band
       *[other] { $count } Bänder
    } importiert.
audio-effects-imported-skipped =
    { $count ->
        [one] Ein Band
       *[other] { $count } Bänder
    } importiert; { $skipped ->
        [one] ein Filter wurde
       *[other] { $skipped } Filter wurden
    } ausgelassen.
audio-effects-import-failed = Diese Datei ist kein AutoEQ-ParametricEQ-Profil.
audio-effects-import-unreadable = Diese Datei konnte nicht gelesen werden.
# The first step of the chain line when nothing plays through the effect.
audio-effects-chain-no-apps = Keine Apps
# Heading of the frequency response curve, in small capitals.
audio-effects-response = Frequenzgang
# The gain applied before the bands.
audio-effects-preamp = Vorverstärkung
audio-effects-band = Band { $number }
audio-effects-band-low-shelf = Low-Shelf
audio-effects-band-peak = Peak
audio-effects-band-high-shelf = High-Shelf
audio-effects-band-low-pass = Tiefpass
audio-effects-band-high-pass = Hochpass
# Band card rows: frequency, gain and Q (the band's width). Keep them short.
audio-effects-freq = Freq.
audio-effects-gain = Gain
audio-effects-q = Q
audio-effects-add-band = Band hinzufügen
audio-effects-hint = Einen Punkt auf der Kurve ziehen, um ein Band zu verschieben; darüber scrollen, um seine Breite zu ändern. Einen Wert seitwärts ziehen, um ihn zu ändern. Jede Änderung ist sofort zu hören.
# Units. $value is already formatted, with its sign.
audio-effects-db = { $value } dB
audio-effects-hz = { $value } Hz
audio-effects-khz = { $value } kHz
audio-effects-seconds = { $value } s
# A compression ratio, e.g. "4.0:1".
audio-effects-ratio = { $value }:1
audio-effects-percent = { $value } %
audio-effects-param-input-gain = Eingangs-Gain
audio-effects-param-limit = Obergrenze
audio-effects-param-release = Release
audio-effects-param-threshold = Threshold
audio-effects-param-ratio = Ratio
audio-effects-param-attack = Attack
audio-effects-param-knee = Knee
audio-effects-param-makeup = Make-up-Gain
# How sure noise suppression must be that it hears a voice before it lets
# sound through.
audio-effects-param-voice-threshold = Stimmschwelle
# How long sound keeps going through after the voice stops.
audio-effects-param-grace = Hold
audio-effects-param-strength = Stärke
audio-effects-param-rumble = Brummen entfernen
audio-effects-param-auto-gain = Lautstärke angleichen
audio-effects-param-clicks = Tastaturklicks
audio-effects-level-in = Mikrofon
audio-effects-level-out = Bereinigt
audio-effects-listen = Anhören
audio-effects-listen-hint = Kopfhörer nutzen, sonst hört sich das Mikro selbst
# Noise suppression's Cleaned row: whether it lets the mic through.
audio-effects-gate-open = Mikro offen
audio-effects-gate-closed = Stumm
# Tips under the noise suppression and voice cleanup controls.
audio-effects-hint-strength = Senke sie, um etwas Raumklang zurückzuholen, wenn deine Stimme zu bearbeitet klingt.
audio-effects-hint-threshold = Wie sicher es sein muss, dass du sprichst, bevor das Mikro aufgeht. Sei still und erhöhe sie, bis bei Bereinigt Stumm steht; senke sie, wenn deine ersten Worte abgeschnitten werden.
audio-effects-hint-grace = Wie lange das Mikro offen bleibt, nachdem du aufhörst. Erhöhe es, wenn Wortenden abgeschnitten werden.
audio-effects-hint-cleaned = Der graue Teil ist der entfernte Ton.
# Example effects the offscreen preview shows when none are saved.
audio-effects-sample-eq = Kopfhörer-EQ
audio-effects-sample-mic = Mikrofon-Entrauschung
audio-effects-sample-preset = WH-1000XM5 (AutoEQ)
# Speaker correction: the impulse response file it plays through, and
# Choose File… to pick one.
audio-effects-impulse = Impulsantwort
audio-effects-impulse-none = Noch keine, der Ton bleibt unverändert
audio-effects-choose-file = Datei wählen…
audio-effects-impulse-title = Impulsantwort auswählen
# File dialog filter.
audio-effects-impulse-filter = Impulsantworten (.irs, .wav, .flac)
audio-effects-impulse-failed = Diese Impulsantwort konnte nicht kopiert werden.
# $file is the impulse response's file name.
audio-effects-impulse-gone = { $file } fehlt in Ottos Datenordner, daher kann der Audiodienst diesen Effekt nicht anlegen. Wähle die Datei erneut.
# A switch and a frequency slider: sound below the frequency is cut.
audio-effects-param-highpass = Tiefen kappen unter
audio-effects-param-output-gain = Ausgangs-Gain
# Importing an EasyEffects output preset into a speaker correction.
audio-effects-import-easyeffects = EasyEffects-Preset importieren…
audio-effects-easyeffects-title = EasyEffects-Preset importieren
# File dialog filter.
audio-effects-easyeffects-filter = EasyEffects-Presets (.json)
audio-effects-easyeffects-failed = Diese Datei ist kein EasyEffects-Ausgabe-Preset mit Convolver.
# $file is the impulse response the preset names.
audio-effects-easyeffects-find-kernel = Die Impulsantwort des Presets, { $file }, liegt nicht daneben. Wähle sie aus, um den Import abzuschließen.
audio-effects-easyeffects-stopped = Import abgebrochen: Das Preset braucht seine Impulsantwort.
audio-effects-easyeffects-imported = Preset mit { $file } importiert.
audio-effects-easyeffects-imported-limiter = Preset mit { $file } importiert und einen Limiter dahinter gesetzt.
# $imported is one of the two lines above; $skipped lists the preset's
# effects this one doesn't do, from the names below.
audio-effects-easyeffects-skipped = { $imported } Übersprungen: { $skipped }.
audio-effects-ee-bass-enhancer = Bass-Enhancer
audio-effects-ee-multiband-compressor = Multiband-Kompressor
audio-effects-ee-stereo-tools = Stereowerkzeuge
audio-effects-ee-limiter = Limiter
audio-effects-ee-filter = Filter

audio-pane-mixer = Mixer
audio-pane-status = Status
audio-sidebar-advanced = Erweitert
audio-status-line-on = Audiodienst an
audio-status-line-off = Audiodienst aus
audio-status-short-device-missing = { $device } ist nicht verbunden
audio-status-short-no-output = { $app } hat keine Ausgabe
audio-status-short-dropouts = Aussetzer auf { $device }
audio-status-short-clipping = { $name } übersteuert
audio-status-line-more = { $first } +{ $count }
audio-kind-hdmi = HDMI
audio-kind-virtual = Virtuell
audio-mixer-title = Mixer
audio-mixer-intro = Wo Ton läuft, wie laut, und welche Apps ihn nutzen.
audio-mixer-service-down = App-Regeln und leisere Apps bei Anrufen funktionieren nur, solange der Audiodienst läuft.
audio-mixer-outputs = Ausgaben
audio-mixer-apps = Apps, die gerade spielen
audio-mixer-inputs = Eingaben
audio-mixer-calls-heading = Bei Anrufen
audio-mixer-no-tuning = Keine Abstimmung
audio-mixer-tuning-off = { $name } (aus)
audio-mixer-used-by = Genutzt von { $apps }
audio-mixer-not-used = Keine App nimmt davon auf
audio-mixer-no-outputs = Keine Ausgaben gefunden
audio-mixer-no-inputs = Keine Eingaben gefunden
audio-mixer-nothing-playing = Gerade spielt nichts.
audio-mixer-follow-default = Dem Standard folgen
audio-mixer-default-output = Standard ({ $name })
audio-mixer-always-here = { $app } immer hier abspielen
audio-mixer-calls-lower = Wenn eine App das Mikrofon nutzt, andere Apps leiser stellen auf
audio-status-title = Status
audio-effects-not-in-use = Nicht in Gebrauch
audio-devices-details = Profil, Codec und Anschlüsse
audio-devices-sound = Klang
audio-devices-sound-intro = Wie diese Ausgabe klingt, für jede App, die darauf spielt.
audio-devices-tuning = Abstimmung
audio-devices-compare = Vergleichen
audio-devices-loudness = Lautheit
audio-devices-protect = Vor Übersteuern schützen
audio-devices-tuning-none = Keine
audio-devices-tuning-edit = Bearbeiten…
audio-devices-tuning-new = Neuer Equalizer
audio-devices-tuning-new-name = { $device } EQ
audio-devices-compare-off = Aus
audio-devices-compare-on = Abgestimmt
audio-devices-bt-title = Bester Klang oder Mikrofon
audio-devices-bt-about = Über Bluetooth spielen Kopfhörer ihren besten Klang nur, solange ihr Mikrofon aus ist. Das Headset-Profil schaltet das Mikrofon ein, aber der Klang sinkt auf Telefonqualität.
audio-devices-bt-best = Bester Klang
audio-devices-bt-headset = Headset mit Mikrofon
audio-devices-bt-switch = Zum Headset wechseln, wenn ein Anruf das Mikrofon braucht, und danach zurück
audio-status-intro = Was deine Aufmerksamkeit braucht, und wohin der Ton gerade geht.
audio-status-worth-a-look = Einen Blick wert
audio-status-nothing = Gerade braucht nichts deine Aufmerksamkeit.
audio-status-playing = Läuft gerade
audio-status-facts = Fakten
audio-status-service-off = Der Audiodienst ist aus, daher werden Regeln, Effekte und gespeicherte Verbindungen nicht gehalten.
audio-status-rule-missing = { $app } soll auf { $device } spielen, das nicht verbunden ist.
audio-status-stream-missing = { $app } wurde an ein Gerät geschickt, das nicht verbunden ist.
audio-status-dropouts =
    { $count ->
        [one] 1 Aussetzer auf { $device } in den letzten 10 Minuten.
       *[other] { $count } Aussetzer auf { $device } in den letzten 10 Minuten.
    }
audio-status-raise-buffer = { $frames } Frames nutzen
audio-status-boost = { $name } hebt um bis zu { $db } dB an, laute Stellen können übersteuern.
audio-status-lower-preamp = Vorverstärkung um { $db } dB senken
audio-status-not-playing-anywhere = Noch nicht verbunden
audio-status-fact-dropouts = Aussetzer, letzte 10 Minuten
audio-status-dropouts-count = { $count }
audio-status-fact-delay = Verzögerung
audio-status-delay = { $ms } ms ({ $frames } Frames bei { $rate })
audio-status-fact-service = Audiodienst
audio-status-service-is-on = Läuft
audio-status-service-is-off = Aus
audio-status-fact-airplay = AirPlay
audio-status-airplay-off = Aus
audio-status-airplay-no-module = An, aber das AirPlay-Modul von PipeWire ist nicht installiert
audio-status-airplay-no-avahi = An, aber Avahi läuft nicht
audio-status-airplay-found =
    { $count ->
        [0] An, sucht nach Lautsprechern
        [one] An, 1 Lautsprecher gefunden
       *[other] An, { $count } Lautsprecher gefunden
    }
audio-virtual-recording-mix = Aufnahme-Mix
audio-virtual-recording-mix-add = Mix für Aufnahme
audio-virtual-hears-none = Hört noch nichts. Apps erscheinen hier, während sie spielen.
audio-engine-low-latency = Niedrige Latenz


## Sleep, hibernate, restart and shut down

settings-sleep = Schlafmodus
settings-sleep-detail = Gilt im Leerlauf, für den Deckel, die Einschalttaste und die Menüpunkte „Schlafen“
settings-sleep-detail-hibernate = Gilt im Leerlauf, für den Deckel, die Einschalttaste und die Menüpunkte „Schlafen“. Nach { $duration } Schlaf folgt der Tiefschlaf
settings-sleep-detail-hibernate-unknown = Gilt im Leerlauf, für den Deckel, die Einschalttaste und die Menüpunkte „Schlafen“. Nach einer vom System festgelegten Zeit folgt der Tiefschlaf
settings-sleep-detail-no-hibernate = Dieser Computer kann nicht in den Tiefschlaf, daher geht er in den Ruhezustand
settings-group-plugged-in = Am Netzteil
settings-group-on-battery = Im Akkubetrieb
settings-group-sleep = Schlafen
settings-screen-off-after = Bildschirm ausschalten nach
settings-sleep-after = Schlafen nach
settings-hibernate-after = Tiefschlaf nach
settings-choice-sleep-suspend = Ruhezustand
settings-choice-sleep-suspend-then-hibernate = Ruhezustand, dann Tiefschlaf
settings-choice-sleep-hibernate = Tiefschlaf
bar-otto-sleep = Schlafen
bar-otto-hibernate = Tiefschlaf
bar-otto-restart = Neu starten…
bar-otto-shut-down = Ausschalten…
bar-restart-title = Jetzt neu starten?
bar-restart-body = Alles Ungespeicherte in deinen Apps geht verloren.
bar-restart-grant = Neu starten
bar-shutdown-title = Jetzt ausschalten?
bar-shutdown-body = Alles Ungespeicherte in deinen Apps geht verloren.
bar-shutdown-grant = Ausschalten
schema-power-management-sleep-label = Schlafmodus
schema-power-management-sleep-description = Wie der Computer schläft: im Leerlauf, beim Schließen des Deckels, über die Einschalttaste und über die Schlaftasten. Mit gedrückter Cmd-Taste auf einer Schlaftaste geht er in den Tiefschlaf, oder in den Ruhezustand, wenn hier Tiefschlaf gewählt ist.
schema-power-management-hibernate-delay-label = Tiefschlaf nach
schema-power-management-hibernate-delay-description = Wie lange der Computer schläft, bevor er in den Tiefschlaf geht, wenn der Schlafmodus „Ruhezustand, dann Tiefschlaf“ ist.
schema-power-management-ac-lock-label = Sperren nach
schema-power-management-ac-lock-description = Sekunden ohne Eingabe, bevor die Sitzung am Netzteil gesperrt wird. 0 sperrt nie.
schema-power-management-ac-screen-off-label = Bildschirme ausschalten nach
schema-power-management-ac-screen-off-description = Sekunden ohne Eingabe, bevor sich die Bildschirme am Netzteil ausschalten. 0 nie.
schema-power-management-ac-sleep-label = Schlafen nach
schema-power-management-ac-sleep-description = Sekunden ohne Eingabe, bevor der Computer am Netzteil schläft, wie im Schlafmodus eingestellt. 0 nie.
schema-power-management-battery-lock-label = Sperren nach
schema-power-management-battery-lock-description = Sekunden ohne Eingabe, bevor die Sitzung im Akkubetrieb gesperrt wird. 0 sperrt nie.
schema-power-management-battery-screen-off-label = Bildschirme ausschalten nach
schema-power-management-battery-screen-off-description = Sekunden ohne Eingabe, bevor sich die Bildschirme im Akkubetrieb ausschalten. 0 nie.
schema-power-management-battery-sleep-label = Schlafen nach
schema-power-management-battery-sleep-description = Sekunden ohne Eingabe, bevor der Computer im Akkubetrieb schläft, wie im Schlafmodus eingestellt. 0 nie.
greeter-power-hibernate-denied = Tiefschlaf nicht erlaubt
greeter-power-hibernate-failed = Tiefschlaf nicht möglich
lock-power-hibernate-denied = Tiefschlaf nicht erlaubt
lock-power-hibernate-failed = Tiefschlaf nicht möglich: { $error }
