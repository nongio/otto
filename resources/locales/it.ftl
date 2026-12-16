# Otto — Italian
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

common-open = Apri
common-save = Salva
common-cancel = Annulla
common-add = Aggiungi
common-remove = Rimuovi
common-quit = Esci
common-cut = Taglia
common-copy = Copia
common-paste = Incolla
common-rename = Rinomina
common-delete = Elimina
common-replace = Sostituisci
common-move = Sposta


## Dock
##
## The dock's context menus. "Dock" is a product noun and stays untranslated.
## A tick prefixes the label when the setting is on; it is part of the string
## so the tick and the text can be reordered together if a language needs it.

dock-auto-hide = Nascondi automaticamente
dock-auto-hide-on = ✓ Nascondi automaticamente
dock-magnification = Ingrandimento
dock-magnification-on = ✓ Ingrandimento
dock-position-bottom = In basso
dock-position-bottom-on = ✓ In basso
dock-position-left = A sinistra
dock-position-left-on = ✓ A sinistra
dock-position-right = A destra
dock-position-right-on = ✓ A destra

# Shown on an app's icon when the app is not running.
dock-open = Apri
# Pins an application to the dock so it stays after it quits.
dock-keep-in-dock = Mantieni nel Dock
dock-keep-in-dock-on = ✓ Mantieni nel Dock
dock-quit = Esci


## Settings — pane names
##
## The sidebar of the settings application. These are short by necessity: the
## sidebar does not grow to fit them.

settings-pane-general = Generali
settings-pane-appearance = Aspetto
settings-pane-displays = Monitor
settings-pane-dock = Dock
settings-pane-top-bar = Barra superiore
settings-pane-tiling = Affiancamento
settings-pane-keyboard = Tastiera
settings-pane-pointing = Trackpad e mouse
settings-pane-sound = Suono
settings-pane-power = Energia
settings-pane-lock-and-login = Blocco e accesso
settings-pane-search = Ricerca
settings-pane-agents = Agenti
settings-pane-about = Informazioni
settings-sidebar-search = Cerca
settings-sidebar-search-none = Nessuna impostazione corrisponde a «{ $query }»
settings-group-about-machine = Informazioni su questo computer
settings-about-version-line = Versione { $version }
settings-about-computer-name = Nome del computer
settings-about-os = Sistema operativo
settings-about-kernel = Kernel
settings-about-processor = Processore
settings-about-memory = Memoria
settings-about-memory-gb = { $size } GB


## Settings — General

settings-group-appearance = Aspetto
settings-colour-scheme = Schema colori
settings-accent-colour = Accento
settings-rounded-corners = Angoli arrotondati
settings-frosting = Effetto smerigliato
settings-frosting-detail = Il materiale traslucido e sfocato dietro il dock, la barra e i pannelli della scrivania
settings-window-controls = Comandi della finestra
settings-maximize-button = Pulsante Ingrandisci
settings-maximize-button-detail = Mostra il pallino di ingrandimento; un doppio clic sulla barra del titolo ingrandisce comunque
settings-font = Font di sistema
settings-gtk-theme = Tema GTK

settings-group-desktop = Scrivania
settings-background-colour = Colore di sfondo
settings-background-image = Immagine di sfondo
settings-background-image-detail = Scelta tramite il selettore file del portale del desktop
settings-background-layout = Adattamento
settings-background-zoom = Zoom
settings-background-position-x = Posizione orizzontale
settings-background-position-y = Posizione verticale
settings-background-position-detail = Oppure fai clic sulla parte dell'immagine da tenere in vista
settings-desktop-widget = Widget dello sfondo
settings-desktop-widget-needs-ewwii = Serve ewwii, che non è installato
# { $folder } is a path such as ~/.config/otto/widgets/ewwii.
settings-desktop-widget-detail = Disegnato da ewwii. Aggiungi i tuoi widget in { $folder }
# Stands in for the wallpaper thumbnail when the file cannot be decoded.
settings-background-image-unavailable = Impossibile da mostrare
settings-show-desk = Mostra i file sulla scrivania
settings-show-desk-detail = I file della cartella Scrivania, dietro le finestre

settings-group-desk = Scrivania
settings-group-side-canvas = Tela laterale
settings-canvas-show-in-expose = Mostra in Exposé
settings-canvas-show-in-expose-detail = La tela laterale resta a destra di Exposé. Se disattivata, sfuma mentre Exposé è aperto
settings-desk-folder = Cartella
settings-desk-folder-default = La tua cartella Scrivania
settings-desk-choose-folder-title = Scegli una cartella per la scrivania
settings-desk-layout = Dimensioni e posizione
settings-desk-layout-edit = Modifica…
settings-desk-layout-reset = Ripristina
settings-desk-layout-fill = Occupa tutto lo schermo. Modifica mostra le maniglie sulla scrivania per sistemarla
settings-desk-layout-placed = Sistemata a mano. Ripristina la riporta a tutto schermo
settings-desk-icon-size = Dimensione delle icone
settings-desk-arrange = Disposizione
settings-desk-arrange-grid = Griglia ordinata
# Icons stay where they are dragged, snapped to the grid.
settings-desk-arrange-free = Libera
settings-desk-arrange-detail = Griglia ordinata tiene le icone in ordine. Libera lascia ognuna dove la rilasci, allineata alla griglia
settings-desk-overflow = Quando le icone non entrano
settings-desk-overflow-scroll = Scorri
settings-desk-overflow-stack = Mostra in sovrapposizione
settings-desk-overflow-detail = Scorri sposta la griglia. Mostra in sovrapposizione tiene il resto nell’ultima casella e lo apre sopra le finestre

settings-group-pointer-and-icons = Puntatore e icone
settings-cursor-theme = Tema del cursore
settings-cursor-size = Dimensione del cursore
settings-icon-theme = Tema delle icone

settings-group-app-menu = Menu delle applicazioni
settings-show-app-menu = Mostra i menu delle applicazioni
settings-show-app-menu-detail = Accanto al nome dell’applicazione attiva. Le applicazioni aperte mentre è disattivato tengono il menu nella propria finestra

settings-group-clock = Orologio
settings-show-clock = Mostra data e ora
settings-show-clock-detail = All’estremità destra della barra superiore
settings-clock-format = Formato
settings-clock-format-detail = Va bene anche qualsiasi formato strftime, come clock_format sotto [topbar] nel file di configurazione
settings-clock-format-automatic = { $preview } (predefinito della lingua)

settings-group-window-switcher = Cambio finestra
settings-follow-cursor = Mostra sul monitor del puntatore

settings-group-language = Lingua
settings-display-language = Lingua dell'interfaccia

settings-group-configuration = Configurazione
settings-configuration-file = File di configurazione
# Shown in place of the file's path when the compositor does not answer.
settings-configuration-file-unknown = sconosciuto — il compositor non risponde


## Settings — Displays

settings-display-active = Attivo
settings-display-active-detail = Un monitor inattivo mantiene la propria posizione nella disposizione
settings-display-primary = Utilizza come principale
settings-display-primary-detail = Il Dock e la barra si trovano sul monitor principale
settings-display-x-position = Posizione X
settings-display-y-position = Posizione Y
settings-display-x-position-detail = Angolo superiore sinistro nello spazio di coordinate della scrivania
settings-display-width = Larghezza
settings-display-width-detail = Pixel. Un output headless può avere qualsiasi dimensione
settings-display-height = Altezza
settings-display-refresh = Frequenza di aggiornamento
settings-display-refresh-detail = Hertz — la frequenza con cui lo stream riceve un fotogramma
settings-display-resolution = Risoluzione
settings-display-scale = Scala del monitor
settings-display-scale-detail = Si applica al prossimo accesso. La scrivania non si aggiorna dinamicamente
settings-display-subpixel = Testo a subpixel
settings-display-subpixel-detail = Rende il testo più nitido sui pannelli LCD. Se le lettere hanno bordi colorati, prova BGR. Si applica al prossimo accesso
settings-display-subpixel-vrgb = RGB verticale
settings-display-subpixel-vbgr = BGR verticale
settings-display-subpixel-off = Disattivato
settings-renderer = Motore di rendering
settings-renderer-detail = Riguarda la sessione avviata dalla schermata di accesso. Le sessioni in finestra usano sempre OpenGL. Si applica al prossimo accesso.
settings-renderer-no-vulkan-detail = Vulkan non è disponibile qui, quindi Otto disegna con OpenGL.
settings-renderer-windowed-detail = Le sessioni in finestra usano sempre OpenGL. Si può cambiare da una sessione avviata dalla schermata di accesso.

# Shown when the compositor reports no outputs at all.
settings-display-none = Nessun monitor
settings-display-none-detail = Il compositor non sta gestendo alcun output
# Under the display arrangement canvas, explaining what clicking one does.
settings-arrangement-hint = Fai clic su uno schermo per modificarne le impostazioni qui sotto

settings-virtual-displays = Monitor virtuali
# $count is how many headless outputs exist. These are streamed to other
# machines rather than shown on a panel.
settings-virtual-displays-detail =
    { $count ->
        [one] { $count } output headless, trasmesso via PipeWire. Rimuovi elimina quello selezionato
        [many] { $count } output headless, trasmessi via PipeWire. Rimuovi elimina quello selezionato
       *[other] { $count } output headless, trasmessi via PipeWire. Rimuovi elimina quello selezionato
    }
# Pill on a row whose setting the compositor cannot apply until it restarts.
# Kept short: it is drawn inside a badge beside the row's label.
settings-restart-required = Riavvio necessario


## Settings — Dock

settings-dock-size = Dimensione
settings-dock-position = Posizione sullo schermo
settings-dock-autohide = Nascondi automaticamente
settings-dock-magnification = Ingrandimento
settings-group-magnification-and-icons = Ingrandimento e icone
settings-dock-magnification-amount = Livello di ingrandimento
settings-dock-tint-icons = Colora le icone
settings-switcher-colorize-icons = Colora il cambio finestra
settings-dock-icon-tint = Tinta delle icone
settings-dock-icon-tint-strength = Intensità della tinta


## Settings — Tiling

settings-tiling-intro = Una scrivania affiancata riempie lo schermo con le sue finestre, una accanto all'altra. Questi sono i valori predefiniti; ogni scrivania può cambiare la propria spaziatura.
settings-tiling-decoration = Decorazione finestre affiancate
settings-group-tiling-gaps = Spaziatura
settings-tiling-inner-gap = Tra le finestre
settings-tiling-outer-gap = Attorno alle finestre
settings-tiling-smart-gaps = Nessuna spaziatura con una sola finestra
settings-group-tiling-keyboard = Tastiera
settings-tiling-resize-step = Passo di ridimensionamento
settings-group-tiling-animation = Animazione
settings-tiling-layout-duration = Cambio di disposizione
settings-tiling-layout-bounce = Rimbalzo della disposizione
settings-tiling-mode-duration = Ingresso in affiancamento
settings-tiling-mode-bounce = Rimbalzo dell'affiancamento


## Settings — Keyboard

settings-key-repeat-delay = Ritardo di ripetizione dei tasti
settings-key-repeat-rate = Velocità di ripetizione dei tasti
settings-press-and-hold-accents = Accenti tenendo premuto
settings-group-input-source = Sorgente di input
settings-xkb-layout-nth = Disposizione { $n }
settings-xkb-layout-default = Predefinita di sistema
settings-xkb-layout-remove = Rimuovi questa disposizione
settings-xkb-layouts = Disposizioni
settings-xkb-layouts-detail = Fino a quattro, in ordine. La sessione inizia con la prima.
settings-xkb-variant = Variante
settings-xkb-variant-standard = Standard
settings-xkb-switch = Cambia disposizione con
settings-xkb-switch-detail = I tasti che passano alla disposizione successiva.
settings-xkb-switch-none = Nessuna
settings-xkb-show-in-bar = Mostra nella barra
settings-xkb-options = Opzioni
settings-group-shortcuts = Scorciatoie
# Names of keys in a shortcut, shown after the modifier symbols.
key-name-ctrl = Ctrl
key-name-alt = Alt
key-name-shift = Maiusc
key-name-super = Super
key-name-return = Invio
key-name-tab = Tab
key-name-page-up = Pag su
key-name-page-down = Pag giù
key-name-backspace = Backspace
key-name-delete = Canc
key-name-home = Home
key-name-end = Fine
key-name-space = Spazio
key-name-escape = Esc
key-name-brightness-up = Luminosità su
key-name-brightness-down = Luminosità giù
key-name-volume-up = Volume su
key-name-volume-down = Volume giù
key-name-mute = Muto
key-name-mic-mute = Microfono muto
key-name-play = Riproduci
key-name-pause = Pausa
key-name-next-track = Brano successivo
key-name-previous-track = Brano precedente
key-name-stop = Stop
# The shortcuts table in the Keyboard pane and its New Shortcut sheet.
settings-shortcuts-title = Scorciatoie da tastiera
settings-shortcuts-done = Fine
settings-shortcuts-row = Scorciatoie da tastiera
settings-shortcuts-row-detail = I tasti che aprono le app, spostano le finestre e altro.
settings-shortcuts-customise = Personalizza…
settings-shortcuts-search = Cerca scorciatoie
# Above the shortcuts table: how a shortcut is changed.
# Where a shortcut has no keys. Lower case: it reads as a value.
settings-shortcuts-unset = nessuna
settings-shortcuts-listening = Premi i tasti…
settings-shortcuts-none = Ancora nessuna scorciatoia
settings-shortcuts-no-match = Nessun risultato per questa ricerca
settings-shortcuts-restore = Ripristina predefiniti
# $keys is a combination drawn as symbols, $action the label of the
# shortcut that has it now.
settings-shortcuts-conflict = { $keys } è usata da «{ $action }».
settings-shortcuts-replace = Sostituisci
settings-shortcuts-name = Nome
settings-shortcuts-kind-run = Esegui un comando
settings-shortcuts-kind-open = Apri un'app
settings-shortcuts-kind-action = Azione di Otto
settings-shortcuts-command = Comando
settings-shortcuts-app = App
settings-shortcuts-record = Registra
settings-shortcuts-add-line = Aggiungi
settings-shortcuts-edit = Modifica…
settings-shortcuts-choose-action = Scegli un'azione…
settings-shortcuts-draft-conflict = { $keys } è usata da «{ $action }». Questa scorciatoia la prende al suo posto.
# browser, terminal, files and firefox.desktop are literal values: keep them.
# The groups the shortcuts table lists actions under.
settings-shortcuts-group-launch = Avvio
settings-shortcuts-group-windows = Finestre
settings-shortcuts-group-tiling = Affiancamento
settings-shortcuts-group-apps = App
settings-shortcuts-group-workspaces = Spazi di lavoro ed Exposé
settings-shortcuts-group-capture = Cattura e voce
settings-shortcuts-group-media = Media e luminosità
settings-shortcuts-group-system = Sistema
settings-shortcuts-group-custom = Personalizzate
# What each shortcut does, as the shortcuts table lists it.
settings-shortcut-canvas-toggle = Mostra o nascondi il pannello laterale
settings-shortcut-close-window = Chiudi finestra
settings-shortcut-maximize-window = Ingrandisci finestra
settings-shortcut-tile-left = Affianca finestra a sinistra
settings-shortcut-tile-right = Affianca finestra a destra
settings-shortcut-tiling-toggle = Attiva o disattiva la piastrellatura
settings-shortcut-focus-left = Vai al riquadro a sinistra
settings-shortcut-focus-right = Vai al riquadro a destra
settings-shortcut-focus-up = Vai al riquadro sopra
settings-shortcut-focus-down = Vai al riquadro sotto
settings-shortcut-move-left = Sposta finestra a sinistra
settings-shortcut-move-right = Sposta finestra a destra
settings-shortcut-move-up = Sposta finestra in alto
settings-shortcut-move-down = Sposta finestra in basso
settings-shortcut-split-horizontal = Dividi la prossima finestra affiancata
settings-shortcut-split-vertical = Dividi la prossima finestra in verticale
settings-shortcut-grow-width = Allarga riquadro
settings-shortcut-shrink-width = Restringi riquadro
settings-shortcut-grow-height = Allunga riquadro
settings-shortcut-shrink-height = Accorcia riquadro
settings-shortcut-equalize = Rendi i riquadri uguali
settings-shortcut-floating-toggle = Rendi la finestra mobile o fissa
settings-shortcut-focus-mode-toggle = Passa tra finestre mobili e affiancate
settings-shortcut-focus-mode-toggle-detail = Sposta la tastiera tra le finestre mobili e quelle affiancate
settings-shortcut-next-app = App successiva
settings-shortcut-previous-app = App precedente
settings-shortcut-next-window = Finestra successiva di questa app
settings-shortcut-quit-app = Chiudi l'app nel selettore
settings-shortcut-quit-app-detail = Chiude l'app evidenziata nel selettore delle app
settings-shortcut-show-all = Mostra tutte le finestre
settings-shortcut-show-desktop = Mostra la scrivania
settings-shortcut-brightness-up = Luminosità su
settings-shortcut-brightness-down = Luminosità giù
settings-shortcut-volume-up = Volume su
settings-shortcut-volume-down = Volume giù
settings-shortcut-mute = Muto
settings-shortcut-play-pause = Riproduci o metti in pausa
settings-shortcut-next-track = Brano successivo
settings-shortcut-previous-track = Brano precedente
settings-shortcut-stop = Ferma la riproduzione
settings-shortcut-quit = Esci da Otto
settings-shortcut-lock = Blocca lo schermo
settings-shortcut-scale-up = Ingrandisci tutto
settings-shortcut-scale-down = Rimpicciolisci tutto
settings-shortcut-rotate = Ruota lo schermo
settings-shortcut-decorations = Cambia chi disegna le barre del titolo
settings-shortcut-decorations-detail = Passa ogni finestra dalla propria barra del titolo a quella di Otto
settings-shortcut-scene-snapshot = Salva un'istantanea della scena
settings-shortcut-skp-snapshot = Salva un'istantanea del rendering
settings-shortcut-launcher = Apri il launcher
settings-shortcut-find-window = Trova una finestra
settings-shortcut-emoji = Selettore emoji
settings-shortcut-stash-add = Aggiungi la selezione a Stash
settings-shortcut-stash-region = Aggiungi un'area dello schermo a Stash
settings-shortcut-stash-send = Invia Stash ad Ask
settings-shortcut-stash-cancel = Svuota Stash
settings-shortcut-dictate = Detta
settings-shortcut-dictate-ask = Chiedi a voce
settings-shortcut-open-terminal = Apri il terminale
settings-shortcut-open-browser = Apri il browser
settings-shortcut-open-files = Apri File
# A command or app with no label of its own. $command and $app are
# literal, as the config writes them.
settings-shortcut-run = Esegui { $command }
settings-shortcut-open = Apri { $app }
# $number counts from 1.
settings-shortcut-workspace = Vai allo spazio di lavoro { $number }
settings-shortcut-screen = Puntatore sullo schermo { $number }


## Settings — Trackpad & Mouse

settings-group-trackpad = Trackpad
settings-tap-to-click = Tocca per fare clic
settings-tap-and-drag = Tocca e trascina
settings-drag-lock = Blocco trascinamento
settings-click-method = Metodo di clic
settings-ignore-while-typing = Ignora durante la digitazione
settings-natural-scrolling = Scorrimento naturale
settings-left-handed = Mancino
settings-middle-click-emulation = Emulazione del clic centrale
settings-group-pointer = Puntatore
settings-tracking-speed = Velocità di tracciamento
settings-pointer-acceleration = Accelerazione
settings-scrolling-speed = Velocità di scorrimento


## Settings — Sound

settings-interface-sounds = Suoni dell'interfaccia
settings-sound-theme = Tema sonoro
settings-group-sound-output = Dispositivi di uscita
settings-group-sound-input = Dispositivi di ingresso
settings-sound-output-device = Dispositivo di uscita
settings-sound-input-device = Dispositivo di ingresso
settings-sound-volume = Volume
settings-sound-mute = Silenzia
settings-sound-no-outputs = Nessun dispositivo di uscita
settings-sound-no-inputs = Nessun dispositivo di ingresso
settings-sound-unavailable = Nessun server audio risponde. L'audio richiede PipeWire con pipewire-pulse, oppure PulseAudio, e pactl.
settings-sound-show = Mostra
settings-sound-view-playback = Riproduzione
settings-sound-view-recording = Registrazione
settings-sound-view-configuration = Configurazione
settings-sound-port = Porta
settings-sound-unplugged = scollegato
settings-sound-default = Usa come predefinito
settings-sound-profile = Profilo
settings-sound-no-playback = Nessuna app sta riproducendo audio
settings-sound-no-recording = Nessuna app sta registrando audio
settings-sound-no-cards = Nessuna scheda audio


## Settings — Power

settings-manage-lid-switch = Gestisci la chiusura del coperchio
settings-manage-lid-switch-detail = Otto mette in stop il computer alla chiusura del coperchio al posto di logind
settings-on-lid-close = Alla chiusura del coperchio
settings-on-lid-close-detail = Va in stop come indicato in Modalità stop. Resta attivo con un monitor esterno o una connessione remota
settings-on-power-button = Pulsante di accensione


## Settings — Lock & Login

settings-group-lock = Blocco
settings-lock-after = Blocca dopo
settings-lock-screen = Blocco schermo
settings-lock-screen-detail = Si applica al prossimo blocco dello schermo
settings-lock-screen-arguments = Argomenti del blocco schermo
settings-lock-on-suspend = Blocca quando va in stop
settings-group-login = Accesso
settings-greeter = Schermata di accesso
settings-greeter-detail = Si applica al prossimo accesso
settings-greeter-arguments = Argomenti della schermata di accesso
settings-group-start-at-login = Apri all’accesso
settings-startup-bar = Barra superiore
settings-startup-bar-detail = La barra nella parte alta dello schermo
settings-startup-islands = Isola dinamica
settings-startup-islands-detail = Notifiche, attività e finestre di sistema
settings-startup-dictate = Dettatura
settings-startup-dictate-detail = Dalla voce al testo in qualsiasi campo
settings-startup-stash = Raccolta
settings-startup-stash-detail = La scheda che raccoglie ciò che vuoi chiedere in Chiedi
settings-startup-canvas = Pannello degli agenti
settings-startup-canvas-detail = Il canvas laterale che appare scorrendo dal bordo destro
settings-startup-add = Aggiungi comando
settings-startup-add-detail = Scrivi un comando e premi Invio. Vale dal prossimo accesso
settings-startup-choose-title = Scegli un’app o un programma
settings-startup-filter-apps = Applicazioni
settings-startup-filter-all = Tutti i file
settings-startup-xdg-detail = Le voci in ~/.config/autostart e /etc/xdg/autostart. Vale dal prossimo accesso
settings-startup-apps = App all’avvio
settings-startup-apps-otto = Solo Otto
settings-startup-apps-xdg = Otto + XDG
settings-startup-list = App aperte all’accesso
settings-startup-menu-app = App o programma…
settings-startup-menu-command = Comando…
settings-startup-open-config = Apri il file di configurazione
settings-lock-never = Mai
settings-value-on = Attivo
settings-value-off = Disattivo
settings-value-empty = Nessuno
settings-locked-by-admin = Impostato dall’amministratore
settings-saved-for-everyone = Salvato per tutti su questo computer, con la password di un amministratore
settings-overrides-system = Sostituisce l’impostazione di sistema: { $value }
settings-use-system-setting = Ripristina
settings-system-wide-row = Per tutti su questo computer
settings-system-wide-detail = Rendi queste le impostazioni di partenza di ogni utente
settings-system-wide-button = Salva per tutto il sistema…
settings-system-wide-title = Salva le impostazioni di { $pane } per tutti
settings-system-wide-body = Tutti su questo computer partono da queste impostazioni. Possono cambiarle per sé, a meno che tu non le blocchi.
settings-system-wide-lock = Non permettere agli altri utenti di cambiarle
settings-system-wide-save = Salva per tutti
settings-system-wide-waiting = In attesa della password di un amministratore…
settings-system-wide-cancelled = Non è stato salvato nulla.
settings-login-background-failed = Impossibile cambiare lo sfondo della schermata di accesso
settings-login-background-not-image = Non è un’immagine PNG, JPEG o WebP
settings-login-background-too-large = Più grande di 20 MB
settings-images-filter = Immagini
# The auto-lock interval pop-up.
settings-interval-minutes =
    { $count ->
        [one] { $count } minuto
       *[other] { $count } minuti
    }
settings-interval-hours =
    { $count ->
        [one] { $count } ora
       *[other] { $count } ore
    }
settings-interval-seconds =
    { $count ->
        [one] { $count } secondo
       *[other] { $count } secondi
    }


## Settings — Search
##
## The file index Files searches, which LocalSearch keeps. These rows show
## what it is doing and change what it looks at, through the [search] section
## of Otto's configuration.

settings-search-intro = File cerca in un indice dei tuoi file che LocalSearch tiene aggiornato in background.
# The row showing what the indexer is doing.
settings-search-index = Indice dei file
settings-search-checking = Verifica…
# $files is already written with its digits grouped, such as 48,210.
settings-search-idle = Aggiornato · { $files } file
settings-search-idle-uncounted = Aggiornato
# $percent is how far through the indexer is, 0 to 99.
settings-search-indexing = Indicizzazione… { $percent }%
# $minutes is the indexer's own estimate, rounded up.
settings-search-indexing-minutes = Indicizzazione… { $percent }% · circa { $minutes } min rimasti
settings-search-indexing-hours = Indicizzazione… { $percent }% · circa { $hours } h rimaste
settings-search-paused = In pausa
settings-search-paused-detail = L’indicizzatore va in pausa con la batteria o lo spazio su disco bassi, e quando un’app glielo chiede. Poi riprende da solo.
# Under a Start button. A search starts the indexer by itself too.
settings-search-stopped = Non attivo. Una ricerca lo avvia, oppure puoi avviarlo ora.
settings-search-start = Avvia
settings-search-missing = Non installato
# localsearch is the package name; keep it as is.
settings-search-missing-detail = La ricerca dei file ha bisogno del pacchetto localsearch. Installalo, poi riapri questa pagina.
# What goes between groups of three digits in a count: 48,210. Written as
# a string so a space survives.
settings-search-digit-separator = { "." }
# The heading over the folders, switches and Re-index.
settings-search-looks-in = Cosa viene indicizzato
settings-search-folders = Cartelle
# The home folder, in the list of folders the index looks in.
settings-search-folder-home = Home
settings-search-folders-none = Nessuna
# The row under the folders, whose button opens a folder picker.
settings-search-add-folder = Aggiungi cartella
settings-search-choose = Scegli…
settings-search-add-folder-detail = La ricerca guarda in ogni cartella e in tutto quello che contiene
# $folder is the folder just chosen, named as the list names it.
settings-search-folder-duplicate = { $folder } è già nell’elenco
# $folder is the folder just chosen; $parent is the listed folder it is in,
# such as Home.
settings-search-folder-covered = { $folder } è già cercata, come parte di { $parent }
# Under Folders when the list is empty.
settings-search-folders-empty = Non viene indicizzato niente, quindi la ricerca non troverà file
# The title of the folder picker.
settings-search-choose-folder-title = Scegli una cartella da cercare
settings-search-picker-failed = Impossibile aprire la scelta della cartella
# Leaves out folders that hold a .git folder, which is to say code.
settings-search-skip-repos = Salta i repository di codice
settings-search-skip-repos-detail = Lascia fuori ogni cartella che contiene una cartella .git
settings-search-removable = Cerca nelle unità rimovibili
settings-search-removable-detail = Indicizza chiavette USB e altre unità finché sono collegate
settings-search-reindex = Reindicizza la Home
# The button on the Re-index Home row.
settings-search-reindex-button = Reindicizza
settings-search-reindex-detail = Per quando i risultati sembrano vecchi. Tutto quello che c’è nella tua cartella Home viene ricontrollato.
settings-search-reindex-asked = L’indicizzatore ricontrollerà la tua cartella Home. Può volerci un po’.
settings-search-reindex-failed = Impossibile raggiungere l’indicizzatore. È attivo?


## Settings — Agents
##
## The agents Ask sends requests to, read from agents.toml. Changes wait for
## Apply, which saves the file and restarts the agent service.

settings-agents-intro = Gli agenti a cui Ask può passare una richiesta. I permessi decidono cosa succede quando uno chiede di fare qualcosa, e la sua cartella è tutto ciò che può leggere.
settings-agents-default = Agente predefinito
settings-agents-default-detail = A chi va una richiesta se non ne scegli uno
settings-agents-backend = Le sessioni girano in
settings-agents-backend-auto-herdr = In herdr, perché è installato
settings-agents-backend-auto-acp = In Otto, perché herdr non è installato
settings-agents-backend-herdr-detail = Ogni agente nel proprio terminale. Solo Claude Code, pi e opencode
settings-agents-backend-acp-detail = Otto esegue ogni agente da sé
settings-agents-backend-auto = Automatico
settings-agents-backend-herdr = herdr
settings-agents-backend-acp = Otto
# The row holding the Revert and Apply buttons.
settings-agents-changes = Modifiche
settings-agents-revert = Ripristina
settings-agents-apply = Applica
settings-agents-saved = È tutto salvato
settings-agents-unsaved = Non ancora salvato. Applica scrive agents.toml e riavvia il servizio degli agenti.
# $error is the reason, as the system gives it.
settings-agents-failed = Salvataggio non riuscito: { $error }
# The otto-agents service, which runs the agents; the row shows whether it is
# up, with Start or Restart.
settings-agents-service = Servizio agenti
settings-agents-service-checking = Verifica…
settings-agents-service-running = Attivo
settings-agents-service-stopped = Fermo. Ask non raggiunge nessun agente finché non parte.
settings-agents-service-failed = Fermato da un errore. journalctl --user -u otto-agents dice perché.
settings-agents-service-missing = Non installato
# The system has no systemctl, so the app can't tell whether the service runs.
settings-agents-service-unmanaged = Non si sa: questo sistema non ha systemctl
settings-agents-start = Avvia
settings-agents-restart = Riavvia
# The row that opens agents.toml. Its path is shown under it.
settings-agents-file = File di configurazione
settings-agents-none = Nessun agente configurato
settings-agents-none-detail = Aggiungili in { $path }. La guida Ask e agenti spiega come.
# Titles an agent's section. $id is how agents.toml and the agent's sessions
# know it, such as claude.
settings-agent-id = id: { $id }
# The field that replaces that row while the agent is being renamed.
settings-agent-name = Nome
settings-agents-rename = Rinomina
# The row under the list of agents, holding its Add button.
settings-agents-add = Nuovo agente
# What an agent is called until it is renamed.
settings-agents-new-name = Nuovo agente
# The program an agent runs on: Claude Code, Codex, OpenCode and so on.
settings-agent-harness = Programma
# A harness Settings doesn't recognise, set up by its command alone.
settings-agent-harness-custom = Personalizzato
settings-agent-command = Comando
# Which agent file the agent runs as: who it is and how it answers.
settings-agent-instructions = Istruzioni
# No instructions from Otto: the harness runs as itself, Claude Code as
# Claude Code and so on.
settings-agent-instructions-default = Predefinite
settings-agent-instructions-detail = I file degli agenti stanno in ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file the agent names, which wasn't found.
settings-agent-instructions-missing = Nessun file agente di nome { $name }. Mettilo in ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file; Hermes runs it in a profile of that name, which
# Hermes has to make.
settings-agent-instructions-hermes = Hermes ha bisogno di un profilo per questo: esegui hermes profile create { $name }
# The row that opens the agent file. Its path is shown under it.
settings-agent-instructions-file = File di istruzioni
settings-agent-permissions = Permessi
settings-agent-permissions-deny = Rifiuta sempre
settings-agent-permissions-ask = Chiedimi
settings-agent-permissions-allow = Consenti sempre
settings-agent-model = Modello
settings-agent-folder = Cartella
# Under an agent's Folder when none is set. $path is Ask's scratch folder,
# such as ~/.local/state/otto/ask.
settings-agent-folder-unset = Non impostata: le sessioni partono in { $path }, una cartella temporanea
settings-agent-folder-detail = L'agente può leggere tutto ciò che contiene
# The tint of an agent's cards in Ask. None keeps the plain material.
settings-agent-colour = Colore
settings-agent-colour-none = Nessuno
settings-agent-colour-red = Rosso
settings-agent-colour-orange = Arancione
settings-agent-colour-amber = Ambra
settings-agent-colour-yellow = Giallo
settings-agent-colour-lime = Lime
settings-agent-colour-green = Verde
settings-agent-colour-teal = Verde acqua
settings-agent-colour-cyan = Ciano
settings-agent-colour-blue = Blu
settings-agent-colour-indigo = Indaco
settings-agent-colour-violet = Viola
settings-agent-colour-magenta = Magenta


## Settings — choices
##
## The options inside pop-up menus. Each belongs to the setting named in its
## key, so the same English word may need different translations in different
## languages depending on what it modifies.

settings-choice-light = Chiaro
settings-choice-dark = Scuro
settings-choice-controls-left = A sinistra
settings-choice-controls-right = A destra
settings-choice-position-bottom = In basso
settings-choice-position-left = A sinistra
settings-choice-position-right = A destra
settings-choice-clickfinger = Clic con le dita
settings-choice-buttonareas = Clic negli angoli
settings-choice-accel-flat = Velocità costante
settings-choice-accel-adaptive = Velocità in base al movimento
settings-choice-lid-auto = Stop
settings-choice-lid-disable-internal = Resta attivo
settings-choice-power-ignore = Non fare nulla
settings-choice-power-lock = Blocca lo schermo
settings-choice-power-suspend = Stop
settings-choice-power-shutdown = Arresta il sistema
settings-choice-widget-none = Nessuno
settings-choice-widget-calendar = Calendario
# The next two name pages whose text is in English, so they stay as written.
settings-choice-widget-cross-pad = Cross pad
settings-choice-widget-grid-pad = Grid pad
# How a background image fills the screen.
settings-choice-background-fill = Riempi lo schermo
settings-choice-background-fit = Adatta allo schermo
settings-choice-background-stretch = Allarga per riempire
settings-choice-background-center = Centra
settings-choice-background-tile = Affianca
settings-choice-background-span = Estendi su tutti i monitor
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

files-window-title = File
# The Get Info panel's own window.
files-info-window-title = Informazioni


## Files — commands

files-get-info = Ottieni informazioni
files-open-with = Apri con…
files-open-with-window-title = Apri con
files-open-with-count =
    { $count ->
        [one] { $count } file
        [many] { $count } file
       *[other] { $count } file
    }
files-open-with-mixed = Tipi di file diversi
files-open-with-search = Cerca app
files-open-with-default = Predefinita
files-open-with-other-apps = Altre app
files-open-with-no-match = Nessuna app corrispondente
files-open-with-always = Usa sempre questa app per “{ $kind }”
files-open-with-not-remembered = Aperto, ma la scelta non è stata salvata: { $error }
files-new-folder = Nuova cartella
files-desk-open-in-files = Apri in File
# The desk's background menu: how the icons are laid out. Grid keeps them
# sorted; Free leaves each where it was dropped.
files-desk-arrange = Disposizione
files-desk-arrange-grid = Griglia ordinata
files-desk-arrange-free = Libera
# Puts every icon on the desk back in sorted order.
files-desk-clean-up = Riordina
files-desk-edit-done = Fine
# The desk's overflow tile: the caption under it, and what a screen reader
# says for it. $count is how many items it holds.
files-desk-overflow-caption = Altri elementi
files-desk-overflow =
    { $count ->
        [one] 1 altro elemento
       *[other] Altri { $count } elementi
    }
files-move-to-trash = Sposta nel Cestino
# $count is always two or more; the single-item case uses files-move-to-trash.
files-move-count-to-trash =
    { $count ->
        [one] Sposta { $count } elemento nel Cestino
        [many] Sposta { $count } elementi nel Cestino
       *[other] Sposta { $count } elementi nel Cestino
    }
files-put-back = Rimetti a posto
files-empty-trash = Svuota il Cestino
files-delete-immediately = Elimina subito
# $count è sempre due o più; il caso di un solo elemento usa files-delete-immediately.
files-delete-count-immediately =
    { $count ->
        [one] Elimina subito { $count } elemento
        [many] Elimina subito { $count } elementi
       *[other] Elimina subito { $count } elementi
    }


## Files — sidebar and columns

files-places = Risorse
files-recent = Recenti
files-home = Home
files-desktop = Scrivania
files-documents = Documenti
files-downloads = Download
files-music = Musica
files-pictures = Immagini
files-videos = Video
files-trash = Cestino

# Le intestazioni per giorno dell’elenco “Recenti”, sopra i file salvati in
# ciascuno.
files-recent-today = Oggi
files-recent-yesterday = Ieri
files-recent-this-week = Questa settimana
files-recent-this-month = Questo mese
files-recent-earlier = Precedenti
# Mostrato quando un comando che richiede una cartella — ridenominare, aprire,
# spostare nel Cestino, anteprima — è usato su un elenco che non ne ha nessuna
# dietro: “Recenti” o i risultati di una ricerca.
files-synthetic-no-action = Questo elenco non corrisponde a nessuna cartella.
files-recent-grid-only = “Recenti” è mostrato come griglia.
files-recent-not-a-folder = “Recenti” è un elenco, non una cartella.
files-recent-no-location = “Recenti” non ha una posizione in cui andare.

# La barra di filtro tra l’intestazione e l’elenco e ciò che riporta.
files-search-placeholder = Filtra “{ $folder }”
files-search-scope-folder = Questa cartella
files-search-scope-everywhere = Ovunque
files-search-found =
    { $count ->
        [one] { $count } risultato
        [many] { $count } risultati
       *[other] { $count } risultati
    }
files-search-none = Nessun risultato
files-search-no-columns = I risultati non hanno colonne da mostrare.
# Mostrato al posto del numero di risultati quando l’indicizzazione dei file
# del sistema non è in funzione. La ricerca e “Recenti” passano entrambe da lì,
# quindi senza di essa nessuna delle due può rispondere — e un elenco vuoto si
# leggerebbe come “il file non esiste” invece che come “nessuno ha potuto
# cercare”.
files-search-unavailable = Indicizzazione file disattivata
files-search-indexing = Indicizzazione in corso ({ $percent }%), i risultati potrebbero essere incompleti
files-search-indexing-paused = Indicizzazione in pausa, i risultati potrebbero essere incompleti

files-preview-dimensions = { $width } × { $height }
files-preview-animation = { $width } × { $height } · { $duration }

files-column-name = Nome
files-column-size = Dimensione
files-column-kind = Tipo
files-column-date-modified = Data di modifica
# L’intestazione della colonna “Tipo” nella finestra del Cestino, dove conta
# più da dove viene un file che di che tipo di file si tratta.
files-column-original-location = Posizione originale


## Files — kinds
##
## The Kind column. These name what a file is, as a user would say it.

files-kind-folder = Cartella
attachments-screen-region = Area dello schermo
files-add-to-stash = Aggiungi alla raccolta
files-add-to-sidebar = Aggiungi alla barra laterale
files-remove-from-sidebar = Rimuovi dalla barra laterale
files-sidebar-show = Mostra “{ $place }”
files-sidebar-save-failed = Impossibile aggiornare la barra laterale: { $error }
files-kind-image = Immagine
files-kind-movie = Filmato
files-kind-audio = Audio
files-kind-text = Testo
files-kind-document = Documento
files-kind-archive = Archivio
files-kind-application = Applicazione


## Files — status
##
## The line under the listing. It reports what just happened; it never
## apologises and never blames.

files-loading = Caricamento…
files-empty = Vuoto
# The idle line: what the folder holds.
files-status-no-items = Nessun elemento
files-status-items =
    { $count ->
        [one] { $count } elemento
        [many] { $count } elementi
       *[other] { $count } elementi
    }
# $items is an already-formatted count from files-status-items.
files-status-items-hidden = { $items }, { $hidden } nascosti
files-status-selected = { $count } di { $total } selezionati
files-status-opening-preview = Apertura anteprima…
files-task-copying = Copia di { $done } di { $total }
files-task-moving = Spostamento di { $done } di { $total }
# The status bar's fuller line: $name is the file being handled right now.
files-task-progress = { $name } — { $done } di { $total }
files-task-already-running = Un'operazione alla volta — questa è ancora in corso
files-nothing-to-undo = Niente da annullare
# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undid = Annullato: { $label }
files-undo-move = Spostamento
files-undo-copy = Copia
files-undo-link = Creazione del collegamento
files-undo-delete = Eliminazione
files-undo-rename = Ridenominazione
files-undo-rotate = Rotazione
files-undo-flip = Ribaltamento
files-turn-failed = Impossibile ruotare “{ $name }”: { $error }
# $name is a file or folder name, already wrapped in quotation marks.
files-renamed-to = Rinominato in “{ $name }”
files-new-folder-created = Nuova cartella “{ $name }”
files-gone = “{ $name }” non è più presente
files-no-such-folder = “{ $path }” non esiste
files-rename-failed = Impossibile rinominare: { $error }
files-new-folder-failed = Impossibile creare la cartella: { $error }
files-open-failed = Impossibile aprire il file: { $error }
files-open-app-broken = il comando di avvio dell’app non è valido
files-open-no-app = nessuna app installata apre questo tipo di file
files-new-window-failed = Impossibile aprire una nuova finestra: { $error }
files-settings-open-failed = Impossibile aprire Impostazioni: { $error }


## Files — the listing

files-folder-empty = Questa cartella è vuota.
files-trash-empty = Il Cestino è vuoto.
# Aprire un file nel Cestino avvierebbe un’applicazione su qualcosa che è stato
# buttato via; quello che si offre è rimetterlo a posto prima.
files-trash-cant-open = Gli elementi nel Cestino non si possono aprire. Rimettili a posto prima.
files-trash-cant-rename = Gli elementi nel Cestino non si possono rinominare.
files-folder-denied = Permessi non sufficienti per vedere il contenuto di questa cartella.
files-folder-gone = Questa cartella non esiste più.
files-folder-open-failed = Impossibile aprire questa cartella: { $error }


## Files — Get Info
##
## The panel behind Get Info. The left column is a set of field names; keep
## them short, they share a narrow column with the values beside them.

files-info-where = Dove
files-info-kind = Tipo
files-info-text = Testo
files-info-text-reading = Lettura in corso…
files-info-text-words =
    { $count ->
        [one] { $count } parola
       *[other] { $count } parole
    }
files-info-text-none = Nessun testo
files-info-text-unread = Non ancora letto
files-info-modified = Modificato
files-info-created = Creato
files-info-accessed = Ultimo accesso
files-info-owner = Proprietario
files-info-links-to = Collegamento a
files-info-permissions = Permessi
# Column headers over the permission checkboxes — narrower still.
files-perm-read = Lettura
files-perm-write = Scrittura
files-perm-exec = Esecuzione
# Row labels: who each set of permissions applies to.
files-perm-owner = Proprietario
files-perm-group = Gruppo
files-perm-everyone = Tutti

## Files — the file picker
##
## Shown to other applications through the desktop portal, so these are the
## first Otto strings many users see.

files-picker-open = Apri
files-picker-save-as = Salva con nome
files-picker-save-files = Salva i file
files-picker-all-files = Tutti i file
# The label beside the name field, so it carries its colon.
files-picker-save-as-field = Salva con nome:

# Why the Save button is refusing. Each states the situation, not the mistake.
files-save-enter-a-name = Inserisci un nome
files-save-name-has-slash = Un nome non può contenere “/”
files-save-name-reserved = Quel nome è riservato
files-save-nowhere = Nessuna posizione in cui salvare
files-save-permission-denied = Permessi non sufficienti per salvare qui

# Confirming an overwrite. $name is a file name, already in quotation marks;
# $count is always two or more.
files-replace-one = “{ $name }” esiste già. Sostituire?
files-replace-one-detail = Sostituendolo, il contenuto attuale viene sovrascritto.
files-replace-many = { $count } di questi file esistono già. Sostituirli?
files-replace-many-detail = Sostituendoli, i contenuti attuali vengono sovrascritti.
files-delete-forever-one = Eliminare “{ $name }” definitivamente?
files-delete-forever-many = Eliminare { $count } elementi definitivamente?
files-delete-forever-detail = L’operazione non può essere annullata.
files-empty-trash-confirm = Svuotare il Cestino?
files-empty-trash-detail =
    { $count ->
        [one] { $count } elemento verrà eliminato definitivamente. L’operazione non può essere annullata.
        [many] { $count } elementi verranno eliminati definitivamente. L’operazione non può essere annullata.
       *[other] { $count } elementi verranno eliminati definitivamente. L’operazione non può essere annullata.
    }


## Files — sizes
##
## Byte units. Otto counts in powers of 1000, so these are the SI units — KB,
## not KiB. Most languages keep the symbols as they are; translate only the
## spelled-out "bytes".

size-bytes =
    { $count ->
        [one] { $count } byte
        [many] { $count } byte
       *[other] { $count } byte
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

files-date-modified = { $day } { $month } { $year } alle { $time }

files-month-jan = Gen
files-month-feb = Feb
files-month-mar = Mar
files-month-apr = Apr
files-month-may = Mag
files-month-jun = Giu
files-month-jul = Lug
files-month-aug = Ago
files-month-sep = Set
files-month-oct = Ott
files-month-nov = Nov
files-month-dec = Dic


## Files — commands

files-new-folder-with-selection = Nuova cartella con la selezione
# $count is always two or more; the single-item case uses
# files-new-folder-with-selection.
files-new-folder-with-count =
    { $count ->
        [one] Nuova cartella con { $count } elemento
        [many] Nuova cartella con { $count } elementi
       *[other] Nuova cartella con { $count } elementi
    }


## Files — command palette

# The panel opened with Ctrl+P: type a few letters of a command's name to run it.
files-palette-placeholder = Esegui un comando
files-palette-no-matches = Nessun comando corrisponde
files-palette-menu-item = Palette dei comandi…
# $count is how many commands the palette is offering; announced when it opens.
files-palette-opened =
    { $count ->
        [one] Riquadro comandi, { $count } comando
        [many] Riquadro comandi, { $count } comandi
       *[other] Riquadro comandi, { $count } comandi
    }

files-command-group-go = Vai
files-command-group-file = File
files-command-group-edit = Modifica
files-command-group-view = Vista

files-command-back = Indietro
files-command-forward = Avanti
files-command-up = Cartella superiore
files-command-go-to-path = Vai al percorso
files-command-go-to-place = Vai alla risorsa
files-command-undo = Annulla
files-command-select-all = Seleziona tutto
files-command-select-matching = Seleziona corrispondenti
files-command-move-to = Sposta nella cartella
files-command-change-view = Cambia vista
files-command-sort-by = Ordina per
files-command-show-hidden = Mostra i file nascosti
files-command-hide-hidden = Nascondi i file nascosti
files-command-quick-look = Vista rapida
files-command-search = Cerca
files-command-recognise-text = Esegui il riconoscimento del testo
files-recognise-no-pictures = Qui non c'è testo da leggere

# The non-editable prefix the palette's field wears while an argument is being
# typed. A colon and a space are added after it.
files-command-go-to-path-prompt = Vai al percorso
files-command-go-to-place-prompt = Vai alla risorsa
files-command-rename-prompt = Rinomina in
files-command-new-folder-prompt = Nome della nuova cartella
files-command-change-view-prompt = Vista
files-command-sort-by-prompt = Ordina per
files-command-search-prompt = Cerca
files-command-select-matching-prompt = Seleziona corrispondenti
files-command-move-to-prompt = Sposta in
files-command-rename-many-prompt = Rinomina in

# The one-word name of what a command is asking for, shown dimmed after its
# title in the list.
files-command-arg-path = percorso
files-command-arg-place = risorsa
files-command-arg-name = nome
files-command-arg-view = vista
files-command-arg-sort = criterio
files-command-arg-query = testo
files-command-arg-pattern = modello

files-view-list = Elenco
files-view-grid = Griglia
files-view-columns = Colonne
# Refused when a name could not belong to a file — empty, or with a slash in it.
files-name-invalid = Non è un nome che un file possa avere
files-no-pattern = Scrivi un modello, ad esempio *.png
files-nothing-matches = Nessuna corrispondenza con “{ $pattern }”

# Renaming a selection from one pattern — see `rename.rs` for the pattern.
files-rename-many =
    { $count ->
        [one] Rinomina { $count } elemento
        [many] Rinomina { $count } elementi
       *[other] Rinomina { $count } elementi
    }
# The dry run's summary line under the palette's rows.
files-rename-preview = Ne rinomina { $count } su { $total }
files-rename-preview-unchanged = Non cambierebbe nulla
files-rename-conflicts = { $count ->
    [one] Un nome è già in uso
    [many] { $count } nomi sono già in uso
   *[other] { $count } nomi sono già in uso
}
files-rename-invalid = { $count ->
    [one] Un nome risulterebbe vuoto
    [many] { $count } nomi risulterebbero vuoti
   *[other] { $count } nomi risulterebbero vuoti
}
files-renamed-count = Rinominati { $count } elementi

# Scripts in ~/.config/otto/files-scripts/; see components/otto-files/src/scripts.rs.
files-script-running = Esecuzione di { $title }…
files-script-failed-quietly = Lo script si è interrotto senza dire perché
files-script-timed-out = Lo script ha impiegato troppo tempo
files-nothing-selected = Nessun elemento selezionato
files-cant-move-into-itself = Una cartella non si può spostare dentro sé stessa
# $count is how many entries a pattern selected.
files-selected-count =
    { $count ->
        [one] { $count } elemento selezionato
        [many] { $count } elementi selezionati
       *[other] { $count } elementi selezionati
    }
files-name-taken = “{ $name }” è già presente


## Files — status

files-undo-new-folder-with-selection = Nuova cartella con la selezione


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

bar-battery-percent = Batteria { $percent }%
bar-battery-remaining = Batteria { $percent }% — { $time } rimanenti
bar-battery-charging-time = Batteria { $percent }% — carica completa tra { $time }
bar-battery-full = Batteria { $percent }% — carica completa
bar-battery-charging = Batteria { $percent }% — in carica
bar-battery-plugged = Batteria { $percent }% — collegata, non in carica
bar-cpu-frequency = CPU { $avg } GHz in media, { $max } GHz di picco
bar-cpu-governor = Governor: { $governor }
bar-power-saver = Risparmio energetico
bar-power-balanced = Bilanciato
bar-power-performance = Prestazioni
bar-power-settings = Impostazioni energia…
bar-keyboard-settings = Impostazioni tastiera…
bar-notifications-do-not-disturb = Non disturbare
bar-notifications-settings = Impostazioni notifiche…
bar-notifications-label = Notifiche
bar-notifications-label-dnd = Notifiche, Non disturbare attivo
bar-keyboard-layout-label = Disposizione della tastiera: { $layout }
bar-otto-menu = Otto
bar-otto-update-available = Nuova versione disponibile…
bar-otto-about = Informazioni su Otto
bar-otto-settings = Impostazioni…
bar-otto-lock = Blocca schermo
bar-otto-lock-shortcut = Ctrl+Alt+Esc
bar-otto-log-out = Esci
# The menu under the focused application's name in the top bar.
bar-app-minimize = Riduci a icona
bar-app-quit = Esci da { $app }
bar-logout-title = Uscire adesso?
bar-logout-body = Prima verrà chiesto alle app di chiudersi, così potrai salvare quello che non è ancora salvato.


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
settings-not-set = Non impostato
# The button that opens the file picker, and the field beside it before a file
# has been chosen.
settings-choose = Scegli…
settings-no-file-chosen = Nessun file scelto
settings-choose-background-image = Scegli un'immagine di sfondo

# The settings window's title bar. $pane is the selected pane's name.
settings-window-title = Impostazioni di Otto — { $pane }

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
schema-screen-scale-label = Scala del display
schema-screen-scale-description = Fattore di scala globale applicato alla scrivania.
schema-theme-scheme-label = Schema colori
schema-theme-scheme-description = Schema colori chiaro o scuro.
schema-accent-color-label = Accento
schema-accent-color-description = Un nome della tavolozza, che segue gli schemi chiaro e scuro, o un colore #RRGGBB.
schema-rounded-corners-label = Angoli arrotondati
schema-rounded-corners-description = Dock, barra superiore, decorazioni delle finestre e pannelli della scrivania.
schema-frosting-label = Effetto smerigliato
schema-frosting-description = Il materiale traslucido e sfocato dietro il dock, la barra superiore, il launcher e i pannelli della scrivania.
schema-window-controls-side-label = Comandi della finestra
schema-window-controls-side-description = A quale estremità della barra del titolo si trovano i comandi chiudi, riduci a icona e zoom.
schema-show-maximize-button-label = Pulsante Ingrandisci
schema-show-maximize-button-description = Mostra il comando di ingrandimento nella barra del titolo di una finestra. Disattivato per impostazione predefinita: un doppio clic sulla barra del titolo ingrandisce comunque la finestra.
schema-font-family-label = Carattere dell'interfaccia
schema-font-family-description = Famiglia di caratteri usata dall'interfaccia di Otto.
schema-desk-enabled-label = Mostra i file sulla scrivania
schema-desk-enabled-description = I file della cartella Scrivania, dietro le finestre.
schema-canvas-width-label = Larghezza della tela laterale
schema-canvas-width-description = Larghezza della tela laterale, in punti logici. Tutto ciò che contiene viene disegnato a questa larghezza.
schema-canvas-show-in-expose-label = Mostra la tela laterale in Exposé
schema-canvas-show-in-expose-description = Mostra la tela laterale a destra di Exposé. Se disattivata, sfuma mentre Exposé è aperto.
schema-desktop-widget-label = Widget dello sfondo
schema-desktop-widget-description = Una pagina a tutto schermo sopra lo sfondo, dietro le finestre. Serve ewwii.
schema-topbar-show-clock-label = Mostra data e ora
schema-topbar-show-clock-description = L’orologio all’estremità destra della barra superiore.
schema-topbar-clock-format-label = Formato dell’orologio
schema-topbar-clock-format-description = Come la barra superiore scrive data e ora, in formato strftime. Vuoto segue la lingua.
schema-topbar-show-app-menu-label = Mostra i menu delle applicazioni
schema-topbar-show-app-menu-description = I menu dell’applicazione attiva, accanto al suo nome nella barra superiore.
schema-background-color-label = Colore di sfondo
schema-background-color-description = Colore di sfondo della scrivania, come stringa esadecimale: il gradiente mostrato senza immagine e ciò che appare intorno a un'immagine adattata o centrata.
schema-background-image-label = Immagine di sfondo
schema-background-image-description = Percorso dell'immagine di sfondo della scrivania. Vuoto per nessuna.
schema-background-mode-label = Adattamento dello sfondo
schema-background-mode-description = Come l'immagine di sfondo riempie lo schermo.
schema-background-position-x-label = Posizione orizzontale dello sfondo
schema-background-position-x-description = Quale parte di un'immagine di sfondo ritagliata è visibile, e dove si trova una più piccola, da 0 (sinistra) a 1 (destra).
schema-background-position-y-label = Posizione verticale dello sfondo
schema-background-position-y-description = Quale parte di un'immagine di sfondo ritagliata è visibile, e dove si trova una più piccola, da 0 (alto) a 1 (basso).
schema-background-zoom-label = Zoom dello sfondo
schema-background-zoom-description = Ingrandimento di un'immagine di sfondo che riempie lo schermo o si estende su più monitor, da 1 (copre appena lo schermo).
schema-cursor-theme-label = Tema del cursore
schema-cursor-theme-description = Nome del tema XCursor.
schema-cursor-size-label = Dimensione del cursore
schema-cursor-size-description = Dimensione del cursore in pixel logici.
schema-icon-theme-label = Tema delle icone
schema-icon-theme-description = Nome del tema delle icone. Vuoto per il rilevamento automatico.
schema-gtk-theme-label = Tema GTK
schema-gtk-theme-description = Nome del tema GTK fornito ai client. Vuoto per il rilevamento automatico.
schema-locales-label = Lingue
schema-locales-description = Lingue preferite, in ordine di preferenza.

# --- tiling ---
schema-tiling-decoration-label = Decorazione finestre affiancate
schema-tiling-decoration-description = Quanta decorazione mantiene una finestra mentre è affiancata: una barra alta una riga di testo, con il titolo e un pulsante di chiusura, oppure nessuna barra, con la finestra attiva segnata da un bordo sottilissimo.
schema-tiling-inner-gap-label = Spazio tra le finestre
schema-tiling-inner-gap-description = Pixel logici lasciati tra due finestre vicine.
schema-tiling-outer-gap-label = Spazio attorno alle finestre
schema-tiling-outer-gap-description = Pixel logici lasciati tra le finestre e il bordo dello schermo.
schema-tiling-smart-gaps-label = Nessuna spaziatura con una sola finestra
schema-tiling-smart-gaps-description = Una scrivania con una sola finestra non lascia alcuno spazio, così una finestra sola non appare rientrata senza motivo.
schema-tiling-resize-step-label = Passo di ridimensionamento
schema-tiling-resize-step-description = Di quanto cambia un contenitore a ogni passo di ridimensionamento da tastiera, come frazione della sua larghezza o altezza.
schema-tiling-layout-duration-label = Animazione della disposizione
schema-tiling-layout-duration-description = Secondi che impiega un cambio di disposizione: una finestra che entra nell'albero o lo lascia, uno spostamento, uno scambio, un pareggiamento. Zero passa di scatto.
schema-tiling-layout-bounce-label = Rimbalzo della disposizione
schema-tiling-layout-bounce-description = Di quanto un cambio di disposizione supera il bersaglio prima di assestarsi. Zero si assesta senza superarlo.
schema-tiling-mode-duration-label = Animazione dell'affiancamento
schema-tiling-mode-duration-description = Secondi che impiega la scrivania a riorganizzarsi quando l'affiancamento viene attivato o disattivato e ogni finestra vola alla propria cella. Zero passa di scatto.
schema-tiling-mode-bounce-label = Rimbalzo dell'affiancamento
schema-tiling-mode-bounce-description = Di quanto quella riorganizzazione supera il bersaglio prima di assestarsi.

# --- dock ---
schema-dock-size-label = Dimensione
schema-dock-size-description = Moltiplicatore delle dimensioni del Dock.
schema-dock-position-label = Posizione sullo schermo
schema-dock-position-description = Bordo dello schermo su cui si trova il Dock.
schema-dock-autohide-label = Nascondi automaticamente
schema-dock-autohide-description = Nasconde il Dock finché il puntatore non raggiunge il bordo dello schermo.
schema-dock-magnification-label = Ingrandimento
schema-dock-magnification-description = Ingrandisce le icone sotto il puntatore.
schema-dock-genie-scale-label = Livello di ingrandimento
schema-dock-genie-scale-description = Di quanto crescono le icone sotto il puntatore.
schema-dock-genie-span-label = Estensione dell'ingrandimento
schema-dock-genie-span-description = A quante icone vicine arriva l'ingrandimento.
schema-dock-colorize-icons-label = Colora le icone
schema-dock-colorize-icons-description = Colora le icone del Dock con un unico colore.
schema-dock-colorize-color-label = Tinta delle icone
schema-dock-colorize-color-description = Colore usato per tingere le icone del Dock, come stringa esadecimale.
schema-dock-colorize-intensity-label = Intensità della tinta
schema-dock-colorize-intensity-description = Con quale intensità viene applicata la tinta.

# --- general ---
schema-keyboard-repeat-delay-label = Ritardo di ripetizione dei tasti
schema-keyboard-repeat-delay-description = Millisecondi di pressione di un tasto prima che inizi a ripetersi.
schema-keyboard-repeat-rate-label = Velocità di ripetizione dei tasti
schema-keyboard-repeat-rate-description = Ripetizioni al secondo mentre un tasto resta premuto.

# --- input ---
schema-input-xkb-layout-label = Disposizione della tastiera
schema-input-xkb-layout-description = Nomi di disposizione XKB, separati da virgole; la prima è attiva all’avvio. Vuoto per usare quella predefinita di sistema.
schema-input-xkb-variant-label = Variante della tastiera
schema-input-xkb-variant-description = Nomi di variante XKB, separati da virgole, uno per disposizione. Vuoto per usare la variante standard di ciascuna disposizione.
schema-input-xkb-options-label = Opzioni della tastiera
schema-input-xkb-options-description = Stringhe di opzioni XKB.
schema-input-show-layout-in-bar-label = Mostra la disposizione nella barra
schema-input-show-layout-in-bar-description = Mostra la disposizione della tastiera attiva in otto-bar quando ce n’è più di una.
schema-input-press-and-hold-accents-label = Accenti tenendo premuto
schema-input-press-and-hold-accents-description = Tenendo premuta una lettera come e o n, le sue forme accentate compaiono al cursore di testo invece di ripeterla.
schema-input-caps-lock-dictation-label = Detta con Bloc Maiusc
schema-input-caps-lock-dictation-description = Bloc Maiusc avvia e ferma la dettatura invece di bloccare le maiuscole, e la sua spia è accesa mentre la dettatura ascolta.
schema-input-tap-enabled-label = Tocca per fare clic
schema-input-tap-enabled-description = Considera un tocco sul trackpad come un clic.
schema-input-tap-drag-enabled-label = Tocca e trascina
schema-input-tap-drag-enabled-description = Avvia un trascinamento da un tocco seguito da un contatto prolungato.
schema-input-tap-drag-lock-enabled-label = Blocco trascinamento
schema-input-tap-drag-lock-enabled-description = Mantiene attivo il tocca-e-trascina anche dopo un breve sollevamento del dito.
schema-input-touchpad-click-method-label = Metodo di clic
schema-input-touchpad-click-method-description = Se un clic è determinato dal numero di dita o dalle aree dei pulsanti.
schema-input-touchpad-dwt-enabled-label = Ignora durante la digitazione
schema-input-touchpad-dwt-enabled-description = Ignora il trackpad mentre la tastiera è in uso.
schema-input-touchpad-natural-scroll-enabled-label = Scorrimento naturale
schema-input-touchpad-natural-scroll-enabled-description = Il contenuto segue le dita.
schema-input-touchpad-left-handed-label = Mancino
schema-input-touchpad-left-handed-description = Scambia il pulsante primario con quello secondario.
schema-input-touchpad-middle-emulation-enabled-label = Emulazione del clic centrale
schema-input-touchpad-middle-emulation-enabled-description = Premere entrambi i pulsanti insieme equivale a un clic centrale.
schema-input-scroll-speed-label = Velocità di scorrimento
schema-input-scroll-speed-description = Moltiplicatore software applicato agli eventi di scorrimento.
schema-input-pointer-accel-speed-label = Velocità del puntatore
schema-input-pointer-accel-speed-description = Accelerazione del puntatore, da -1 (più lenta) a 1 (più veloce).
schema-input-pointer-accel-profile-label = Accelerazione del puntatore
schema-input-pointer-accel-profile-description = Costante corrisponde alla velocità grezza; adattiva segue la curva di libinput.

# --- audio ---
schema-audio-sound-enabled-label = Suoni dell'interfaccia
schema-audio-sound-enabled-description = Riproduce un suono di conferma per gli eventi dell'interfaccia.
schema-audio-sound-theme-label = Tema sonoro
schema-audio-sound-theme-description = Nome del tema sonoro XDG. Vuoto per il rilevamento automatico.

# --- power_management ---
schema-power-management-manage-lid-switch-label = Gestisci la chiusura del coperchio
schema-power-management-manage-lid-switch-description = Lascia che sia Otto a occuparsi del coperchio invece di logind.
schema-power-management-on-lid-close-label = Alla chiusura del coperchio
schema-power-management-on-lid-close-description = Cosa succede quando il coperchio del portatile viene chiuso. Va in stop come indicato in Modalità stop.
schema-power-management-on-power-button-label = Alla pressione del pulsante di accensione
schema-power-management-on-power-button-description = Cosa succede quando viene premuto il pulsante fisico di accensione. Stop segue Modalità stop.

# --- lock ---
schema-lock-locker-command-label = Comando di blocco schermo
schema-lock-locker-command-description = Il programma di blocco avviato per bloccare la sessione.
schema-lock-locker-args-label = Argomenti del blocco schermo
schema-lock-locker-args-description = Argomenti passati al programma di blocco.
schema-lock-on-suspend-label = Blocca quando il computer va in sospensione
schema-lock-on-suspend-description = Blocca lo schermo prima che il computer vada in sospensione, così si riattiva sul blocco schermo.

# --- login ---
schema-login-greeter-command-label = Comando della schermata di accesso
schema-login-greeter-command-description = Il programma di accesso avviato in modalità login.
schema-login-greeter-args-label = Argomenti della schermata di accesso
schema-login-greeter-args-description = Argomenti passati alla schermata di accesso.

# --- search ---
schema-search-folders-label = Cartelle indicizzate
schema-search-folders-description = Le cartelle in cui guarda l’indice dei file, con tutto quello che contengono. ~ è la tua cartella Home.
schema-search-skip-code-repositories-label = Salta i repository di codice
schema-search-skip-code-repositories-description = Lascia fuori ogni cartella che contiene una cartella .git.
schema-search-index-removable-drives-label = Cerca nelle unità rimovibili
schema-search-index-removable-drives-description = Indicizza chiavette USB e altre unità finché sono collegate.

# --- rendering ---
schema-rendering-renderer-label = Motore di rendering
schema-rendering-renderer-description = L’API GPU con cui Otto disegna in una sessione avviata dalla schermata di accesso. Le sessioni in finestra usano sempre OpenGL.

# --- appswitcher ---
schema-appswitcher-follow-cursor-label = Il selettore segue il puntatore
schema-appswitcher-follow-cursor-description = Mostra il cambio finestra sul monitor in cui si trova il puntatore.
schema-appswitcher-colorize-icons-label = Colora le icone del selettore
schema-appswitcher-colorize-icons-description = Applica anche al cambio finestra la tinta delle icone del Dock. Non fa nulla finché la tinta del Dock è disattivata.

## Late additions

# The auto-detect entry in a theme pop-up, offered when no theme is set.
settings-choice-automatic = Automatico
settings-choice-system-language = Lingua di sistema


## Accent colour names
##
## The named accents Otto offers. Colour names, translated the way the
## platform names colours — not invented.

settings-choice-accent-blue = Blu
settings-choice-accent-purple = Viola
settings-choice-accent-pink = Rosa
settings-choice-accent-red = Rosso
settings-choice-accent-orange = Arancione
settings-choice-accent-yellow = Giallo
settings-choice-accent-green = Verde
settings-choice-accent-mint = Menta
settings-choice-accent-teal = Verde acqua
settings-choice-accent-cyan = Ciano
settings-choice-accent-indigo = Indaco
settings-choice-accent-brown = Marrone
settings-choice-accent-graphite = Grafite
# A workspace nobody has named, in the switcher and expose. `number` counts
# from 1. Follow the platform's own word for a virtual desktop.
workspace-numbered = Scrivania { $number }


## Launcher

# What the search field says when empty. It names the mode, because the
# launcher has three and the field is the only thing that says which is up.
launcher-search-everything = Cerca app e finestre…
launcher-search-apps = Cerca app…
launcher-search-windows = Cerca finestre…
# What is typed matched nothing.
launcher-no-results = Nessun risultato
# Ask mode: what is typed is a request for an AI agent, not a search.
launcher-search-ask = Chiedi a un agente…
# Ask mode, with an agent picked from the list: the empty field says whose
# request it is. { $agent } is the agent's name.
launcher-search-ask-agent = Chiedi a @{ $agent }…
# Ask mode, once a request has been sent: the empty field takes the next one.
launcher-search-ask-more = Fai un’altra domanda…
# Agents mode: what is typed narrows the list of agent sessions to pick one
# to open.
launcher-search-agents = Cerca sessioni degli agenti…
# Agents mode: a session in the list. Its title, when it has none yet.
launcher-agents-untitled = Sessione senza titolo
# Agents mode: what a session in the list is doing, before its folder.
launcher-agents-idle = Inattiva
launcher-agents-done = Completata
launcher-agents-working = In corso
launcher-agents-needs-input = In attesa di risposta
launcher-agents-error = Non riuscita
launcher-agents-none = Ancora nessuna sessione degli agenti
canvas-sessions-heading = Agenti
stash-drop-invite = Rilascia qui i file per la raccolta
# Ask mode: the files that go with a request, under it in the log, or above
# the field before it is sent. { $files } is their names, comma-separated.
# Ask mode, while an existing session is being opened to continue it.
launcher-ask-opening = Apertura della sessione…
launcher-ask-loading = Caricamento della conversazione…
# The session is going to its terminal window.
launcher-ask-handing-over = Prosegue nel terminale…
launcher-ask-handing-over-busy = Al termine di quanto è in corso, prosegue nel terminale…
# The terminal window's title, as the dock shows it.
launcher-ask-window-title = Ask: @{ $agent }: { $title }
launcher-ask-window-title-agent = Ask: @{ $agent }
launcher-ask-window-title-plain = Ask: { $title }
launcher-ask-window-title-bare = Ask
# Ask mode: the last line of the log above the field, saying what the agent is
# doing now.
launcher-ask-starting = Avvio di { $agent }…
launcher-ask-starting-agent = Avvio dell’agente…
launcher-ask-thinking = Ragionamento…
launcher-ask-writing = Scrittura…
launcher-ask-running = Esecuzione di { $tool }…
launcher-ask-working = In corso…
launcher-ask-sending = Invio del messaggio successivo…
# The agent asked for permission; its answers are the rows under the field.
launcher-ask-waiting = In attesa di una risposta qui sotto
# Ask mode: the line under the status naming the agent and the mode it is in.
# The agent is shown as a handle, like "@Claude"; the mode's name follows in a
# pill of its own, and the hint after it, only when the agent has more than one
# mode. Keep the hint's brackets: they hold it apart from the mode.
launcher-ask-agent = @{ $agent }
launcher-ask-mode-hint = (Shift+Tab per cambiare)
# Ask mode: a tool call the agent made, in the log. { $tool } is the command or
# file, as the agent names it.
launcher-ask-step-running = ▸ { $tool }
launcher-ask-step-done = ✓ { $tool }
launcher-ask-step-failed = ✗ { $tool }
launcher-ask-step-denied = Negato: { $tool }
# Ask mode: under a request in the log, what became of it.
launcher-ask-queued = In coda
launcher-ask-cancelled = Annullata
launcher-ask-failed = Non riuscita: { $error }
# Ask mode, when the agent service is not running to take a request.
launcher-ask-unreachable = Il servizio degli agenti non è in esecuzione
# Ask mode: the agent asked the person something (a choice, a value, a link to
# open). The rows under the field are the answers; these are their labels.
launcher-input-yes = Sì
launcher-input-no = No
launcher-input-continue = Continua
launcher-input-skip = Salta questa
launcher-input-decline = Non rispondere
launcher-input-open-link = Apri il link
# Sends a request that only asked to open a link.
launcher-input-done = Fine
launcher-input-send = Invia risposte
# Beside an option the agent suggests.
launcher-input-suggested = Suggerita
# What the empty field says while it takes the answer.
launcher-input-type-answer = La tua risposta…
launcher-input-type-number = Un numero…
launcher-input-type-other = Oppure una risposta tua…
# In the log, above a question when the agent asked several.
launcher-input-progress = Domanda { $current } di { $total }
# In the log, a question already answered, and its answer.
launcher-input-answer = { $question }: { $answer }
launcher-input-skipped = Saltata
# In the log, under a request nobody answered the usual way.
launcher-input-declined = Rifiutata
launcher-input-dismissed = Ignorata
launcher-input-unanswered = Senza risposta
# In the log, under a question, when the answer typed can’t be taken.
launcher-input-error-empty = Serve una risposta
launcher-input-error-number = Serve un numero
launcher-input-error-integer = Serve un numero intero
launcher-input-error-min = Almeno { $min }
launcher-input-error-max = Al massimo { $max }
launcher-input-error-short = Caratteri: almeno { $min }
launcher-input-error-long = Caratteri: al massimo { $max }
launcher-input-error-pick-min = Scelte: almeno { $min }
launcher-input-error-pick-max = Scelte: al massimo { $max }

# The badge on a result row, saying what kind of thing it is. Very short —
# it sits in a small pill beside the result.
launcher-badge-app = App
launcher-badge-window = Finestra
launcher-badge-calc = Calc


## Agent service

## The dialog otto-agents puts up when an agent asks to use a tool. The
## sentence is composed by the service and drawn by the islands.

# { $agent } is the agent's name; { $action } one of the phrases below.
agents-permission-title = { $agent } vuole { $action }
# What the tool does, by kind. Each completes "{ $agent } wants to …".
agents-permission-read = leggere un file
agents-permission-edit = modificare un file
agents-permission-delete = eliminare un file
agents-permission-move = spostare un file
agents-permission-search = cercare
agents-permission-execute = eseguire un comando
agents-permission-fetch = recuperare contenuti dal web
agents-permission-switch-mode = cambiare il suo funzionamento
agents-permission-tool = usare uno strumento
# The dialog's body: the session's folder, as ~/… when it is under home.
agents-permission-in-folder = in { $folder }
# The dialog's own words for the answer buttons, chosen by the option's kind
# rather than the agent's label, which the agent could word misleadingly.
agents-permission-allow = Consenti
agents-permission-allow-always = Consenti sempre
agents-permission-reject = Rifiuta
agents-permission-reject-always = Non consentire mai
# The button that hands the question to the Ask window instead.
agents-permission-open-in-ask = Apri in Ask
# The same button for a session started in Preview about a file: the
# question opens there, beside the file. Use the app's name as in its menu entry.
agents-permission-open-in-preview = Apri in Studio


## Emoji picker

# What the search field says when empty.
emoji-search = Cerca emoji…
# Shown in the grid when nothing matches what was typed.
emoji-no-results = Nessuna emoji trovata
# The section and tab titles. These are Unicode's own category names, and
# the CLDR translations of them are the reference where one exists.
emoji-group-recent = Recenti
emoji-group-smileys = Faccine ed emozioni
emoji-group-people = Persone e corpo
emoji-group-nature = Animali e natura
emoji-group-food = Cibo e bevande
emoji-group-travel = Viaggi e luoghi
emoji-group-activities = Attività
emoji-group-objects = Oggetti
emoji-group-symbols = Simboli
emoji-group-flags = Bandiere


## Login, lock and authentication
##
## The greeter, the lock screen, and the panel both of them draw. Text that
## arrives from PAM or greetd at runtime is not here: those localise
## themselves, and restating them would be guessing at another program's words.
# Button under the login/lock card, offered only while the fingerprint reader
# is being waited on: it abandons the finger and asks for a password instead.
# The button sizes itself to the text, but it sits on a card 380pt wide — keep
# it to roughly 20 characters so it does not overhang.
auth-enter-password = Inserisci password

# Stands in for the person's name above the field when nobody has been
# identified yet — the greeter before a username is typed. Drawn 22pt bold and
# centred on a 380pt card; two or three words at most.
auth-sign-in = Accedi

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
greeter-prompt-username = Nome utente

# Label above the input field once a password is what is being asked for.
# Replaces the username label in the same place, same width.
greeter-prompt-password = Password

# Label above the field during the pause between the username being submitted
# and the login service asking its first question. It replaces the prompt, so
# it must fit the same one-line slot. Ends in an ellipsis: work is in progress.
greeter-prompt-authenticating = Autenticazione…

# Status line under the field: the login service (greetd) could not be reached
# or stopped responding mid-login. { $error } is the operating system's own
# error text and arrives in English. The line is clipped, not wrapped, so keep
# the part before the error short.
greeter-error-service-unavailable = Servizio di accesso non disponibile: { $error }

# Status line under the field: the login service closed the connection while a
# login was in progress. The screen has returned to the username field.
greeter-error-service-gone = Servizio di accesso interrotto

# Status line under the field: the session was asked to start and the login
# screen is still here several seconds later, so the session did not launch.
# { $session } is the session's own name from its .desktop file ("Otto",
# "GNOME") and is never translated.
greeter-error-session-did-not-start = { $session } non è stato avviato

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the session starts. One short line.
greeter-status-authenticated = Autenticato

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
greeter-status-place-finger = Appoggia il dito sul lettore

# As above, for a swipe reader rather than one you rest a finger on.
greeter-status-swipe-finger = Fai scorrere il dito sul lettore

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names, in the middle of the sentence
# — reorder the line freely, but keep it to the same one clipped line. The
# lock screen says the same thing in lock-status-*-named-finger; the two are
# separate keys because the two screens are separate places.
greeter-status-place-named-finger = Appoggia { $finger } sul lettore
greeter-status-swipe-named-finger = Fai scorrere { $finger } sul lettore

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
greeter-status-no-match = Impronta non riconosciuta

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
greeter-status-waiting-for-reader = In attesa del lettore di impronte…

# Replaces the input field entirely once the login has succeeded and the
# session is being launched. Centred on the card, one short line.
greeter-status-starting-session = Avvio della sessione…

# Status line under the field: the system refused the suspend request from the
# login screen (a policy decision, not a failure). One short line.
greeter-power-suspend-denied = Sospensione non consentita

# As above, for the restart request.
greeter-power-restart-denied = Riavvio non consentito

# As above, for the shut down request.
greeter-power-shutdown-denied = Arresto non consentito

# Status line under the field: the suspend request could not be run at all —
# the system tool behind it is missing or failed to launch. One short line.
greeter-power-suspend-failed = Sospensione non riuscita

# As above, for the restart request.
greeter-power-restart-failed = Riavvio non riuscito

# As above, for the shut down request.
greeter-power-shutdown-failed = Arresto non riuscito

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
lock-status-authenticated = Autenticato

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
lock-status-place-finger = Appoggia il dito sul lettore

# As above, for a swipe reader rather than one you rest a finger on.
lock-status-swipe-finger = Fai scorrere il dito sul lettore

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names below, in the middle of the
# sentence — reorder the line freely, but keep it to the same one clipped line.
lock-status-place-named-finger = Appoggia { $finger } sul lettore
lock-status-swipe-named-finger = Fai scorrere { $finger } sul lettore

# The ten fingers a fingerprint reader can ask for by name, as they appear
# inside the two lines above and nowhere else. Lower case, no article: the
# sentence supplies it. If the local grammar needs an article or a possessive
# glued to the name, move it out of the sentence and into these instead.
auth-finger-left-thumb = il pollice sinistro
auth-finger-left-index = l'indice sinistro
auth-finger-left-middle = il medio sinistro
auth-finger-left-ring = l'anulare sinistro
auth-finger-left-little = il mignolo sinistro
auth-finger-right-thumb = il pollice destro
auth-finger-right-index = l'indice destro
auth-finger-right-middle = il medio destro
auth-finger-right-ring = l'anulare destro
auth-finger-right-little = il mignolo destro

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
lock-status-no-match = Impronta non riconosciuta

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
lock-status-waiting-for-reader = In attesa del lettore di impronte…

# Status line under the field: the lock screen could not work out whose
# session it is locking, so there is no account to authenticate against.
# Rare, and not recoverable from the lock screen. One line.
lock-error-no-user = Nessun utente da autenticare

# Status line under the field: the authentication stack stopped answering
# part-way through an attempt. The card offers another try afterwards.
lock-error-service-failed = Servizio di autenticazione interrotto

# Status line under the field: the account name of the locked session cannot
# be used for authentication (it contains something the stack rejects).
lock-error-invalid-user = Nome utente non valido

# Status line under the field: the authentication stack could not be started
# at all, so no password can be checked.
lock-error-unavailable = Autenticazione non disponibile

# Status line under the field: an attempt failed and the authentication stack
# gave no reason. { $status } is its numeric result code, shown so a support
# request has something to quote; do not translate it.
lock-error-auth-failed = Autenticazione non riuscita ({ $status })

# Status line under the field: the system refused the suspend request from the
# lock screen (a policy decision, not a failure). One short line.
lock-power-suspend-denied = Sospensione non consentita

# As above, for the restart request.
lock-power-restart-denied = Riavvio non consentito

# As above, for the shut down request.
lock-power-shutdown-denied = Arresto non consentito

# Status line under the field: the suspend request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
# The line is clipped, not wrapped, so keep the part before the error short.
lock-power-suspend-failed = Sospensione non riuscita: { $error }

# As above, for the restart request.
lock-power-restart-failed = Riavvio non riuscito: { $error }

# As above, for the shut down request.
lock-power-shutdown-failed = Arresto non riuscito: { $error }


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
peek-fact-kind = Tipo
# Column heading for the file's size on disk. Max ~12 characters.
peek-fact-size = Dimensione
# Column heading for an image's or a video's pixel dimensions. Max ~12 characters.
peek-fact-dimensions = Dimensioni
# Column heading for a video's or an audio track's running time. Max ~12 characters.
peek-fact-duration = Durata
# Column heading for an image's total pixel count, in megapixels. Max ~12 characters.
peek-fact-pixels = Pixel
# Column heading for a PDF's page count. Max ~12 characters.
peek-fact-pages = Pagine
# Column heading for a PDF's document title, taken from the document itself.
# Max ~12 characters.
peek-fact-title = Titolo
# Column heading for a song's performer, from its ID3 tags. Max ~12 characters.
peek-fact-artist = Artista
# Column heading for a song's album, from its ID3 tags. Max ~12 characters.
peek-fact-album = Album
# Column heading for a song's year of release, from its ID3 tags. Max ~12 characters.
peek-fact-year = Anno

# Subtitle of the card for a file that is zero bytes long. Shown under the
# file's name in place of its type.
peek-empty-file = File vuoto
# Subtitle for an image with too many pixels to decode safely. Its real
# dimensions are still listed below it.
peek-image-too-large = Troppo grande per l’anteprima
# The value beside "Pixels" on that card. $count is a whole number of
# megapixels.
peek-megapixels = { $count } megapixel
# Subtitle for a PDF when no page rasteriser is installed. $packages is a
# comma-separated list of package names — pdftoppm's package and so on — and
# is not translated. Wraps to two lines if it has to.
peek-pdf-install-rasteriser = Installa uno di questi: { $packages } — per vedere le pagine
# Which page of a PDF the panel is showing, in the corner of its title strip.
# $page and $pages are whole numbers. Very little room — keep it to a few
# characters, and drop the word for "page" if the language can.
peek-page-of = { $page } / { $pages }


## Preview — chat

# The chat field beside a file in Preview, before anything is typed.
# $name is the file's name.
preview-chat-placeholder = Chiedi su { $name }
# Shown in the empty chat beside a file, until something is asked.
preview-chat-empty = Chiedi a un agente di questo file, o di modificarlo.
# Over the chat field in Preview, when marks drawn on the file will go with
# the next message. $marks lists their numbers ("1, 2"); $count is how many.
preview-chat-marks = { $count ->
    [one] Il segno { $marks } parte con il tuo messaggio
   *[other] I segni { $marks } partono con il tuo messaggio
}


## Peek — listings
##
## A folder or an archive is previewed as a list of what is inside, with one
## summary line under it.

# Summary line for a folder with nothing in it.
peek-empty-folder = Cartella vuota
# Summary line for a folder or archive: how many entries it holds. Hidden
# entries are counted.
peek-item-count =
    { $count ->
        [one] { $count } elemento
        [many] { $count } elementi
       *[other] { $count } elementi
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
peek-error-not-previewable = non è un file di cui si possa mostrare l’anteprima
# The file's metadata could not be read.
peek-error-stat-file = impossibile leggere i dati del file: { $error }
# The file's bytes could not be read. Also used by the text previewer.
peek-error-read-file = impossibile leggere il file: { $error }
# The file cannot be rewound, so it cannot be identified and then read.
peek-error-not-seekable = il file non consente il riposizionamento
# The worker refused to parse the file because it could not confine itself
# first. Parsing an untrusted file uncontained is not something Otto does.
peek-error-sandbox = impossibile isolare il visualizzatore: { $error }

# Image previewer.
peek-error-read-image = impossibile leggere l’immagine: { $error }
# The bytes are an image format this build has no decoder for.
peek-error-image-unsupported = non è un’immagine che questa build sappia decodificare
peek-error-image-no-size = l’immagine non dichiara alcuna dimensione
peek-error-image-decode = l’immagine non si è decodificata: { $error }
peek-error-image-readback = impossibile rileggere l’immagine decodificata

# SVG previewer. "the drawing" means the SVG, as distinct from a photograph.
peek-error-read-drawing = impossibile leggere il disegno: { $error }
peek-error-drawing-parse = impossibile analizzare il disegno
peek-error-drawing-surface = nessuna superficie su cui visualizzarlo
peek-error-drawing-readback = impossibile rileggere il disegno

# Text previewer: the bytes are not text in UTF-8 or in Latin-1.
peek-error-not-text = questo file non è testo in nessuna codifica che si sappia leggere

# PDF previewer.
peek-error-read-document = impossibile leggere il documento: { $error }
peek-error-page-readback = impossibile leggere la pagina generata

# Folder listing.
peek-error-read-folder = impossibile leggere la cartella

## The worker process itself failed. "the previewer" is the separate program
## that parses the file; a person never sees it by name anywhere else, so
## describing it as "the previewer" rather than naming it is deliberate.

peek-error-previewer-missing = impossibile trovare il visualizzatore: { $error }
peek-error-previewer-start = impossibile avviare il visualizzatore: { $error }
peek-error-previewer-no-output = il visualizzatore non ha prodotto nulla
peek-error-previewer-unreadable = il visualizzatore ha prodotto qualcosa di illeggibile
peek-error-previewer-failed = il visualizzatore si è interrotto: { $error }
# The worker was still going after the deadline and was killed.
peek-error-timeout = questo file ha richiesto troppo tempo per l’anteprima

## Islands
##
## The dynamic island: the small dark bubble at the top of the screen that
## grows into a notification card, and the permission dialogs the portal
## raises through it. Space is very tight — a card is about 320 px wide and
## 64 px tall, drawn at 9–13 px.


## Islands — notification card

islands-music-elsewhere = In riproduzione su un altro dispositivo
islands-dictation = In ascolto…
islands-dictation-sending = Invio…
islands-dictation-needs-model = Per dettare serve un modello
islands-dictation-needs-model-body = Fai clic per scaricarne uno in Impostazioni

# The button that dismisses a notification card. Drawn inside a fixed 40 px
# column at 9 px, so it must fit in roughly 7 characters — a shorter word is
# better than a truer one here.
islands-close = Chiudi

# Age of a notification, shown at the bottom right of its card. Under a
# minute old.
islands-elapsed-just-now = adesso
# Age of a notification between one minute and an hour old. $count is whole
# minutes. English abbreviates hard ("5m ago") because there is no room for
# more; keep it to about 7 characters.
islands-elapsed-minutes = { $count } min fa
# Age of a notification an hour or more old. $count is whole hours. Same
# width constraint as above.
islands-elapsed-hours = { $count } h fa


## Islands — permission dialogs
##
## Default button labels for a dialog raised by the desktop portal — screen
## sharing, file access. An application may supply its own labels instead, in
## which case these are not used. Buttons are side by side and narrow: one
## word each.

# Grants the request outright, when the dialog asks nothing else.
islands-dialog-allow = Consenti
# Grants the request when the dialog also asks the person to choose something
# — which screen to share, for instance — so it carries them onward rather
# than simply consenting.
islands-dialog-continue = Continua
# Refuses the request.
islands-dialog-deny = Nega


## Islands — agents' questions
##
## An agent (Claude, say) asking the person something: one question a page,
## with the options as rows beneath it. The dialog owns these words, not the
## agent — only the question and its options come from the agent itself.
## Buttons sit side by side and narrow: one word each.

# Sends the answers back to the agent, on the last (or only) question.
islands-dialog-answer = Rispondi
# Leaves every question unanswered and lets the agent carry on without them.
islands-dialog-skip = Salta
# Goes on to the next question, keeping what has been picked so far. Shown in
# the place of "Answer" until the last question.
islands-dialog-next = Avanti
# Goes back to the question before. A small button at the top-left corner; the
# chevron pointing back is drawn, so the word alone belongs here.
islands-dialog-back = Indietro
# Which question of how many this is: a caption on its own line between the
# options and the buttons, shown whenever there is more than one question.
islands-dialog-page = { $current } di { $total }
# Under a question that takes any number of answers, where the rows are
# toggles rather than a single choice. No full stop: it is a hint, not a
# sentence of instructions.
islands-dialog-multi-hint = Più risposte possibili


## Accessibility
##
## Spoken by a screen reader, never drawn on screen, so these are the only
## strings in the catalogue with no width limit — say the whole thing rather
## than abbreviating. They name parts of the desktop a sighted person
## recognises by shape: read them as answers to "what is this?".

a11y-dock = Dock
a11y-app-running = In esecuzione
a11y-app-not-running = Non in esecuzione
a11y-app-switcher = Selettore di applicazioni
a11y-windows = Finestre
a11y-workspaces = Scrivanie
a11y-untitled-window = Finestra senza titolo
a11y-menu-bar = Barra dei menu
a11y-status = Stato
a11y-tray-item = Elemento { $number }
a11y-notifications = Notifiche
a11y-categories = Categorie
a11y-search-settings = Cerca nelle impostazioni
a11y-results = Risultati
a11y-settings = Impostazioni
a11y-preview = Anteprima
a11y-preview-page = Anteprima, pagina { $page } di { $pages }
a11y-preview-pages = Anteprima, { $pages } pagine
a11y-preview-shortened = Anteprima, abbreviata

## The Photos view

files-view-photos = Foto
files-photos-day = { $weekday } { $day } { $month }
files-photos-day-year = { $weekday } { $day } { $month } { $year }
files-photos-undated = Senza data
files-photos-other = Altri file
files-photos-summary = { $images }, { $folders }
files-photos-images =
    { $count ->
        [one] 1 immagine
       *[other] { $count } immagini
    }
files-photos-folders =
    { $count ->
        [one] 1 cartella
       *[other] { $count } cartelle
    }

files-weekday-sun = Domenica
files-weekday-mon = Lunedì
files-weekday-tue = Martedì
files-weekday-wed = Mercoledì
files-weekday-thu = Giovedì
files-weekday-fri = Venerdì
files-weekday-sat = Sabato

files-month-long-jan = gennaio
files-month-long-feb = febbraio
files-month-long-mar = marzo
files-month-long-apr = aprile
files-month-long-may = maggio
files-month-long-jun = giugno
files-month-long-jul = luglio
files-month-long-aug = agosto
files-month-long-sep = settembre
files-month-long-oct = ottobre
files-month-long-nov = novembre
files-month-long-dec = dicembre
files-photos-month = { $month } { $year }
files-photos-folders-title = Cartelle
files-photos-group-day = Raggruppa per giorno
files-photos-group-month = Raggruppa per mese
files-photos-group-none = Nessun raggruppamento
files-photos-info-kind = Immagine { $format }
files-photos-info-copied = Copiato
files-photos-info-dimensions = Dimensioni
files-photos-info-modified = Modificato
files-photos-info-taken = Scattata
files-photos-info-where = Posizione
files-photos-info-camera = Fotocamera
files-photos-info-lens = Obiettivo
files-photos-info-exposure = Esposizione
files-photos-info-location = Luogo
files-photos-info-many =
    { $count ->
        [one] 1 elemento
       *[other] { $count } elementi
    }


## otto-authorize — the panel that asks for the password before a sensitive setting changes.
## The reason line is composed by Otto from the setting and the value asked for; { $value } is the program or options, quoted.

authorize-cancel = Annulla
authorize-error-failed = Autenticazione non riuscita
authorize-path-in = { $name } (in { $dir })
polkit-unknown-program = Un programma sconosciuto

## Settings › Privacy: what apps were allowed, read from xdg-permission-store.

settings-pane-notifications = Notifiche
notifications-do-not-disturb = Non disturbare
notifications-do-not-disturb-detail = Le nuove notifiche vanno direttamente nella loro pila senza aprirsi, a meno che non siano urgenti
notifications-show-in-top-bar = Mostra nella barra in alto
notifications-show-in-top-bar-detail = Una campanella con un menu per attivare e disattivare Non disturbare
notifications-group-apps = App
notifications-apps-none = Nessuna app ha ancora inviato notifiche
notifications-delivery-banners = Banner
notifications-delivery-stack-only = Solo pila
notifications-delivery-off = Disattivate

privacy-applies-to-unsandboxed = vale per tutte le app fuori da una sandbox
privacy-app-unsandboxed = App fuori da una sandbox
privacy-decision-allow = Consenti
privacy-decision-ask = Chiedi
privacy-decision-deny = Non consentire
privacy-forget = Dimentica
privacy-group-screen = Condivisione dello schermo
privacy-reading = Lettura…
privacy-remembered-by = ricordato da { $desktop }
privacy-remote-desktop = Controlla mouse e tastiera e vede lo schermo
privacy-reset = Ripristina
privacy-screencast = Registra lo schermo
privacy-screencast-monitor = Registra lo schermo { $screen }
privacy-screencast-window = Registra una finestra
privacy-screen-none = Nessuna app risulta autorizzata a condividere lo schermo
privacy-screenshot = Cattura schermate
privacy-screenshot-allowed = Cattura schermate senza chiedere
privacy-screenshot-denied = Non può catturare schermate
privacy-store-unavailable = Impossibile leggere cosa è stato consentito alle app
privacy-store-unavailable-detail = L’archivio dei permessi (xdg-permission-store, parte di xdg-desktop-portal) non è disponibile
settings-pane-privacy = Privacy

screencast-picker-remember = Ricorda per { $app }

## Users pane

settings-pane-account = Utenti
settings-account-picture = Immagine
settings-account-picture-detail = Mostrata nelle schermate di accesso e di blocco
settings-account-choose-picture = Scegli un'immagine
settings-account-picture-unreadable = Otto non riesce a leggere questo file come immagine
settings-account-full-name = Nome completo
settings-account-name = Nome account
settings-account-type = Tipo di account
settings-account-type-administrator = Amministratore
settings-account-type-standard = Standard
settings-account-no-accountsservice = Non modificabile qui: AccountsService non è in esecuzione
settings-account-not-permitted = Il sistema non ha consentito questa modifica
settings-group-password = Password
settings-account-current-password = Password attuale
settings-account-new-password = Nuova password
settings-account-confirm-password = Conferma nuova password
settings-account-change-password = Cambia password
settings-account-change-password-ellipsis = Cambia password…
settings-account-password-detail = Serve per accedere, sbloccare lo schermo e approvare le modifiche
settings-account-password-changing = Modifica della password…
settings-account-password-changed = Password modificata
settings-account-password-missing = Inserisci la password attuale e una nuova
settings-account-password-mismatch = Le nuove password non coincidono
settings-account-password-same = La nuova password è uguale a quella attuale
settings-account-password-wrong-current = La password attuale non è corretta
settings-account-password-failed = Non è stato possibile cambiare la password
settings-account-reset-password-ellipsis = Reimposta password…
settings-account-reset-detail = Imposta una nuova password per questo account
settings-account-working = In attesa del sistema…
settings-users-you = { $kind } · Tu
settings-users-reset-title = Reimposta la password di { $name }
settings-users-reset-action = Reimposta password
settings-users-add-title = Aggiungi utente
settings-users-add-action = Aggiungi utente
settings-users-delete-title = Eliminare { $name }?
settings-users-delete-body = Non potrà più accedere. La sua cartella home viene conservata.
settings-users-delete-action = Elimina utente
settings-users-invalid-name = I nomi account iniziano con una lettera minuscola e usano solo a–z, 0–9, - e _
settings-users-name-taken = Esiste già un account con questo nome
settings-users-password-missing = Inserisci una password per l'account

## Impostazioni › Dettatura

settings-pane-dictation = Dettatura
settings-dictation-intro = La voce viene scritta in un campo di testo e riconosciuta su questo computer. Ctrl+D detta nel launcher, Ctrl+Alt+M nelle altre app. Senza un campo di testo attivo, le parole vanno ad Ask.
settings-dictation-model = Modello
settings-dictation-model-missing = { $name } non è ancora scaricato ({ $size }). Scaricalo per iniziare a dettare.
settings-dictation-models = Modelli
settings-dictation-models-checking = Verifica…
settings-dictation-models-unavailable = Il servizio vocale, otto-stt, non è installato o non si è avviato.
settings-dictation-download = Scarica
settings-dictation-cancel = Annulla
settings-dictation-use = Usa
settings-dictation-remove = Rimuovi
settings-dictation-show = Mostra
settings-dictation-hide = Nascondi
settings-dictation-more-models = Altri { $count } modelli
settings-dictation-fewer-models = Meno modelli
settings-dictation-more-models-detail = Per altre lingue, o più grandi e precisi.
settings-dictation-in-use = In uso
settings-dictation-downloading = Download… { $done } di { $total }
settings-dictation-download-failed = Il download non è terminato: { $error }
settings-dictation-language = Lingua
settings-dictation-language-auto = Automatica
settings-dictation-language-detail = La lingua parlata. I modelli multilingue la riconoscono da soli in Automatica.
settings-dictation-sounds = Suoni
settings-dictation-sounds-detail = Un suono quando il microfono si apre e un altro quando si chiude
settings-dictation-caps-lock = Detta con Bloc Maiusc
settings-dictation-caps-lock-detail = Bloc Maiusc avvia e ferma la dettatura invece di bloccare le maiuscole. La sua spia è accesa mentre la dettatura ascolta
settings-dictation-caps-lock-remapped = Le opzioni della tastiera danno già un altro compito a Bloc Maiusc, quindi resta quello
settings-dictation-autostart = Avvia la dettatura all'accesso
settings-dictation-autostart-detail = Avvia otto-dictate con la sessione, come la barra in alto. Vale dal prossimo accesso

## Studio — menus and the keyboard shortcuts sheet

studio-menu-file = File
studio-menu-edit = Modifica
studio-menu-marks = Segni
studio-menu-view = Vista
studio-menu-help = Aiuto
studio-close = Chiudi finestra
studio-undo = Annulla
studio-redo = Ripeti
studio-copy = Copia
studio-select-all = Seleziona tutto
studio-pen = Indica all'agente
studio-show-marks = Mostra segni
studio-delete-mark = Elimina l’ultimo segno
studio-zoom-in = Ingrandisci
studio-zoom-out = Riduci
studio-zoom-fit = Adatta alla finestra
studio-previous-page = Pagina precedente
studio-next-page = Pagina successiva
studio-sidebar = Mostra pagine
studio-chat = Mostra chat
studio-shortcuts = Scorciatoie da tastiera
studio-sheet-document = Documento
studio-sheet-chat = Chat
studio-sheet-scroll = Scorri
studio-sheet-page = Schermata successiva
studio-sheet-ends = Inizio e fine
studio-sheet-zoom-pointer = Zoom sul puntatore
studio-sheet-stop = Posa la penna
studio-sheet-send = Invia
studio-sheet-dictate = Detta
studio-sheet-stop-agent = Ferma l’agente
studio-sheet-to-document = Torna al documento
studio-sheet-cmd = Cmd funziona ovunque come Ctrl
# Toggle: the strip of tools that fill in and mark up a PDF, written into
# the file itself.
studio-markup = Strumenti di markup
# Writes a PDF's form and markup changes over the file.
studio-save = Salva
# Saves the PDF under another name or in another folder, and carries on with that file.
studio-save-as = Salva con nome…
# The save dialog's title.
studio-save-as-title = Salva una copia
studio-open-title = Apri in Studio
studio-open-filter-all = Immagini e documenti
studio-open-filter-pictures = Immagini
studio-pick-hint = Scegli un file da aprire
# The line under the file's name in the header: how many pages it has.
studio-subtitle-pages =
    { $count ->
        [one] { $count } pagina
       *[other] { $count } pagine
    }
# The same line, while the file holds changes not yet saved.
studio-subtitle-edited = Modificato
# Asked when a window with unsaved changes is closed. $name is the file's name.
studio-close-title = Salvare le modifiche a “{ $name }”?
studio-close-body = Se non le salvi, le modifiche vanno perse.
studio-close-discard = Non salvare
studio-close-cancel = Annulla
# Asked when saving would replace changes made to the file by another app
# since it was opened. $name is the file's name.
studio-changed-title = “{ $name }” è cambiato sul disco
studio-changed-body = Salvando, le modifiche fatte altrove vengono sostituite.
# Saves over the file anyway, replacing the changes made elsewhere.
studio-changed-overwrite = Salva comunque
# Shown when a PDF's changes couldn't be written; the reason follows on its
# own line. $name is the file's name.
studio-save-failed-title = Impossibile salvare “{ $name }”
studio-save-failed-body = Salva una copia altrove per tenere le modifiche.
# Deletes the highlight, drawing, text or signature selected on the page.
studio-delete-selection = Elimina selezione
studio-sheet-next-field = Campo successivo del modulo
# The card a signature is drawn on, once, before it is placed on a PDF.
studio-signature-title = Disegna la firma
studio-signature-hint = Firma sopra la linea
studio-signature-clear = Cancella
studio-signature-cancel = Annulla
studio-signature-done = Fine
studio-menu-markup = Markup
studio-markup-select = Seleziona
studio-markup-highlight = Evidenzia
studio-markup-underline = Sottolinea
studio-markup-strike-out = Barra
studio-markup-draw = Disegna
studio-markup-text = Testo
studio-markup-signature = Firma
studio-new-signature = Disegna nuova firma…
studio-signature-from-photo = Scatta una foto…
studio-manage-signatures = Gestisci firme…
studio-signature-row = Firma { $number }
studio-photo-title = Firma da una foto
studio-photo-hint = Firma su carta bianca e tienila davanti alla fotocamera.
studio-photo-asking = Richiesta della fotocamera…
studio-photo-starting = Avvio della fotocamera…
studio-photo-no-camera = Nessuna fotocamera trovata
studio-photo-refused = Studio non può usare la fotocamera
studio-photo-failed = La fotocamera ha smesso di funzionare
studio-photo-picture-failed = Impossibile aprire l'immagine
studio-photo-result-empty = Qui compare la tua firma
studio-photo-contrast = Contrasto
studio-photo-choose = Scegli un'immagine…
studio-photo-use = Usa
studio-photo-open-title = Scegli un'immagine della tua firma
studio-manage-title = Le tue firme
studio-manage-empty = Ancora nessuna firma
studio-manage-delete = Elimina

## Network: the top bar's indicator, its password dialog, and the Settings pane

settings-pane-network = Rete
settings-network-reading = Lettura della rete…
settings-network-unavailable = NetworkManager non è in esecuzione
settings-network-unavailable-detail = Otto mostra e cambia la rete tramite NetworkManager. Avvialo, o usa gli strumenti del tuo servizio di rete.
settings-network-wifi = Wi-Fi
settings-network-wifi-hard-blocked = Disattivato dall’interruttore wireless del computer
settings-network-wifi-soft-blocked = Disattivato dalla modalità aereo. Attivare il Wi-Fi la termina.
settings-network-current = Rete
settings-network-not-connected = Non connesso
settings-show-network = Mostra lo stato della rete nella barra superiore
settings-show-sound = Mostra l’audio nella barra superiore
settings-group-network-status = Stato
settings-group-network-known = Reti conosciute
settings-network-kind-wifi = Wi-Fi
settings-network-kind-ethernet = Ethernet
settings-network-kind-vpn = VPN
settings-network-state-connected = Connesso
settings-network-state-connecting = Connessione…
settings-network-state-disconnecting = Disconnessione…
settings-network-state-disconnected = Non connesso
settings-network-state-unplugged = Cavo scollegato
settings-network-state-off = Disattivato
settings-network-state-failed = Connessione non riuscita
settings-network-ipv4 = Indirizzo IPv4
settings-network-router = Router
settings-network-dns = Server DNS
settings-network-ipv6 = Indirizzo IPv6
settings-network-hardware-address = Indirizzo hardware
settings-network-limited = Connesso, ma internet non è raggiungibile. Forse una pagina di accesso attende nel browser.
settings-network-known-none = Nessuna rete salvata
settings-network-known-detail = Accedi automaticamente
settings-network-known-in-use = In uso · Accedi automaticamente
settings-network-forget = Dimentica
settings-group-network-connection = Connessione
settings-network-signal = Segnale
settings-network-signal-weak = Debole
settings-network-signal-fair = Discreto
settings-network-signal-good = Buono
settings-network-signal-excellent = Ottimo
settings-network-band = Banda
settings-network-band-value = { $band }, canale { $channel }
settings-network-link-rate = Velocità del collegamento
settings-network-security = Sicurezza
settings-network-security-open = Nessuna
settings-network-security-wpa2 = WPA2 Personal
settings-network-security-wpa3 = WPA3 Personal
settings-network-security-enterprise = WPA Enterprise
settings-network-bssid = Punto di accesso
settings-group-network-tcpip = TCP/IP — { $name }
settings-group-network-options = Opzioni — { $name }
settings-network-mac-wifi = Indirizzo Wi-Fi privato
settings-network-mac-wired = Indirizzo privato
settings-network-mac-off = No
settings-network-mac-stable = Fisso per questa rete
settings-network-mac-random = Cambia nel tempo
settings-network-mac-unset = Predefinito
settings-network-mac-preserve = Quello del dispositivo
settings-network-mac-detail = Vale dalla prossima connessione
settings-network-metered = Connessione a consumo
settings-network-metered-detail = Le app che lo controllano rimandano i download grandi
settings-network-metered-auto = Automatico
settings-network-metered-on = Sì
settings-network-metered-off = No
settings-network-metered-now = A consumo
settings-network-metered-yes = Sì
settings-network-metered-guessed = Sì (presunto)
settings-network-password = Password
settings-network-password-show = Mostra…
settings-network-password-detail = Vederla o condividerla con un codice QR
settings-network-password-reading = Lettura della password…
settings-network-password-not-stored = La password non è salvata con questa rete, quindi non si può mostrare
settings-network-password-enterprise = Questa rete accede con un account, quindi non c'è una password da condividere
settings-network-password-denied = Non è permesso leggere la password di questa rete
settings-network-share-body = Inquadra il codice con la fotocamera di un telefono per collegarti a questa rete.
settings-network-share-open = Questa rete non ha password. Inquadra il codice con la fotocamera di un telefono per collegarti.
settings-network-share-too-long = Nome e password sono troppo lunghi per stare in un codice.
settings-network-share-done = Fine
settings-network-settings-for = Impostazioni di
settings-network-configure-ipv4 = Configura IPv4
settings-network-configure-ipv6 = Configura IPv6
settings-network-method-dhcp = Automaticamente (DHCP)
settings-network-method-auto = Automaticamente
settings-network-method-dhcp-only = Automaticamente, solo DHCP
settings-network-method-manual = Manualmente
settings-network-method-link-local = Solo link-local
settings-network-method-shared = Condividi questa connessione
settings-network-method-off = Disattivato
settings-network-router-v6 = Router IPv6
settings-network-address-detail-v4 = Con il prefisso, come 192.168.1.20/24
settings-network-address-detail-v6 = Con il prefisso, come fd00::20/64
settings-group-network-dns = DNS
settings-network-dns-auto = DNS automatico
settings-network-dns-auto-detail = Interroga anche i server offerti dalla rete
settings-network-dns-detail = Interrogati per primi. Separali con virgole.
settings-network-dns-search = Domini di ricerca
settings-network-dns-search-detail = Aggiunti ai nomi senza punto. ~dominio instrada soltanto.
settings-network-dns-in-use = Server in uso
settings-network-changes = Modifiche
settings-network-revert = Ripristina
settings-network-apply = Applica
settings-network-unsaved = Non ancora applicate
settings-network-applying = Applicazione…
settings-network-apply-failed = NetworkManager ha rifiutato la modifica: { $reason }
settings-network-error-no-address = { $family } è impostato su Manualmente ma non ha un indirizzo.
settings-network-error-bad-address = { $family }: «{ $value }» non è un indirizzo con prefisso.
settings-network-error-bad-router = { $family }: «{ $value }» non è un indirizzo di router.
settings-network-error-address-v4 = Un indirizzo IPv4 non è ancora completo.
settings-network-error-address-v6 = Un indirizzo IPv6 non è ancora completo.
settings-network-error-bad-dns = «{ $value }» non è un indirizzo di server DNS.
settings-network-error-bad-domain = «{ $value }» non è un nome di dominio.
settings-network-ethernet-no-profile = Nessuna connessione via cavo salvata. Collegato un cavo, NetworkManager ne crea una.
settings-group-network-vpn = VPN
settings-network-vpn-none = Nessuna connessione VPN
settings-network-vpn-add = Aggiungi una VPN
settings-network-vpn-add-detail = Un file .conf di WireGuard o .ovpn di OpenVPN
settings-network-vpn-import = Importa…
settings-network-vpn-import-title = Importa una VPN
settings-network-vpn-import-filter = Configurazioni VPN
settings-network-vpn-import-unknown = Si possono importare solo file .conf di WireGuard e .ovpn di OpenVPN
settings-network-vpn-import-failed = Non importato: { $reason }
settings-network-vpn-import-no-nmcli = Non importato: nmcli non è installato
bar-network-wifi = Wi-Fi
bar-network-wifi-hard-blocked = Wi-Fi — disattivato dall’interruttore wireless
bar-network-wifi-soft-blocked = Disattivato dalla modalità aereo
bar-network-connecting = { $name } — connessione…
bar-network-secured = Protetta
bar-network-joining = Connessione…
bar-network-join-failed = Impossibile connettersi
bar-network-none-found = Nessuna rete trovata
bar-network-other = Altre reti
bar-network-ethernet-connected = Ethernet — connesso
bar-network-ethernet-connecting = Ethernet — connessione…
bar-network-ethernet-unplugged = Ethernet — cavo scollegato
bar-network-ethernet-disconnected = Ethernet — non connesso
bar-network-disconnect = Disconnetti da «{ $name }»
bar-network-settings = Impostazioni di rete…
bar-network-join-other = Accedi a un’altra rete…
bar-network-ethernet-connected-speed = Ethernet — connesso, { $speed }
bar-network-channel = canale { $channel }

## Top bar — sound
##
## The speaker in the top bar and the menu under it.

# Captions over the menu's groups: where sound plays, where it is recorded
# from, and the apps playing.
bar-sound-output = Uscita
bar-sound-input = Ingresso
bar-sound-apps = App
# Screen-reader names of the sliders. $app is an app's name, e.g. Firefox.
bar-sound-output-volume = Volume di uscita
bar-sound-input-volume = Volume di ingresso
bar-sound-app-volume = Volume di { $app }
# Screen-reader names of the round mute buttons beside the sliders.
bar-sound-mute-output = Silenzia l’uscita
bar-sound-mute-input = Silenzia l’ingresso
bar-sound-mute-app = Silenzia { $app }
bar-sound-app-output-default = Predefinita
bar-sound-app-follow-default = Segui la predefinita
bar-sound-app-output = Uscita di { $app }
# Beside each output and input, in the shortcut column: what kind of device
# it is. Virtual is one made in software, such as a mix or an effect.
bar-sound-kind-bluetooth = Bluetooth
bar-sound-kind-usb = USB
bar-sound-kind-hdmi = HDMI
bar-sound-kind-virtual = Virtuale
bar-sound-kind-built-in = Integrato
bar-sound-kind-airplay = AirPlay
# The menu's last row, which opens the Mixer app.
bar-sound-open-mixer = Apri il mixer…
bar-sound-recording = In registrazione
bar-sound-recording-stop-dictation = Interrompi la dettatura
bar-sound-recording-dictation-settings = Impostazioni dettatura…
# What a screen reader calls the indicator. $percent is a whole number and
# $device the output's name.
bar-sound-label = Audio, { $percent }%, { $device }
bar-sound-label-muted = Audio disattivato, { $device }
bar-sound-label-none = Audio, nessuna uscita
bar-sound-label-recording = Microfono in uso da { $apps }
bar-join-title = Accedi a «{ $name }»
bar-join-body = Inserisci la password di questa rete Wi-Fi.
bar-join-body-wep = Inserisci la chiave WEP di questa rete Wi-Fi.
bar-join-body-retry = La password non è stata accettata. Inseriscila di nuovo.
bar-join-hidden-title = Accedi a una rete nascosta
bar-join-hidden-body = Inserisci il nome della rete e come è protetta.
bar-join-name = Nome della rete
bar-join-password = Password
bar-join-show-password = Mostra password
bar-join-security-none = Nessuna
bar-join-cancel = Annulla
bar-join-join = Accedi
bar-network-label-disconnected = Rete: non connessa
bar-network-label-off = Rete: Wi-Fi disattivato
bar-network-label-hard-blocked = Rete: Wi-Fi disattivato dall’interruttore wireless
bar-network-label-connecting = Rete: connessione
bar-network-label-wired = Rete: via cavo, connessa
bar-network-label-wifi = Wi-Fi: connesso a { $name }, segnale { $signal }
bar-network-label-limited = { $state }, senza internet
bar-network-signal-weak = debole
bar-network-signal-fair = discreto
bar-network-signal-good = buono
bar-network-signal-excellent = ottimo
schema-topbar-show-network-label = Mostra lo stato della rete
schema-topbar-show-network-description = L’indicatore Wi-Fi e via cavo nella barra superiore, con un menu per accedere a una rete. Presente dove è in esecuzione NetworkManager.
schema-topbar-show-sound-label = Mostra l’audio
schema-topbar-show-sound-description = L’altoparlante nella barra superiore, con un menu per il volume, l’uscita e l’ingresso, e le app che riproducono audio. Presente dove è in esecuzione PipeWire.
schema-topbar-show-notifications-label = Mostra le notifiche
schema-topbar-show-notifications-description = Una campanella nella barra superiore, con un menu per Non disturbare e le impostazioni delle notifiche.
schema-notifications-do-not-disturb-label = Non disturbare
schema-notifications-do-not-disturb-description = Le nuove notifiche vanno nella loro pila senza aprirsi, tranne quelle urgenti.

## otto-mixer: the PipeWire graph as a patchbay (Graph), and the sound
## server's rate and buffer size (Engine). A card is about 220 px wide; the
## toolbar and the banner share one line with their buttons.

audio-title = Mixer
audio-window-title = Mixer di Otto — { $pane }
audio-pane-graph = Grafo
audio-pane-engine = Motore
audio-no-server-title = Il server audio non è in esecuzione
audio-no-server-body = Il mixer si collegherà appena PipeWire si avvia.
audio-no-server-start = Avvia PipeWire
audio-graph-empty = Niente da mostrare con questi filtri
audio-filter-audio = Audio
audio-filter-midi = MIDI
audio-filter-video = Video
# Zooms the canvas so every card is in view.
audio-fit = Adatta
# The toolbar's key to the wires: solid ones are kept by the audio service.
audio-legend-saved = Salvati
audio-legend-unsaved = Non salvati
# Headings over the canvas's default columns.
audio-column-sources = Sorgenti
audio-column-between = Effetti e dispositivi virtuali
audio-column-destinations = Destinazioni
audio-column-midi-video = MIDI e video
# The title bar's readout of the engine, e.g. "48 kHz · 256 · 5.3 ms".
audio-readout = { $rate } · { $frames } · { $ms } ms
# Saves every link on the canvas so the audio service puts them back.
audio-save-routing = Salva routing
# On the selected wire.
audio-save-link = Salva link
audio-forget-link = Dimentica
audio-remove-link = Rimuovi
audio-service-down = I link salvati non vengono mantenuti mentre il servizio audio è spento.
audio-service-start = Avvia servizio
# The sidebar's foot: whether the audio service is keeping saved links.
audio-service-on = Il servizio audio è attivo
audio-service-off = Il servizio audio è spento
# What a card stands for, under its name.
audio-role-playing = Riproduce audio
audio-role-recording = Registra
audio-role-output-device = Dispositivo di uscita
audio-role-input-device = Dispositivo di ingresso
audio-role-virtual-output = Uscita virtuale
audio-role-virtual-input = Ingresso virtuale
audio-role-airplay = Altoparlante AirPlay
audio-role-duplex = Ingresso e uscita
audio-role-midi = MIDI
audio-role-video = Video
audio-role-other = Altro
# A folded row with more channels than fit, e.g. "8 channels".
audio-channels = { $count } canali
# A sink's monitor ports folded into one row, e.g. "Monitor FL FR".
audio-monitor = Monitor { $channels }
audio-state-running = In esecuzione
audio-state-idle = Inattivo
audio-state-suspended = Sospeso
audio-state-error = Errore
audio-state-creating = Avvio
audio-detail-app = App
audio-detail-class = Classe multimediale
audio-detail-state = Stato
# How saved links name this node across plugs and restarts.
audio-detail-identity = Salvato come
# Over the details panel's name.
audio-detail-selected = Selezione
audio-detail-format = Formato
audio-detail-latency = Latenza
audio-detail-delay = Ritardo
# A channel count in the format, e.g. "F32 · 48 kHz · 2 ch".
audio-detail-channels = { $count ->
    [one] { $count } canale
    [many] { $count } canali
   *[other] { $count } canali
}
audio-detail-links = Link
audio-detail-no-links = Nessun link
# A connection the audio service keeps.
audio-detail-saved = Salvato
# Saves one connection, from the details panel.
audio-save = Salva
# Connections past the ones listed, e.g. "3 more".
audio-detail-more-links = altri { $count }
# The node's raw PipeWire properties, folded away, e.g. "Properties (42)".
audio-detail-properties-count = Proprietà ({ $count })
audio-engine-title = Motore
audio-engine-rate = Frequenza di campionamento
audio-engine-rate-auto = { $rate }, scelta dal motore
audio-engine-rate-forced = { $rate }, impostata qui
# Lets the engine pick the value itself.
audio-engine-auto = Auto
# A sample rate, e.g. "48 kHz" or "44.1 kHz".
audio-khz = { $value } kHz
audio-engine-quantum = Dimensione del buffer
# Under the buffer tiles, e.g. "Default 1024, from 32 to 2048 frames".
audio-engine-quantum-range-short = Predefinito { $default }, da { $min } a { $max } frame
audio-engine-intro = Quanto spesso il server audio entra in funzione e quanto suono elabora ogni volta.
audio-engine-latency-now = Latenza attuale
# e.g. "256 frames at 48000 Hz"
audio-engine-frames-at = { $frames } frame a { $rate } Hz
# A value forced in this app rather than left to the engine.
audio-engine-set-here = Impostato qui
audio-engine-rate-note = I flussi a frequenze diverse vengono ricampionati.
# Milliseconds, alone after a large number, and with one.
audio-ms = ms
audio-ms-value = { $ms } ms
# A rate in a tight control, e.g. "48k" or "44.1k".
audio-khz-short = { $value }k
audio-engine-reset = Ripristina
audio-engine-note = Le modifiche si applicano subito. Il servizio audio le ripristina quando il server audio si riavvia.
audio-pane-devices = Dispositivi
audio-devices-title = Dispositivi
audio-devices-intro = Le modifiche si applicano subito e il server audio le ricorda.
audio-devices-empty = Nessun dispositivo audio
# Row labels on a device's card.
audio-devices-profile = Profilo
audio-devices-codec = Codec
audio-devices-output-port = Porta di uscita
audio-devices-input-port = Porta di ingresso
# Where the device's volume is set: on its own hardware mixer, or in software.
audio-devices-volume = Controllo volume
audio-devices-volume-hardware = Hardware
audio-devices-volume-software = Software
# When output and input differ, e.g. "Output: Hardware · Input: Software".
audio-devices-volume-output = Uscita: { $control }
audio-devices-volume-input = Ingresso: { $control }
# A port with nothing plugged in, e.g. "Headphones (unplugged)".
audio-devices-unplugged = { $port } (scollegato)
# Under a Bluetooth device's codecs.
audio-devices-codec-note = Cambiare codec interrompe l’audio per un attimo.
# Beside a device's name: the channels it records and plays now, e.g. "2 in · 2 out".
audio-devices-inputs = { $count ->
    [one] { $count } ingresso
    [many] { $count } ingressi
   *[other] { $count } ingressi
}
audio-devices-outputs = { $count ->
    [one] { $count } uscita
    [many] { $count } uscite
   *[other] { $count } uscite
}
# Beside a device's name when its profile is Off.
audio-devices-off = Spento
# What a device is, under its name.
audio-devices-kind-bluetooth = Dispositivo Bluetooth
audio-devices-kind-bluetooth-headphones = Cuffie Bluetooth
audio-devices-kind-bluetooth-headset = Auricolare Bluetooth
audio-devices-kind-bluetooth-speaker = Altoparlante Bluetooth
audio-devices-kind-usb = Audio USB
audio-devices-kind-built-in = Audio integrato
audio-devices-kind-other = Scheda audio

# The AirPlay speakers card under the device cards: a switch that has the
# audio service look for AirPlay speakers on the network.
audio-airplay-title = Altoparlanti AirPlay
audio-airplay-intro = Riproduci su altoparlanti e ricevitori AirPlay della rete.
audio-airplay-service-down = Gli altoparlanti AirPlay compaiono solo mentre il servizio audio è attivo.
# { $package } is a package name, such as pipewire-zeroconf.
audio-airplay-missing-module = AirPlay richiede { $package }, che non è installato.
# The command is typed as is; keep it untranslated.
audio-airplay-missing-avahi = AirPlay richiede Avahi per trovare gli altoparlanti. Per attivarlo: systemctl enable --now avahi-daemon
audio-airplay-searching = Ricerca di altoparlanti nella rete…
# Beside a speaker that's playing now; the others say audio-airplay-tag.
audio-airplay-playing = In riproduzione
audio-airplay-tag = AirPlay
audio-airplay-delay = Gli altoparlanti AirPlay suonano con circa 2 secondi di ritardo, quindi non restano sincronizzati con i video.
# The value of the Delay fact in the Graph's details panel.
audio-airplay-delay-short = Circa 2 s, via rete

## otto-mixer — Virtual devices: outputs, inputs and loopbacks the audio
## service makes. The cards are about 260 px wide; the form's labels sit in a
## column of about 78 px.

audio-pane-virtual = Dispositivi virtuali
audio-virtual-title = Dispositivi virtuali
audio-virtual-intro = Uscite, ingressi e loopback creati dal servizio audio. Le app li vedono come qualsiasi altro dispositivo.
audio-virtual-service-down = I dispositivi virtuali esistono solo mentre il servizio audio è attivo.
audio-virtual-new-heading = Nuovo dispositivo virtuale
audio-virtual-name = Nome
# Greyed out in the empty name field.
audio-virtual-name-placeholder = Mix per lo stream, Ingresso chiamate…
audio-virtual-kind = Tipo
audio-virtual-channels = Canali
audio-virtual-add = Aggiungi
audio-virtual-kind-output = Uscita
audio-virtual-kind-input = Ingresso
# Plays what reaches its input straight out of its output.
audio-virtual-kind-loopback = Loopback
audio-virtual-about-output = Le app ci riproducono come in un altoparlante. Ciò che riproducono esce dal suo monitor, perché un’altra app lo registri.
audio-virtual-about-input = Le app registrano da qui come da un microfono. In Grafo ci si può collegare qualsiasi cosa.
audio-virtual-about-loopback = Passa l’ingresso direttamente all’uscita. Parte senza link: i due lati si collegano in Grafo.
# Channel layouts. 5.1 and 7.1 are surround layouts; keep the numbers.
audio-virtual-mono = Mono
audio-virtual-stereo = Stereo
audio-virtual-quad = Quad
audio-virtual-surround-51 = 5.1
audio-virtual-surround-71 = 7.1
audio-virtual-made-heading = Dispositivi
audio-virtual-none = Ancora nessun dispositivo virtuale
# Under a device's name, e.g. "Output · Stereo".
audio-virtual-card-kind = { $kind } · { $channels }
# The service runs but the device has not appeared yet.
audio-virtual-state-waiting = In creazione
audio-virtual-state-no-service = Creato all’avvio del servizio audio
audio-virtual-rename = Rinomina
audio-virtual-remove = Rimuovi
audio-virtual-save-name = Salva
audio-virtual-cancel = Annulla
# Example devices the offscreen preview shows when none are saved.
audio-virtual-sample-output = Mix per lo stream
audio-virtual-sample-input = Ingresso chiamate
audio-virtual-sample-loopback = Monitor microfono

# The Graph section's view switch, in its toolbar: cards and wires, a grid
# of sources against destinations, or one row per path the sound takes.
audio-view-patchbay = Patchbay
audio-view-matrix = Matrice
audio-view-lanes = Corsie
# The matrix's top-left corner: rows are where sound comes from, columns
# where it goes.
audio-matrix-corner = Da ↓ · A →
# Over the Lanes view, which shows links but does not make them.
audio-lanes-note = Ogni corsia segue il suono da dove parte a dove arriva. I link si creano in Patchbay o in Matrice.
audio-lanes-empty = Nessun link con questi filtri
## otto-mixer — Effects: equalisers, limiters, compressors and noise
## suppression the audio service hosts, each sitting on a device. The list
## beside the editor is about 230 px wide; band cards are about 130 px wide.

audio-pane-effects = Effetti
audio-effects-service-down = Gli effetti esistono solo mentre il servizio audio è attivo.
# List headings, shown in small capitals.
audio-effects-outputs = Effetti in uscita
audio-effects-inputs = Effetti in ingresso
audio-effects-none = Ancora nessuno
audio-effects-new = Nuovo effetto
# Under an effect's name in the list, e.g. "Equaliser · Headphones".
audio-effects-caption = { $kind } · { $place }
# The list caption of an effect that is switched off.
audio-effects-caption-off = { $caption } · Spento
# Where an effect that sits on another effect is, e.g. "after Headphone EQ".
audio-effects-after = dopo { $name }
audio-effects-kind-equaliser = Equalizzatore
audio-effects-kind-limiter = Limiter
audio-effects-kind-compressor = Compressore
audio-effects-kind-noise = Riduzione del rumore
audio-effects-about-equaliser = Modella il suono con un massimo di dieci bande, o con un profilo per cuffie di AutoEQ.
audio-effects-about-limiter = Tiene i picchi sotto un tetto, così niente supera il livello che hai impostato.
audio-effects-about-compressor = Uniforma i passaggi forti e quelli deboli, per un ascolto costante.
audio-effects-about-noise = Toglie il rumore di fondo da una voce. Per i microfoni.
audio-effects-kind-voice = Pulizia voce
audio-effects-about-voice = Toglie quello che suonano gli altoparlanti, così gli altri non sentono la propria voce, e a scelta il rumore costante, i clic della tastiera, il rimbombo e il volume irregolare. Per i microfoni.
audio-effects-kind-speaker = Correzione altoparlanti
audio-effects-about-speaker = Regola gli altoparlanti con un file di risposta all’impulso, come la taratura fornita dal produttore di un portatile. Può prima tagliare i bassi.
# A kind whose plugin is missing, in the new effect form. $package is a
# distribution package name; keep it as it is.
audio-effects-missing = Richiede { $package }, che non è installato
# Over an effect whose plugin is missing.
audio-effects-missing-made = Questo effetto richiede { $package }, che non è installato, quindi il servizio audio non può crearlo.
audio-effects-new-heading = Nuovo effetto
# Whether the effect is for what plays (output) or what is recorded (input).
audio-effects-side = Per
audio-effects-side-output = Uscita
audio-effects-side-input = Ingresso
# The device the new effect sits on.
audio-effects-device = Dispositivo
audio-effects-no-device = Nessun dispositivo
audio-effects-add = Aggiungi effetto
audio-effects-cancel = Annulla
# Beside the switch that turns the effect on and off.
audio-effects-on = Attivo
audio-effects-remove = Rimuovi
audio-effects-import = Importa
# The equaliser's preset pop-up, showing the preset last applied.
audio-effects-preset-custom = Personalizzato
audio-effects-preset-flat = Flat
audio-effects-preset-import = Importa file AutoEQ…
# A preset imported from an AutoEQ file named after the headphones.
audio-effects-preset-autoeq = { $name } (AutoEQ)
audio-effects-import-title = Importa un profilo AutoEQ
# File dialog filters.
audio-effects-import-filter = Profili AutoEQ (ParametricEQ.txt)
audio-effects-import-all = Tutti i file
audio-effects-imported =
    { $count ->
        [one] Importata una banda.
        [many] Importate { $count } bande.
       *[other] Importate { $count } bande.
    }
audio-effects-imported-skipped =
    { $count ->
        [one] Importata una banda
        [many] Importate { $count } bande
       *[other] Importate { $count } bande
    }; { $skipped ->
        [one] un filtro è stato escluso.
        [many] { $skipped } filtri sono stati esclusi.
       *[other] { $skipped } filtri sono stati esclusi.
    }
audio-effects-import-failed = Quel file non è un profilo ParametricEQ di AutoEQ.
audio-effects-import-unreadable = Non è stato possibile leggere quel file.
# The first step of the chain line when nothing plays through the effect.
audio-effects-chain-no-apps = Nessuna app
# Heading of the frequency response curve, in small capitals.
audio-effects-response = Risposta
# The gain applied before the bands.
audio-effects-preamp = Preamp
audio-effects-band = Banda { $number }
audio-effects-band-low-shelf = Low shelf
audio-effects-band-peak = Campana
audio-effects-band-high-shelf = High shelf
audio-effects-band-low-pass = Passa-basso
audio-effects-band-high-pass = Passa-alto
# Band card rows: frequency, gain and Q (the band's width). Keep them short.
audio-effects-freq = Freq.
audio-effects-gain = Guadagno
audio-effects-q = Q
audio-effects-add-band = Aggiungi banda
audio-effects-hint = Trascina un punto sulla curva per spostare una banda; scorri sopra di esso per cambiarne la larghezza. Trascina un valore di lato per cambiarlo. Ogni modifica si sente subito.
# Units. $value is already formatted, with its sign.
audio-effects-db = { $value } dB
audio-effects-hz = { $value } Hz
audio-effects-khz = { $value } kHz
audio-effects-seconds = { $value } s
# A compression ratio, e.g. "4.0:1".
audio-effects-ratio = { $value }:1
audio-effects-percent = { $value } %
audio-effects-param-input-gain = Guadagno in ingresso
audio-effects-param-limit = Tetto
audio-effects-param-release = Rilascio
audio-effects-param-threshold = Soglia
audio-effects-param-ratio = Rapporto
audio-effects-param-attack = Attacco
audio-effects-param-knee = Knee
audio-effects-param-makeup = Guadagno make-up
# How sure noise suppression must be that it hears a voice before it lets
# sound through.
audio-effects-param-voice-threshold = Soglia voce
# How long sound keeps going through after the voice stops.
audio-effects-param-grace = Hold
audio-effects-param-strength = Intensità
audio-effects-param-rumble = Taglia il rimbombo
audio-effects-param-auto-gain = Uniforma il volume
audio-effects-param-clicks = Clic della tastiera
audio-effects-level-in = Microfono
audio-effects-level-out = Pulito
audio-effects-listen = Ascolta
audio-effects-listen-hint = Usa le cuffie, o il microfono sente sé stesso
# Noise suppression's Cleaned row: whether it lets the mic through.
audio-effects-gate-open = Microfono aperto
audio-effects-gate-closed = Muto
# Tips under the noise suppression and voice cleanup controls.
audio-effects-hint-strength = Abbassala per far tornare un po' di suono della stanza se la voce sembra troppo elaborata.
audio-effects-hint-threshold = Quanto deve essere sicuro che stai parlando prima di aprire il microfono. Resta in silenzio e alzala finché Pulito non dice Muto; abbassala se le prime parole vengono tagliate.
audio-effects-hint-grace = Quanto resta aperto il microfono dopo che smetti di parlare. Alzalo se la fine delle parole viene tagliata.
audio-effects-hint-cleaned = La parte grigia è il suono tolto.
# Example effects the offscreen preview shows when none are saved.
audio-effects-sample-eq = EQ cuffie
audio-effects-sample-mic = Pulizia microfono
audio-effects-sample-preset = WH-1000XM5 (AutoEQ)
# Speaker correction: the impulse response file it plays through, and
# Choose File… to pick one.
audio-effects-impulse = Risposta all’impulso
audio-effects-impulse-none = Ancora nessuna, il suono passa invariato
audio-effects-choose-file = Scegli file…
audio-effects-impulse-title = Scegli una risposta all’impulso
# File dialog filter.
audio-effects-impulse-filter = Risposte all’impulso (.irs, .wav, .flac)
audio-effects-impulse-failed = Non è stato possibile copiare quella risposta all’impulso.
# $file is the impulse response's file name.
audio-effects-impulse-gone = { $file } manca dalla cartella dati di Otto, quindi il servizio audio non può creare questo effetto. Scegli di nuovo il file.
# A switch and a frequency slider: sound below the frequency is cut.
audio-effects-param-highpass = Taglia i bassi sotto
audio-effects-param-output-gain = Guadagno in uscita
# Importing an EasyEffects output preset into a speaker correction.
audio-effects-import-easyeffects = Importa preset EasyEffects…
audio-effects-easyeffects-title = Importa un preset EasyEffects
# File dialog filter.
audio-effects-easyeffects-filter = Preset EasyEffects (.json)
audio-effects-easyeffects-failed = Quel file non è un preset di uscita EasyEffects con un convolutore.
# $file is the impulse response the preset names.
audio-effects-easyeffects-find-kernel = La risposta all’impulso del preset, { $file }, non si trova accanto. Sceglila per completare l’importazione.
audio-effects-easyeffects-stopped = Importazione interrotta: il preset richiede la sua risposta all’impulso.
audio-effects-easyeffects-imported = Preset importato con { $file }.
audio-effects-easyeffects-imported-limiter = Preset importato con { $file }, seguito da un limiter.
# $imported is one of the two lines above; $skipped lists the preset's
# effects this one doesn't do, from the names below.
audio-effects-easyeffects-skipped = { $imported } Saltato: { $skipped }.
audio-effects-ee-bass-enhancer = potenziatore dei bassi
audio-effects-ee-multiband-compressor = compressore multibanda
audio-effects-ee-stereo-tools = strumenti stereo
audio-effects-ee-limiter = limiter
audio-effects-ee-filter = filtro

audio-pane-mixer = Mixer
audio-pane-status = Stato
audio-sidebar-advanced = Avanzate
audio-status-line-on = Servizio audio attivo
audio-status-line-off = Servizio audio spento
audio-status-short-device-missing = { $device } non è collegato
audio-status-short-no-output = { $app } non ha un'uscita
audio-status-short-dropouts = Interruzioni su { $device }
audio-status-short-clipping = { $name } satura
audio-status-line-more = { $first } +{ $count }
audio-kind-hdmi = HDMI
audio-kind-virtual = Virtuale
audio-mixer-title = Mixer
audio-mixer-intro = Dove suona l'audio, a che volume, e quali app lo usano.
audio-mixer-service-down = Le regole delle app e l'abbassamento durante le chiamate funzionano solo mentre il servizio audio è attivo.
audio-mixer-outputs = Uscite
audio-mixer-apps = App in riproduzione
audio-mixer-inputs = Ingressi
audio-mixer-calls-heading = Durante le chiamate
audio-mixer-no-tuning = Nessuna taratura
audio-mixer-tuning-off = { $name } (spento)
audio-mixer-used-by = Usato da { $apps }
audio-mixer-not-used = Nessuna app registra da qui
audio-mixer-no-outputs = Nessuna uscita trovata
audio-mixer-no-inputs = Nessun ingresso trovato
audio-mixer-nothing-playing = Al momento non suona niente.
audio-mixer-follow-default = Segui la predefinita
audio-mixer-default-output = Predefinita ({ $name })
audio-mixer-always-here = Riproduci sempre { $app } qui
audio-mixer-calls-lower = Quando un'app usa il microfono, abbassa le altre app al
audio-status-title = Stato
audio-effects-not-in-use = Non in uso
audio-devices-details = Profilo, codec e porte
audio-devices-sound = Suono
audio-devices-sound-intro = Come suona questa uscita, per ogni app che la usa.
audio-devices-tuning = Taratura
audio-devices-compare = Confronta
audio-devices-loudness = Volume percepito
audio-devices-protect = Evita la distorsione
audio-devices-tuning-none = Nessuna
audio-devices-tuning-edit = Modifica…
audio-devices-tuning-new = Nuovo equalizzatore
audio-devices-tuning-new-name = EQ { $device }
audio-devices-compare-off = Spenta
audio-devices-compare-on = Tarato
audio-devices-bt-title = Miglior suono o microfono
audio-devices-bt-about = Via Bluetooth, le cuffie danno il suono migliore solo a microfono spento. Il profilo auricolare accende il microfono, ma il suono scende a qualità telefonica.
audio-devices-bt-best = Miglior suono
audio-devices-bt-headset = Auricolare con microfono
audio-devices-bt-switch = Passa all'auricolare quando una chiamata ha bisogno del microfono, poi torna indietro
audio-status-intro = Cosa richiede la tua attenzione, e dove va l'audio in questo momento.
audio-status-worth-a-look = Da controllare
audio-status-nothing = Niente richiede la tua attenzione.
audio-status-playing = In riproduzione
audio-status-facts = In breve
audio-status-service-off = Il servizio audio è spento, quindi regole, effetti e collegamenti salvati non vengono mantenuti.
audio-status-rule-missing = { $app } deve suonare su { $device }, che non è collegato.
audio-status-stream-missing = { $app } è stato mandato a un dispositivo non collegato.
audio-status-dropouts =
    { $count ->
        [one] 1 interruzione su { $device } negli ultimi 10 minuti.
       *[other] { $count } interruzioni su { $device } negli ultimi 10 minuti.
    }
audio-status-raise-buffer = Usa { $frames } campioni
audio-status-boost = { $name } alza fino a { $db } dB, quindi i passaggi forti possono distorcere.
audio-status-lower-preamp = Abbassa il preamp di { $db } dB
audio-status-not-playing-anywhere = Non ancora collegato
audio-status-fact-dropouts = Interruzioni, ultimi 10 minuti
audio-status-dropouts-count = { $count }
audio-status-fact-delay = Ritardo
audio-status-delay = { $ms } ms ({ $frames } campioni a { $rate })
audio-status-fact-service = Servizio audio
audio-status-service-is-on = Attivo
audio-status-service-is-off = Spento
audio-status-fact-airplay = AirPlay
audio-status-airplay-off = Spento
audio-status-airplay-no-module = Acceso, ma il modulo AirPlay di PipeWire non è installato
audio-status-airplay-no-avahi = Acceso, ma Avahi non è attivo
audio-status-airplay-found =
    { $count ->
        [0] Acceso, cerca altoparlanti
        [one] Acceso, 1 altoparlante trovato
       *[other] Acceso, { $count } altoparlanti trovati
    }
audio-virtual-recording-mix = Mix per registrare
audio-virtual-recording-mix-add = Mix per registrare
audio-virtual-hears-none = Non sente ancora niente. Le app compaiono qui mentre suonano.
audio-engine-low-latency = Bassa latenza


## Sleep, hibernate, restart and shut down

settings-sleep = Modalità stop
settings-sleep-detail = Per inattività, coperchio, pulsante di accensione e voci Stop dei menu
settings-sleep-detail-hibernate = Per inattività, coperchio, pulsante di accensione e voci Stop dei menu. Iberna dopo { $duration } in stop
settings-sleep-detail-hibernate-unknown = Per inattività, coperchio, pulsante di accensione e voci Stop dei menu. Iberna dopo un po’ in stop, deciso dal sistema
settings-sleep-detail-no-hibernate = Questo computer non può ibernare, quindi va in sospensione
settings-group-plugged-in = Con alimentatore
settings-group-on-battery = A batteria
settings-group-sleep = Stop
settings-screen-off-after = Spegni lo schermo dopo
settings-sleep-after = Stop dopo
settings-hibernate-after = Iberna dopo
settings-choice-sleep-suspend = Sospensione
settings-choice-sleep-suspend-then-hibernate = Sospensione, poi ibernazione
settings-choice-sleep-hibernate = Ibernazione
bar-otto-sleep = Stop
bar-otto-hibernate = Iberna
bar-otto-restart = Riavvia…
bar-otto-shut-down = Spegni…
bar-restart-title = Riavviare adesso?
bar-restart-body = Quello che non hai salvato nelle app andrà perso.
bar-restart-grant = Riavvia
bar-shutdown-title = Spegnere adesso?
bar-shutdown-body = Quello che non hai salvato nelle app andrà perso.
bar-shutdown-grant = Spegni
schema-power-management-sleep-label = Modalità stop
schema-power-management-sleep-description = Come va in stop il computer: quando è inattivo, alla chiusura del coperchio, dal pulsante di accensione e dai pulsanti di stop. Tenendo premuto Cmd su un pulsante di stop iberna, o sospende se qui c’è Ibernazione.
schema-power-management-hibernate-delay-label = Iberna dopo
schema-power-management-hibernate-delay-description = Quanto resta in stop il computer prima di ibernare, quando Modalità stop è Sospensione, poi ibernazione.
schema-power-management-ac-lock-label = Blocca dopo
schema-power-management-ac-lock-description = Secondi senza attività prima che la sessione si blocchi con l’alimentatore. 0 non blocca mai.
schema-power-management-ac-screen-off-label = Spegni gli schermi dopo
schema-power-management-ac-screen-off-description = Secondi senza attività prima che gli schermi si spengano con l’alimentatore. 0 mai.
schema-power-management-ac-sleep-label = Stop dopo
schema-power-management-ac-sleep-description = Secondi senza attività prima che il computer vada in stop con l’alimentatore, come indicato in Modalità stop. 0 mai.
schema-power-management-battery-lock-label = Blocca dopo
schema-power-management-battery-lock-description = Secondi senza attività prima che la sessione si blocchi a batteria. 0 non blocca mai.
schema-power-management-battery-screen-off-label = Spegni gli schermi dopo
schema-power-management-battery-screen-off-description = Secondi senza attività prima che gli schermi si spengano a batteria. 0 mai.
schema-power-management-battery-sleep-label = Stop dopo
schema-power-management-battery-sleep-description = Secondi senza attività prima che il computer vada in stop a batteria, come indicato in Modalità stop. 0 mai.
greeter-power-hibernate-denied = Ibernazione non consentita
greeter-power-hibernate-failed = Ibernazione non riuscita
lock-power-hibernate-denied = Ibernazione non consentita
lock-power-hibernate-failed = Ibernazione non riuscita: { $error }
