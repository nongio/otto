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

common-open = Ouvrir
common-save = Enregistrer
common-cancel = Annuler
common-add = Ajouter
common-remove = Retirer
common-quit = Quitter
common-cut = Couper
common-copy = Copier
common-paste = Coller
common-rename = Renommer
common-delete = Supprimer
common-replace = Remplacer
common-move = Déplacer


## Dock
##
## The dock's context menus. "Dock" is a product noun and stays untranslated.
## A tick prefixes the label when the setting is on; it is part of the string
## so the tick and the text can be reordered together if a language needs it.

dock-auto-hide = Masquage automatique
dock-auto-hide-on = ✓ Masquage automatique
dock-magnification = Grossissement
dock-magnification-on = ✓ Grossissement
dock-position-bottom = Bas
dock-position-bottom-on = ✓ Bas
dock-position-left = Gauche
dock-position-left-on = ✓ Gauche
dock-position-right = Droite
dock-position-right-on = ✓ Droite

# Shown on an app's icon when the app is not running.
dock-open = Ouvrir
# Pins an application to the dock so it stays after it quits.
dock-keep-in-dock = Garder dans le Dock
dock-keep-in-dock-on = ✓ Garder dans le Dock
dock-quit = Quitter


## Settings — pane names
##
## The sidebar of the settings application. These are short by necessity: the
## sidebar does not grow to fit them.

settings-pane-general = Général
settings-pane-appearance = Apparence
settings-pane-displays = Écrans
settings-pane-dock = Dock
settings-pane-top-bar = Barre supérieure
settings-pane-tiling = Mosaïque
settings-pane-keyboard = Clavier
settings-pane-pointing = Pavé tactile et souris
settings-pane-sound = Son
settings-pane-power = Énergie
settings-pane-lock-and-login = Verrouillage et connexion
settings-pane-search = Recherche
settings-pane-agents = Agents
settings-pane-about = À propos
settings-sidebar-search = Rechercher
settings-sidebar-search-none = Aucun réglage ne correspond à « { $query } »
settings-group-about-machine = À propos de cet ordinateur
settings-about-version-line = Version { $version }
settings-about-computer-name = Nom de l’ordinateur
settings-about-os = Système d’exploitation
settings-about-kernel = Noyau
settings-about-processor = Processeur
settings-about-memory = Mémoire
settings-about-memory-gb = { $size } Go


## Settings — General

settings-group-appearance = Apparence
settings-colour-scheme = Schéma de couleurs
settings-accent-colour = Couleur d’accentuation
settings-rounded-corners = Coins arrondis
settings-frosting = Effet givré
settings-frosting-detail = Le matériau translucide et flouté derrière le dock, la barre et les panneaux du bureau
settings-window-controls = Boutons de fenêtre
settings-maximize-button = Bouton d’agrandissement
settings-maximize-button-detail = Affiche la pastille d’agrandissement ; un double-clic sur la barre de titre agrandit de toute façon
settings-font = Police système
settings-gtk-theme = Thème GTK

settings-group-desktop = Bureau
settings-background-colour = Couleur d’arrière-plan
settings-background-image = Image d’arrière-plan
settings-background-image-detail = Choisie via le sélecteur de fichiers du portail de bureau
settings-background-layout = Ajustement
settings-background-zoom = Zoom
settings-background-position-x = Position horizontale
settings-background-position-y = Position verticale
settings-background-position-detail = Ou clique sur la partie de l’image à garder visible
settings-desktop-widget = Widget d’arrière-plan
settings-desktop-widget-needs-ewwii = Nécessite ewwii, qui n’est pas installé
# { $folder } is a path such as ~/.config/otto/widgets/ewwii.
settings-desktop-widget-detail = Dessiné par ewwii. Ajoute tes propres widgets dans { $folder }
# Stands in for the wallpaper thumbnail when the file cannot be decoded.
settings-background-image-unavailable = Impossible à afficher
settings-show-desk = Afficher les fichiers sur le bureau
settings-show-desk-detail = Les fichiers du dossier Bureau, derrière les fenêtres

settings-group-desk = Bureau
settings-group-side-canvas = Canevas latéral
settings-canvas-show-in-expose = Afficher dans Exposé
settings-canvas-show-in-expose-detail = Le canevas latéral reste à droite d’Exposé. Désactivé, il s’efface tant qu’Exposé est ouvert
settings-desk-folder = Dossier
settings-desk-folder-default = Votre dossier Bureau
settings-desk-choose-folder-title = Choisir un dossier pour le bureau
settings-desk-layout = Taille et position
settings-desk-layout-edit = Modifier…
settings-desk-layout-reset = Réinitialiser
settings-desk-layout-fill = Occupe tout l’écran. Modifier affiche des poignées sur le bureau pour le placer
settings-desk-layout-placed = Placé à la main. Réinitialiser lui fait de nouveau occuper tout l’écran
settings-desk-icon-size = Taille des icônes
settings-desk-arrange = Disposition
settings-desk-arrange-grid = Grille triée
# Icons stay where they are dragged, snapped to the grid.
settings-desk-arrange-free = Libre
settings-desk-arrange-detail = Grille triée garde les icônes dans l’ordre. Libre laisse chacune là où tu la déposes, alignée sur la grille
settings-desk-overflow = Quand les icônes ne tiennent pas
settings-desk-overflow-scroll = Faire défiler
settings-desk-overflow-stack = Afficher en surimpression
settings-desk-overflow-detail = Faire défiler déplace la grille. Afficher en surimpression garde le reste dans la dernière case et l’ouvre au-dessus des fenêtres

settings-group-pointer-and-icons = Pointeur et icônes
settings-cursor-theme = Thème du curseur
settings-cursor-size = Taille du curseur
settings-icon-theme = Thème d’icônes

settings-group-app-menu = Menus des applications
settings-show-app-menu = Afficher les menus des applications
settings-show-app-menu-detail = À côté du nom de l’application active. Les applications ouvertes pendant que c’est désactivé gardent leur menu dans leur propre fenêtre

settings-group-clock = Horloge
settings-show-clock = Afficher la date et l’heure
settings-show-clock-detail = À l’extrémité droite de la barre supérieure
settings-clock-format = Format
settings-clock-format-detail = Tout format strftime convient aussi, en clock_format sous [topbar] dans le fichier de configuration
settings-clock-format-automatic = { $preview } (par défaut pour la langue)

settings-group-window-switcher = Alternateur de fenêtres
settings-follow-cursor = Afficher sur l’écran du pointeur

settings-group-language = Langue
settings-display-language = Langue d'affichage

settings-group-configuration = Configuration
settings-configuration-file = Fichier de configuration
# Shown in place of the file's path when the compositor does not answer.
settings-configuration-file-unknown = inconnu — le compositeur ne répond pas


## Settings — Displays

settings-display-active = Actif
settings-display-active-detail = Un écran inactif garde sa place dans l’agencement
settings-display-primary = Utiliser comme écran principal
settings-display-primary-detail = Le Dock et la barre se trouvent sur l’écran principal
settings-display-x-position = Position X
settings-display-y-position = Position Y
settings-display-x-position-detail = Coin supérieur gauche dans l’espace de coordonnées du bureau
settings-display-width = Largeur
settings-display-width-detail = Pixels. Une sortie headless peut avoir n’importe quelle taille
settings-display-height = Hauteur
settings-display-refresh = Fréquence de rafraîchissement
settings-display-refresh-detail = Hertz — la fréquence à laquelle une image est envoyée au flux
settings-display-resolution = Résolution
settings-display-scale = Échelle d’affichage
settings-display-scale-detail = Applicable à la prochaine connexion. Le bureau ne se réorganise pas en direct
settings-display-subpixel = Texte sous-pixel
settings-display-subpixel-detail = Rend le texte plus net sur les écrans LCD. Si les lettres ont des bords colorés, essayez BGR. Applicable à la prochaine connexion
settings-display-subpixel-vrgb = RGB vertical
settings-display-subpixel-vbgr = BGR vertical
settings-display-subpixel-off = Désactivé
settings-renderer = Moteur de rendu
settings-renderer-detail = Concerne la session ouverte depuis l’écran de connexion. Les sessions en fenêtre utilisent toujours OpenGL. Applicable à la prochaine connexion.
settings-renderer-no-vulkan-detail = Vulkan n’est pas disponible ici, Otto dessine donc avec OpenGL.
settings-renderer-windowed-detail = Les sessions en fenêtre utilisent toujours OpenGL. Ce réglage se modifie depuis une session ouverte à l’écran de connexion.

# Shown when the compositor reports no outputs at all.
settings-display-none = Aucun écran
settings-display-none-detail = Le compositeur ne pilote aucune sortie
# Under the display arrangement canvas, explaining what clicking one does.
settings-arrangement-hint = Cliquez sur un écran pour modifier ses réglages ci-dessous

settings-virtual-displays = Écrans virtuels
# $count is how many headless outputs exist. These are streamed to other
# machines rather than shown on a panel.
settings-virtual-displays-detail =
    { $count ->
        [one] { $count } sortie headless, diffusée via PipeWire. Retirer supprime celle sélectionnée
        [many] { $count } sorties headless, diffusées via PipeWire. Retirer supprime celle sélectionnée
       *[other] { $count } sorties headless, diffusées via PipeWire. Retirer supprime celle sélectionnée
    }
# Pill on a row whose setting the compositor cannot apply until it restarts.
# Kept short: it is drawn inside a badge beside the row's label.
settings-restart-required = Redémarrage requis


## Settings — Dock

settings-dock-size = Taille
settings-dock-position = Position à l’écran
settings-dock-autohide = Masquer automatiquement
settings-dock-magnification = Grossissement
settings-group-magnification-and-icons = Grossissement et icônes
settings-dock-magnification-amount = Niveau de grossissement
settings-dock-tint-icons = Teinter les icônes
settings-switcher-colorize-icons = Teinter l’alternateur
settings-dock-icon-tint = Teinte des icônes
settings-dock-icon-tint-strength = Intensité de la teinte


## Settings — Tiling

settings-tiling-intro = Un bureau en mosaïque remplit l’écran de ses fenêtres, côte à côte. Ce sont les valeurs par défaut ; un bureau peut redéfinir son espacement.
settings-tiling-decoration = Décoration en mosaïque
settings-group-tiling-gaps = Espacement
settings-tiling-inner-gap = Entre les fenêtres
settings-tiling-outer-gap = Autour des fenêtres
settings-tiling-smart-gaps = Aucun espacement pour une fenêtre seule
settings-group-tiling-keyboard = Clavier
settings-tiling-resize-step = Pas de redimensionnement
settings-group-tiling-animation = Animation
settings-tiling-layout-duration = Changement de disposition
settings-tiling-layout-bounce = Rebond de la disposition
settings-tiling-mode-duration = Passage en mosaïque
settings-tiling-mode-bounce = Rebond du mode mosaïque


## Settings — Keyboard

settings-key-repeat-delay = Délai de répétition des touches
settings-key-repeat-rate = Vitesse de répétition des touches
settings-press-and-hold-accents = Accents par appui long
settings-group-input-source = Source de saisie
settings-xkb-layout-nth = Disposition { $n }
settings-xkb-layout-default = Valeur par défaut du système
settings-xkb-layout-remove = Supprimer cette disposition
settings-xkb-layouts = Dispositions
settings-xkb-layouts-detail = Jusqu’à quatre, dans l’ordre. La session démarre avec la première.
settings-xkb-variant = Variante
settings-xkb-variant-standard = Standard
settings-xkb-switch = Changer de disposition avec
settings-xkb-switch-detail = Les touches qui passent à la disposition suivante.
settings-xkb-switch-none = Aucune
settings-xkb-show-in-bar = Afficher dans la barre
settings-xkb-options = Options
settings-group-shortcuts = Raccourcis
# Names of keys in a shortcut, shown after the modifier symbols.
key-name-ctrl = Ctrl
key-name-alt = Alt
key-name-shift = Maj
key-name-super = Super
key-name-return = Entrée
key-name-tab = Tab
key-name-page-up = Page préc.
key-name-page-down = Page suiv.
key-name-backspace = Retour arrière
key-name-delete = Suppr
key-name-home = Début
key-name-end = Fin
key-name-space = Espace
key-name-escape = Échap
key-name-brightness-up = Luminosité +
key-name-brightness-down = Luminosité −
key-name-volume-up = Volume +
key-name-volume-down = Volume −
key-name-mute = Muet
key-name-mic-mute = Micro coupé
key-name-play = Lecture
key-name-pause = Pause
key-name-next-track = Piste suivante
key-name-previous-track = Piste précédente
key-name-stop = Stop
# The shortcuts table in the Keyboard pane and its New Shortcut sheet.
settings-shortcuts-title = Raccourcis clavier
settings-shortcuts-done = OK
settings-shortcuts-row = Raccourcis clavier
settings-shortcuts-row-detail = Les touches qui ouvrent les apps, déplacent les fenêtres et plus encore.
settings-shortcuts-customise = Personnaliser…
settings-shortcuts-search = Rechercher un raccourci
# Above the shortcuts table: how a shortcut is changed.
# Where a shortcut has no keys. Lower case: it reads as a value.
settings-shortcuts-unset = aucun
settings-shortcuts-listening = Appuyez sur des touches…
settings-shortcuts-none = Aucun raccourci pour l'instant
settings-shortcuts-no-match = Rien ne correspond à cette recherche
settings-shortcuts-restore = Rétablir les valeurs par défaut
# $keys is a combination drawn as symbols, $action the label of the
# shortcut that has it now.
settings-shortcuts-conflict = { $keys } sert à « { $action } ».
settings-shortcuts-replace = Remplacer
settings-shortcuts-name = Nom
settings-shortcuts-kind-run = Lancer une commande
settings-shortcuts-kind-open = Ouvrir une app
settings-shortcuts-kind-action = Action d'Otto
settings-shortcuts-command = Commande
settings-shortcuts-app = App
settings-shortcuts-record = Enregistrer
settings-shortcuts-add-line = Ajouter
settings-shortcuts-edit = Modifier…
settings-shortcuts-choose-action = Choisir une action…
settings-shortcuts-draft-conflict = { $keys } est utilisé par « { $action } ». Ce raccourci le reprendra.
# browser, terminal, files and firefox.desktop are literal values: keep them.
# The groups the shortcuts table lists actions under.
settings-shortcuts-group-launch = Lancer
settings-shortcuts-group-windows = Fenêtres
settings-shortcuts-group-tiling = Mosaïque
settings-shortcuts-group-apps = Apps
settings-shortcuts-group-workspaces = Bureaux et Exposé
settings-shortcuts-group-capture = Capture et voix
settings-shortcuts-group-media = Médias et luminosité
settings-shortcuts-group-system = Système
settings-shortcuts-group-custom = Personnalisés
# What each shortcut does, as the shortcuts table lists it.
settings-shortcut-canvas-toggle = Afficher ou masquer le panneau latéral
settings-shortcut-close-window = Fermer la fenêtre
settings-shortcut-maximize-window = Agrandir la fenêtre
settings-shortcut-tile-left = Placer la fenêtre à gauche
settings-shortcut-tile-right = Placer la fenêtre à droite
settings-shortcut-tiling-toggle = Activer ou désactiver la mosaïque
settings-shortcut-focus-left = Aller à la tuile de gauche
settings-shortcut-focus-right = Aller à la tuile de droite
settings-shortcut-focus-up = Aller à la tuile du dessus
settings-shortcut-focus-down = Aller à la tuile du dessous
settings-shortcut-move-left = Déplacer la fenêtre à gauche
settings-shortcut-move-right = Déplacer la fenêtre à droite
settings-shortcut-move-up = Déplacer la fenêtre vers le haut
settings-shortcut-move-down = Déplacer la fenêtre vers le bas
settings-shortcut-split-horizontal = Partager la prochaine fenêtre côte à côte
settings-shortcut-split-vertical = Partager la prochaine fenêtre en hauteur
settings-shortcut-grow-width = Élargir la tuile
settings-shortcut-shrink-width = Rétrécir la tuile
settings-shortcut-grow-height = Allonger la tuile
settings-shortcut-shrink-height = Raccourcir la tuile
settings-shortcut-equalize = Égaliser les tuiles
settings-shortcut-floating-toggle = Rendre la fenêtre flottante ou en mosaïque
settings-shortcut-focus-mode-toggle = Passer des fenêtres flottantes à la mosaïque
settings-shortcut-focus-mode-toggle-detail = Déplace le clavier entre les fenêtres flottantes et celles de la mosaïque
settings-shortcut-next-app = App suivante
settings-shortcut-previous-app = App précédente
settings-shortcut-next-window = Fenêtre suivante de cette app
settings-shortcut-quit-app = Quitter l'app dans le sélecteur
settings-shortcut-quit-app-detail = Quitte l'app mise en évidence dans le sélecteur d'apps
settings-shortcut-show-all = Afficher toutes les fenêtres
settings-shortcut-show-desktop = Afficher le bureau
settings-shortcut-brightness-up = Augmenter la luminosité
settings-shortcut-brightness-down = Baisser la luminosité
settings-shortcut-volume-up = Monter le son
settings-shortcut-volume-down = Baisser le son
settings-shortcut-mute = Couper le son
settings-shortcut-play-pause = Lecture ou pause
settings-shortcut-next-track = Piste suivante
settings-shortcut-previous-track = Piste précédente
settings-shortcut-stop = Arrêter la lecture
settings-shortcut-quit = Quitter Otto
settings-shortcut-lock = Verrouiller l'écran
settings-shortcut-scale-up = Tout agrandir
settings-shortcut-scale-down = Tout réduire
settings-shortcut-rotate = Faire pivoter l'écran
settings-shortcut-decorations = Changer qui dessine les barres de titre
settings-shortcut-decorations-detail = Fait passer chaque fenêtre de sa propre barre de titre à celle d'Otto
settings-shortcut-scene-snapshot = Enregistrer un instantané de la scène
settings-shortcut-skp-snapshot = Enregistrer un instantané du rendu
settings-shortcut-launcher = Ouvrir le lanceur
settings-shortcut-find-window = Trouver une fenêtre
settings-shortcut-emoji = Sélecteur d'emoji
settings-shortcut-stash-add = Ajouter la sélection à Stash
settings-shortcut-stash-region = Ajouter une zone de l'écran à Stash
settings-shortcut-stash-send = Envoyer Stash à Ask
settings-shortcut-stash-cancel = Vider Stash
settings-shortcut-dictate = Dicter
settings-shortcut-dictate-ask = Demander à voix haute
settings-shortcut-open-terminal = Ouvrir le terminal
settings-shortcut-open-browser = Ouvrir le navigateur
settings-shortcut-open-files = Ouvrir Fichiers
# A command or app with no label of its own. $command and $app are
# literal, as the config writes them.
settings-shortcut-run = Lancer { $command }
settings-shortcut-open = Ouvrir { $app }
# $number counts from 1.
settings-shortcut-workspace = Aller au bureau { $number }
settings-shortcut-screen = Pointeur vers l'écran { $number }


## Settings — Trackpad & Mouse

settings-group-trackpad = Pavé tactile
settings-tap-to-click = Toucher pour cliquer
settings-tap-and-drag = Toucher-glisser
settings-drag-lock = Verrouillage du glissement
settings-click-method = Méthode de clic
settings-ignore-while-typing = Ignorer pendant la frappe
settings-natural-scrolling = Défilement naturel
settings-left-handed = Gaucher
settings-middle-click-emulation = Émulation du clic central
settings-group-pointer = Pointeur
settings-tracking-speed = Vitesse de suivi
settings-pointer-acceleration = Accélération
settings-scrolling-speed = Vitesse de défilement


## Settings — Sound

settings-interface-sounds = Sons de l’interface
settings-sound-theme = Thème sonore
settings-group-sound-output = Périphériques de sortie
settings-group-sound-input = Périphériques d’entrée
settings-sound-output-device = Périphérique de sortie
settings-sound-input-device = Périphérique d’entrée
settings-sound-volume = Volume
settings-sound-mute = Couper le son
settings-sound-no-outputs = Aucun périphérique de sortie
settings-sound-no-inputs = Aucun périphérique d’entrée
settings-sound-unavailable = Aucun serveur son ne répond. Le son nécessite PipeWire avec pipewire-pulse, ou PulseAudio, ainsi que pactl.
settings-sound-show = Afficher
settings-sound-view-playback = Lecture
settings-sound-view-recording = Enregistrement
settings-sound-view-configuration = Configuration
settings-sound-port = Port
settings-sound-unplugged = débranché
settings-sound-default = Utiliser par défaut
settings-sound-profile = Profil
settings-sound-no-playback = Aucune app ne joue de son
settings-sound-no-recording = Aucune app n’enregistre de son
settings-sound-no-cards = Aucune carte son


## Settings — Power

settings-manage-lid-switch = Gérer le capot
settings-manage-lid-switch-detail = Otto met l’ordinateur en veille à la fermeture du capot, à la place de logind
settings-on-lid-close = À la fermeture du capot
settings-on-lid-close-detail = Se met en veille selon le Mode veille. Reste actif avec un écran externe ou une connexion à distance
settings-on-power-button = Bouton d’alimentation


## Settings — Lock & Login

settings-group-lock = Verrouillage
settings-lock-after = Verrouiller après
settings-lock-screen = Écran de verrouillage
settings-lock-screen-detail = S’applique au prochain verrouillage de l’écran
settings-lock-screen-arguments = Arguments de l’écran de verrouillage
settings-lock-on-suspend = Verrouiller à la mise en veille
settings-group-login = Connexion
settings-greeter = Écran de connexion
settings-greeter-detail = Applicable à la prochaine connexion
settings-greeter-arguments = Arguments de l’écran de connexion
settings-group-start-at-login = Ouvrir à la connexion
settings-startup-bar = Barre supérieure
settings-startup-bar-detail = La barre en haut de l’écran
settings-startup-islands = Île dynamique
settings-startup-islands-detail = Notifications, activités et dialogues du système
settings-startup-dictate = Dictée
settings-startup-dictate-detail = La voix en texte dans n’importe quel champ
settings-startup-stash = Réserve
settings-startup-stash-detail = La carte qui rassemble ce que vous voulez demander dans Demander
settings-startup-canvas = Panneau des agents
settings-startup-canvas-detail = Le canevas latéral qu’un balayage depuis le bord droit fait apparaître
settings-startup-add = Ajouter une commande
settings-startup-add-detail = Saisissez une commande et appuyez sur Entrée. S’applique à la prochaine connexion
settings-startup-choose-title = Choisir une app ou un programme
settings-startup-filter-apps = Applications
settings-startup-filter-all = Tous les fichiers
settings-startup-xdg-detail = Les entrées de ~/.config/autostart et /etc/xdg/autostart. S’applique à la prochaine connexion
settings-startup-apps = Apps au démarrage
settings-startup-apps-otto = Otto seulement
settings-startup-apps-xdg = Otto + XDG
settings-startup-list = Apps ouvertes à la connexion
settings-startup-menu-app = App ou programme…
settings-startup-menu-command = Commande…
settings-startup-open-config = Ouvrir le fichier de configuration
settings-lock-never = Jamais
settings-value-on = Activé
settings-value-off = Désactivé
settings-value-empty = Aucun
settings-locked-by-admin = Défini par l’administrateur
settings-saved-for-everyone = Enregistré pour tous sur cet ordinateur, avec le mot de passe d’un administrateur
settings-overrides-system = Remplace le réglage du système : { $value }
settings-use-system-setting = Réinitialiser
settings-system-wide-row = Pour tous sur cet ordinateur
settings-system-wide-detail = En faire les réglages de départ de chaque utilisateur
settings-system-wide-button = Enregistrer pour tout le système…
settings-system-wide-title = Enregistrer les réglages { $pane } pour tous
settings-system-wide-body = Tous les utilisateurs de cet ordinateur partent de ces réglages. Ils peuvent les modifier pour eux-mêmes, sauf si tu les verrouilles.
settings-system-wide-lock = Empêcher les autres utilisateurs de les modifier
settings-system-wide-save = Enregistrer pour tous
settings-system-wide-waiting = En attente du mot de passe d’un administrateur…
settings-system-wide-cancelled = Rien n’a été enregistré.
settings-login-background-failed = Impossible de modifier l’arrière-plan de l’écran de connexion
settings-login-background-not-image = Ce n’est pas une image PNG, JPEG ou WebP
settings-login-background-too-large = Plus de 20 Mo
settings-images-filter = Images
# The auto-lock interval pop-up.
settings-interval-minutes =
    { $count ->
        [one] { $count } minute
       *[other] { $count } minutes
    }
settings-interval-hours =
    { $count ->
        [one] { $count } heure
       *[other] { $count } heures
    }
settings-interval-seconds =
    { $count ->
        [one] { $count } seconde
       *[other] { $count } secondes
    }


## Settings — Search
##
## The file index Files searches, which LocalSearch keeps. These rows show
## what it is doing and change what it looks at, through the [search] section
## of Otto's configuration.

settings-search-intro = Fichiers cherche dans un index de vos fichiers que LocalSearch tient à jour en arrière-plan.
# The row showing what the indexer is doing.
settings-search-index = Index des fichiers
settings-search-checking = Vérification…
# $files is already written with its digits grouped, such as 48,210.
settings-search-idle = À jour · { $files } fichiers
settings-search-idle-uncounted = À jour
# $percent is how far through the indexer is, 0 to 99.
settings-search-indexing = Indexation… { $percent } %
# $minutes is the indexer's own estimate, rounded up.
settings-search-indexing-minutes = Indexation… { $percent } % · encore environ { $minutes } min
settings-search-indexing-hours = Indexation… { $percent } % · encore environ { $hours } h
settings-search-paused = En pause
settings-search-paused-detail = L’indexeur se met en pause quand la batterie ou l’espace disque est faible, et quand une app le demande. Il reprend tout seul.
# Under a Start button. A search starts the indexer by itself too.
settings-search-stopped = Arrêté. Une recherche le démarre, ou vous pouvez le démarrer maintenant.
settings-search-start = Démarrer
settings-search-missing = Non installé
# localsearch is the package name; keep it as is.
settings-search-missing-detail = La recherche de fichiers a besoin du paquet localsearch. Installez-le, puis rouvrez cette page.
# What goes between groups of three digits in a count: 48,210. Written as
# a string so a space survives.
settings-search-digit-separator = { "\u202F" }
# The heading over the folders, switches and Re-index.
settings-search-looks-in = Ce qui est indexé
settings-search-folders = Dossiers
# The home folder, in the list of folders the index looks in.
settings-search-folder-home = Dossier personnel
settings-search-folders-none = Aucun
# The row under the folders, whose button opens a folder picker.
settings-search-add-folder = Ajouter un dossier
settings-search-choose = Choisir…
settings-search-add-folder-detail = La recherche regarde dans chaque dossier et tout ce qu’il contient
# $folder is the folder just chosen, named as the list names it.
settings-search-folder-duplicate = { $folder } est déjà dans la liste
# $folder is the folder just chosen; $parent is the listed folder it is in,
# such as Home.
settings-search-folder-covered = { $folder } est déjà cherché, car il fait partie de { $parent }
# Under Folders when the list is empty.
settings-search-folders-empty = Rien n’est indexé, la recherche ne trouvera donc aucun fichier
# The title of the folder picker.
settings-search-choose-folder-title = Choisir un dossier pour la recherche
settings-search-picker-failed = Impossible d’ouvrir le sélecteur de dossier
# Leaves out folders that hold a .git folder, which is to say code.
settings-search-skip-repos = Ignorer les dépôts de code
settings-search-skip-repos-detail = Laisse de côté tout dossier qui contient un dossier .git
settings-search-removable = Chercher sur les supports amovibles
settings-search-removable-detail = Indexe les clés USB et autres disques tant qu’ils sont branchés
settings-search-reindex = Réindexer le dossier personnel
# The button on the Re-index Home row.
settings-search-reindex-button = Réindexer
settings-search-reindex-detail = Quand les résultats semblent dépassés. Tout votre dossier personnel est vérifié à nouveau.
settings-search-reindex-asked = L’indexeur va revérifier votre dossier personnel. Ça peut prendre un moment.
settings-search-reindex-failed = Impossible de joindre l’indexeur. Est-il démarré ?


## Settings — Agents
##
## The agents Ask sends requests to, read from agents.toml. Changes wait for
## Apply, which saves the file and restarts the agent service.

settings-agents-intro = Les agents à qui Ask peut confier une demande. Les autorisations décident de ce qui se passe quand l’un d’eux veut faire quelque chose, et son dossier est tout ce qu’il peut lire.
settings-agents-default = Agent par défaut
settings-agents-default-detail = À qui va une demande quand tu n’en choisis aucun
settings-agents-backend = Les sessions s’exécutent dans
settings-agents-backend-auto-herdr = Dans herdr, puisqu’il est installé
settings-agents-backend-auto-acp = Dans Otto, puisque herdr n’est pas installé
settings-agents-backend-herdr-detail = Chaque agent dans son propre terminal. Claude Code, pi et opencode uniquement
settings-agents-backend-acp-detail = Otto exécute lui-même chaque agent
settings-agents-backend-auto = Automatique
settings-agents-backend-herdr = herdr
settings-agents-backend-acp = Otto
# The row holding the Revert and Apply buttons.
settings-agents-changes = Modifications
settings-agents-revert = Rétablir
settings-agents-apply = Appliquer
settings-agents-saved = Tout est enregistré
settings-agents-unsaved = Pas encore enregistré. Appliquer écrit agents.toml et redémarre le service des agents.
# $error is the reason, as the system gives it.
settings-agents-failed = Enregistrement impossible : { $error }
# The otto-agents service, which runs the agents; the row shows whether it is
# up, with Start or Restart.
settings-agents-service = Service des agents
settings-agents-service-checking = Vérification…
settings-agents-service-running = Actif
settings-agents-service-stopped = Arrêté. Ask ne peut joindre aucun agent tant qu’il n’a pas démarré.
settings-agents-service-failed = Arrêté après une erreur. journalctl --user -u otto-agents en donne la raison.
settings-agents-service-missing = Non installé
# The system has no systemctl, so the app can't tell whether the service runs.
settings-agents-service-unmanaged = Impossible à savoir : ce système n’a pas systemctl
settings-agents-start = Démarrer
settings-agents-restart = Redémarrer
# The row that opens agents.toml. Its path is shown under it.
settings-agents-file = Fichier de configuration
settings-agents-none = Aucun agent configuré
settings-agents-none-detail = Ajoute-les dans { $path }. Le guide Ask et agents explique comment.
# Titles an agent's section. $id is how agents.toml and the agent's sessions
# know it, such as claude.
settings-agent-id = id : { $id }
# The field that replaces that row while the agent is being renamed.
settings-agent-name = Nom
settings-agents-rename = Renommer
# The row under the list of agents, holding its Add button.
settings-agents-add = Nouvel agent
# What an agent is called until it is renamed.
settings-agents-new-name = Nouvel agent
# The program an agent runs on: Claude Code, Codex, OpenCode and so on.
settings-agent-harness = Programme
# A harness Settings doesn't recognise, set up by its command alone.
settings-agent-harness-custom = Personnalisé
settings-agent-command = Commande
# Which agent file the agent runs as: who it is and how it answers.
settings-agent-instructions = Instructions
# No instructions from Otto: the harness runs as itself, Claude Code as
# Claude Code and so on.
settings-agent-instructions-default = Par défaut
settings-agent-instructions-detail = Les fichiers d’agent se trouvent dans ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file the agent names, which wasn't found.
settings-agent-instructions-missing = Aucun fichier d’agent nommé { $name }. Place-le dans ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file; Hermes runs it in a profile of that name, which
# Hermes has to make.
settings-agent-instructions-hermes = Hermes a besoin d’un profil pour cela : lance hermes profile create { $name }
# The row that opens the agent file. Its path is shown under it.
settings-agent-instructions-file = Fichier d’instructions
settings-agent-permissions = Autorisations
settings-agent-permissions-deny = Toujours refuser
settings-agent-permissions-ask = Me demander
settings-agent-permissions-allow = Toujours autoriser
settings-agent-model = Modèle
settings-agent-folder = Dossier
# Under an agent's Folder when none is set. $path is Ask's scratch folder,
# such as ~/.local/state/otto/ask.
settings-agent-folder-unset = Non défini : les sessions démarrent dans { $path }, un dossier temporaire
settings-agent-folder-detail = L’agent peut lire tout ce qu’il contient
# The tint of an agent's cards in Ask. None keeps the plain material.
settings-agent-colour = Couleur
settings-agent-colour-none = Aucune
settings-agent-colour-red = Rouge
settings-agent-colour-orange = Orange
settings-agent-colour-amber = Ambre
settings-agent-colour-yellow = Jaune
settings-agent-colour-lime = Vert citron
settings-agent-colour-green = Vert
settings-agent-colour-teal = Sarcelle
settings-agent-colour-cyan = Cyan
settings-agent-colour-blue = Bleu
settings-agent-colour-indigo = Indigo
settings-agent-colour-violet = Violet
settings-agent-colour-magenta = Magenta


## Settings — choices
##
## The options inside pop-up menus. Each belongs to the setting named in its
## key, so the same English word may need different translations in different
## languages depending on what it modifies.

settings-choice-light = Clair
settings-choice-dark = Sombre
settings-choice-controls-left = Gauche
settings-choice-controls-right = Droite
settings-choice-position-bottom = Bas
settings-choice-position-left = Gauche
settings-choice-position-right = Droite
settings-choice-clickfinger = Cliquer avec les doigts
settings-choice-buttonareas = Cliquer dans les coins
settings-choice-accel-flat = Vitesse constante
settings-choice-accel-adaptive = Vitesse selon le mouvement
settings-choice-lid-auto = Veille
settings-choice-lid-disable-internal = Rester actif
settings-choice-power-ignore = Ne rien faire
settings-choice-power-lock = Verrouiller l’écran
settings-choice-power-suspend = Veille
settings-choice-power-shutdown = Éteindre
settings-choice-widget-none = Aucun
settings-choice-widget-calendar = Calendrier
# The next two name pages whose text is in English, so they stay as written.
settings-choice-widget-cross-pad = Cross pad
settings-choice-widget-grid-pad = Grid pad
# How a background image fills the screen.
settings-choice-background-fill = Remplir l’écran
settings-choice-background-fit = Adapter à l’écran
settings-choice-background-stretch = Étirer pour remplir
settings-choice-background-center = Centrer
settings-choice-background-tile = Mosaïque
settings-choice-background-span = Étendre sur les écrans
# The automatic option for a theme that follows the system.
settings-choice-auto = Auto


## Settings — readouts
##
## Units shown beside a slider. $value is already formatted as a number.

settings-readout-percent = { $value } %
settings-readout-pixels = { $value } px
settings-readout-milliseconds = { $value } ms
settings-readout-seconds = { $value } s
# Key repeats per second.
settings-readout-per-second = { $value } / s


## Files — windows

files-window-title = Fichiers
# The Get Info panel's own window.
files-info-window-title = Informations


## Files — commands

files-get-info = Obtenir des informations
files-open-with = Ouvrir avec…
files-open-with-window-title = Ouvrir avec
files-open-with-count =
    { $count ->
        [one] { $count } fichier
        [many] { $count } fichiers
       *[other] { $count } fichiers
    }
files-open-with-mixed = Types de fichiers différents
files-open-with-search = Rechercher des applications
files-open-with-default = Par défaut
files-open-with-other-apps = Autres applications
files-open-with-no-match = Aucune application ne correspond
files-open-with-always = Toujours utiliser cette application pour « { $kind } »
files-open-with-not-remembered = Ouvert, mais le choix n’a pas été enregistré : { $error }
files-new-folder = Nouveau dossier
files-desk-open-in-files = Ouvrir dans Fichiers
# The desk's background menu: how the icons are laid out. Grid keeps them
# sorted; Free leaves each where it was dropped.
files-desk-arrange = Disposition
files-desk-arrange-grid = Grille triée
files-desk-arrange-free = Libre
# Puts every icon on the desk back in sorted order.
files-desk-clean-up = Ranger
files-desk-edit-done = Terminé
# The desk's overflow tile: the caption under it, and what a screen reader
# says for it. $count is how many items it holds.
files-desk-overflow-caption = Autres éléments
files-desk-overflow =
    { $count ->
        [one] 1 autre élément
       *[other] { $count } autres éléments
    }
files-move-to-trash = Mettre à la corbeille
# $count is always two or more; the single-item case uses files-move-to-trash.
files-move-count-to-trash =
    { $count ->
        [one] Mettre { $count } élément à la corbeille
        [many] Mettre { $count } éléments à la corbeille
       *[other] Mettre { $count } éléments à la corbeille
    }
files-put-back = Remettre
files-empty-trash = Vider la corbeille
files-delete-immediately = Supprimer immédiatement
# $count vaut toujours deux ou plus ; le cas d’un seul élément utilise files-delete-immediately.
files-delete-count-immediately =
    { $count ->
        [one] Supprimer { $count } élément immédiatement
        [many] Supprimer { $count } éléments immédiatement
       *[other] Supprimer { $count } éléments immédiatement
    }


## Files — sidebar and columns

files-places = Emplacements
files-recent = Récents
files-home = Dossier personnel
files-desktop = Bureau
files-documents = Documents
files-downloads = Téléchargements
files-music = Musique
files-pictures = Images
files-videos = Vidéos
files-trash = Corbeille

# Les en-têtes de jour de la liste « Récents », au-dessus des fichiers
# enregistrés dans chacun.
files-recent-today = Aujourd’hui
files-recent-yesterday = Hier
files-recent-this-week = Plus tôt cette semaine
files-recent-this-month = Plus tôt ce mois-ci
files-recent-earlier = Plus tôt
# Affiché quand une commande qui exige un dossier — renommer, ouvrir, mettre à
# la corbeille, aperçu — est utilisée sur une liste qui n’en a aucun derrière
# elle : « Récents » ou les résultats d’une recherche.
files-synthetic-no-action = Cette liste ne correspond à aucun dossier.
files-recent-grid-only = « Récents » s’affiche en grille.
files-recent-not-a-folder = « Récents » est une liste, pas un dossier.
files-recent-no-location = « Récents » n’a pas d’emplacement où aller.

# La barre de filtre entre l’en-tête et la liste, et ce qu’elle indique.
files-search-placeholder = Filtrer « { $folder } »
files-search-scope-folder = Ce dossier
files-search-scope-everywhere = Partout
files-search-found =
    { $count ->
        [one] { $count } résultat
        [many] { $count } résultats
       *[other] { $count } résultats
    }
files-search-none = Aucun résultat
files-search-no-columns = Les résultats n’ont pas de colonnes à afficher.
# Affiché à la place du nombre de résultats quand l’indexation des fichiers du
# système ne tourne pas. La recherche et « Récents » passent toutes deux par
# elle : sans elle, aucune ne peut répondre — et une liste vide se lirait comme
# « ce fichier n’existe pas » plutôt que comme « rien n’a pu chercher ».
files-search-unavailable = Indexation des fichiers désactivée
files-search-indexing = Indexation en cours ({ $percent } %), résultats peut-être incomplets
files-search-indexing-paused = Indexation en pause, résultats peut-être incomplets

files-preview-dimensions = { $width } × { $height }
files-preview-animation = { $width } × { $height } · { $duration }

files-column-name = Nom
files-column-size = Taille
files-column-kind = Genre
files-column-date-modified = Date de modification
# L’en-tête de la colonne « Type » dans la fenêtre de la corbeille, où la
# provenance d’un fichier compte plus que son type.
files-column-original-location = Emplacement d’origine


## Files — kinds
##
## The Kind column. These name what a file is, as a user would say it.

files-kind-folder = Dossier
attachments-screen-region = Zone de l’écran
files-add-to-stash = Ajouter à la collecte
files-add-to-sidebar = Ajouter à la barre latérale
files-remove-from-sidebar = Retirer de la barre latérale
files-sidebar-show = Afficher « { $place } »
files-sidebar-save-failed = Impossible de mettre à jour la barre latérale : { $error }
files-kind-image = Image
files-kind-movie = Film
files-kind-audio = Audio
files-kind-text = Texte
files-kind-document = Document
files-kind-archive = Archive
files-kind-application = Application


## Files — status
##
## The line under the listing. It reports what just happened; it never
## apologises and never blames.

files-loading = Chargement…
files-empty = Vide
# The idle line: what the folder holds.
files-status-no-items = Aucun élément
files-status-items =
    { $count ->
        [one] { $count } élément
        [many] { $count } éléments
       *[other] { $count } éléments
    }
# $items is an already-formatted count from files-status-items.
files-status-items-hidden = { $items }, { $hidden } masqués
files-status-selected = { $count } sur { $total } sélectionnés
files-status-opening-preview = Ouverture de l’aperçu…
files-task-copying = Copie de { $done } sur { $total }
files-task-moving = Déplacement de { $done } sur { $total }
# The status bar's fuller line: $name is the file being handled right now.
files-task-progress = { $name } — { $done } sur { $total }
files-task-already-running = Une opération à la fois — celle-ci continue
files-nothing-to-undo = Rien à annuler
# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undid = Annulé : { $label }
files-undo-move = Déplacer
files-undo-copy = Copier
files-undo-link = Créer un lien
files-undo-delete = Supprimer
files-undo-rename = Renommer
files-undo-rotate = Rotation
files-undo-flip = Retournement
files-turn-failed = Impossible de faire pivoter « { $name } » : { $error }
# $name is a file or folder name, already wrapped in quotation marks.
files-renamed-to = Renommé en « { $name } »
files-new-folder-created = Nouveau dossier « { $name } »
files-gone = « { $name } » n’existe plus
files-no-such-folder = « { $path } » n’existe pas
files-rename-failed = Impossible de renommer : { $error }
files-new-folder-failed = Impossible de créer le dossier : { $error }
files-open-failed = Impossible d’ouvrir ce fichier : { $error }
files-open-app-broken = la commande de lancement de l’app est invalide
files-open-no-app = aucune app installée n’ouvre ce type de fichier
files-new-window-failed = Impossible d’ouvrir une nouvelle fenêtre : { $error }
files-settings-open-failed = Impossible d’ouvrir les Réglages : { $error }


## Files — the listing

files-folder-empty = Ce dossier est vide.
files-trash-empty = La corbeille est vide.
# Ouvrir un fichier de la corbeille lancerait une application sur quelque chose
# qui a été jeté ; ce qui est proposé, c’est de le remettre d’abord.
files-trash-cant-open = Les éléments de la corbeille ne peuvent pas être ouverts. Les remettre d’abord.
files-trash-cant-rename = Les éléments de la corbeille ne peuvent pas être renommés.
files-folder-denied = Aucune autorisation pour afficher le contenu de ce dossier.
files-folder-gone = Ce dossier n’existe plus.
files-folder-open-failed = Impossible d’ouvrir ce dossier : { $error }


## Files — Get Info
##
## The panel behind Get Info. The left column is a set of field names; keep
## them short, they share a narrow column with the values beside them.

files-info-where = Emplacement
files-info-kind = Genre
files-info-text = Texte
files-info-text-reading = Lecture…
files-info-text-words =
    { $count ->
        [one] { $count } mot
       *[other] { $count } mots
    }
files-info-text-none = Aucun texte
files-info-text-unread = Pas encore lu
files-info-modified = Modifié
files-info-created = Créé
files-info-accessed = Dernier accès
files-info-owner = Propriétaire
files-info-links-to = Lien vers
files-info-permissions = Autorisations
# Column headers over the permission checkboxes — narrower still.
files-perm-read = Lecture
files-perm-write = Écriture
files-perm-exec = Exécution
# Row labels: who each set of permissions applies to.
files-perm-owner = Propriétaire
files-perm-group = Groupe
files-perm-everyone = Tous

## Files — the file picker
##
## Shown to other applications through the desktop portal, so these are the
## first Otto strings many users see.

files-picker-open = Ouvrir
files-picker-save-as = Enregistrer sous
files-picker-save-files = Enregistrer les fichiers
files-picker-all-files = Tous les fichiers
# The label beside the name field, so it carries its colon.
files-picker-save-as-field = Enregistrer sous :

# Why the Save button is refusing. Each states the situation, not the mistake.
files-save-enter-a-name = Saisir un nom
files-save-name-has-slash = Un nom ne peut pas contenir « / »
files-save-name-reserved = Ce nom est réservé
files-save-nowhere = Aucun emplacement où enregistrer
files-save-permission-denied = Aucune autorisation pour enregistrer ici

# Confirming an overwrite. $name is a file name, already in quotation marks;
# $count is always two or more.
files-replace-one = « { $name } » existe déjà. Remplacer ?
files-replace-one-detail = Le remplacer écrase son contenu actuel.
files-replace-many = { $count } de ces fichiers existent déjà. Les remplacer ?
files-replace-many-detail = Les remplacer écrase leur contenu actuel.
files-delete-forever-one = Supprimer définitivement « { $name } » ?
files-delete-forever-many = Supprimer définitivement { $count } éléments ?
files-delete-forever-detail = Cette action est irréversible.
files-empty-trash-confirm = Vider la corbeille ?
files-empty-trash-detail =
    { $count ->
        [one] { $count } élément sera supprimé définitivement. Cette action est irréversible.
        [many] { $count } éléments seront supprimés définitivement. Cette action est irréversible.
       *[other] { $count } éléments seront supprimés définitivement. Cette action est irréversible.
    }


## Files — sizes
##
## Byte units. Otto counts in powers of 1000, so these are the SI units — KB,
## not KiB. Most languages keep the symbols as they are; translate only the
## spelled-out "bytes".

size-bytes =
    { $count ->
        [one] { $count } octet
        [many] { $count } octets
       *[other] { $count } octets
    }
size-kb = { $value } Ko
size-mb = { $value } Mo
size-gb = { $value } Go
size-tb = { $value } To


## Files — dates
##
## Assembled from the parts below rather than from a format string, because
## the month names have to be translated too.
##
## $day is the day of the month, $month one of the abbreviations below, $year
## the four-digit year, $time the time as HH:MM. Reorder them freely — en-US
## puts the month first.

files-date-modified = { $day } { $month } { $year } à { $time }

files-month-jan = janv.
files-month-feb = févr.
files-month-mar = mars
files-month-apr = avr.
files-month-may = mai
files-month-jun = juin
files-month-jul = juil.
files-month-aug = août
files-month-sep = sept.
files-month-oct = oct.
files-month-nov = nov.
files-month-dec = déc.


## Files — commands (command palette additions)

files-new-folder-with-selection = Nouveau dossier avec la sélection
# $count is always two or more; the single-item case uses
# files-new-folder-with-selection.
files-new-folder-with-count =
    { $count ->
        [one] Nouveau dossier avec { $count } élément
        [many] Nouveau dossier avec { $count } éléments
       *[other] Nouveau dossier avec { $count } éléments
    }


## Files — command palette

# The panel opened with Ctrl+P: type a few letters of a command's name to run it.
files-palette-placeholder = Exécuter une commande
files-palette-no-matches = Aucune commande ne correspond
files-palette-menu-item = Palette de commandes…
# $count is how many commands the palette is offering; announced when it opens.
files-palette-opened =
    { $count ->
        [one] Palette de commandes, { $count } commande
        [many] Palette de commandes, { $count } commandes
       *[other] Palette de commandes, { $count } commandes
    }

files-command-group-go = Aller
files-command-group-file = Fichier
files-command-group-edit = Édition
files-command-group-view = Présentation

files-command-back = Précédent
files-command-forward = Suivant
files-command-up = Dossier parent
files-command-go-to-path = Aller au chemin
files-command-go-to-place = Aller à l’emplacement
files-command-undo = Annuler
files-command-select-all = Tout sélectionner
files-command-select-matching = Sélectionner par motif
files-command-move-to = Déplacer vers un dossier
files-command-change-view = Changer de présentation
files-command-sort-by = Trier par
files-command-show-hidden = Afficher les fichiers masqués
files-command-hide-hidden = Masquer les fichiers masqués
files-command-quick-look = Coup d’œil
files-command-search = Rechercher
files-command-recognise-text = Lancer la reconnaissance de texte
files-recognise-no-pictures = Rien à lire ici

# The non-editable prefix the palette's field wears while an argument is being
# typed. A colon and a space are added after it.
files-command-go-to-path-prompt = Aller au chemin
files-command-go-to-place-prompt = Aller à l’emplacement
files-command-rename-prompt = Renommer en
files-command-new-folder-prompt = Nouveau dossier nommé
files-command-change-view-prompt = Présentation
files-command-sort-by-prompt = Trier par
files-command-search-prompt = Rechercher
files-command-select-matching-prompt = Sélectionner par motif
files-command-move-to-prompt = Déplacer vers
files-command-rename-many-prompt = Renommer en

# The one-word name of what a command is asking for, shown dimmed after its
# title in the list.
files-command-arg-path = chemin
files-command-arg-place = emplacement
files-command-arg-name = nom
files-command-arg-view = présentation
files-command-arg-sort = critère
files-command-arg-query = texte
files-command-arg-pattern = motif

files-view-list = Liste
files-view-grid = Grille
files-view-columns = Colonnes
# Refused when a name could not belong to a file — empty, or with a slash in it.
files-name-invalid = Ce nom ne convient pas à un fichier
files-no-pattern = Saisir un motif, par exemple *.png
files-nothing-matches = Rien ne correspond à « { $pattern } »

# Renaming a selection from one pattern — see `rename.rs` for the pattern.
files-rename-many =
    { $count ->
        [one] Renommer { $count } élément
        [many] Renommer { $count } éléments
       *[other] Renommer { $count } éléments
    }
# The dry run's summary line under the palette's rows.
files-rename-preview = Renomme { $count } sur { $total }
files-rename-preview-unchanged = Rien ne changerait
files-rename-conflicts = { $count ->
    [one] Un nom est déjà pris
    [many] { $count } noms sont déjà pris
   *[other] { $count } noms sont déjà pris
}
files-rename-invalid = { $count ->
    [one] Un nom serait vide
    [many] { $count } noms seraient vides
   *[other] { $count } noms seraient vides
}
files-renamed-count =
    { $count ->
        [one] { $count } élément renommé
        [many] { $count } éléments renommés
       *[other] { $count } éléments renommés
    }

# Scripts in ~/.config/otto/files-scripts/; see components/otto-files/src/scripts.rs.
files-script-running = Exécution de { $title }…
files-script-failed-quietly = Le script a échoué sans dire pourquoi
files-script-timed-out = Le script a mis trop de temps
files-nothing-selected = Rien n’est sélectionné
files-cant-move-into-itself = Un dossier ne peut pas être déplacé dans lui-même
# $count is how many entries a pattern selected.
files-selected-count =
    { $count ->
        [one] { $count } élément sélectionné
        [many] { $count } éléments sélectionnés
       *[other] { $count } éléments sélectionnés
    }
files-name-taken = « { $name } » est déjà là


## Files — status (command palette additions)

files-undo-new-folder-with-selection = Nouveau dossier avec la sélection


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

bar-battery-percent = Batterie { $percent } %
bar-battery-remaining = Batterie { $percent } % — { $time } restantes
bar-battery-charging-time = Batterie { $percent } % — pleine dans { $time }
bar-battery-full = Batterie { $percent } % — chargée
bar-battery-charging = Batterie { $percent } % — en charge
bar-battery-plugged = Batterie { $percent } % — branchée, pas en charge
bar-cpu-frequency = Processeur { $avg } GHz en moyenne, { $max } GHz en pointe
bar-cpu-governor = Gouverneur : { $governor }
bar-power-saver = Économie d’énergie
bar-power-balanced = Équilibré
bar-power-performance = Performances
bar-power-settings = Réglages d’énergie…
bar-keyboard-settings = Réglages du clavier…
bar-notifications-do-not-disturb = Ne pas déranger
bar-notifications-settings = Réglages des notifications…
bar-notifications-label = Notifications
bar-notifications-label-dnd = Notifications, Ne pas déranger activé
bar-keyboard-layout-label = Disposition du clavier : { $layout }
bar-otto-menu = Otto
bar-otto-update-available = Nouvelle version disponible…
bar-otto-about = À propos d’Otto
bar-otto-settings = Réglages…
bar-otto-lock = Verrouiller l’écran
bar-otto-lock-shortcut = Ctrl+Alt+Esc
bar-otto-log-out = Fermer la session
# The menu under the focused application's name in the top bar.
bar-app-minimize = Réduire
bar-app-quit = Quitter { $app }
bar-logout-title = Fermer la session maintenant ?
bar-logout-body = Vos apps seront d’abord invitées à se fermer, pour que rien de non enregistré ne se perde.


## Menus
##
## Parts of the menus every app shares.

# Beside a slider in a menu, such as a volume. $percent is a whole number,
# 0 to 100.
menu-slider-percent = { $percent } %


## Settings — widgets
##
## The controls themselves, rather than the settings they edit.

# Shown in a text field that has no value yet.
settings-not-set = Non défini
# The button that opens the file picker, and the field beside it before a file
# has been chosen.
settings-choose = Choisir…
settings-no-file-chosen = Aucun fichier choisi
settings-choose-background-image = Choisir une image d’arrière-plan

# The settings window's title bar. $pane is the selected pane's name.
settings-window-title = Réglages d’Otto — { $pane }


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
schema-screen-scale-label = Échelle d’affichage
schema-screen-scale-description = Facteur d’échelle global appliqué au bureau.
schema-theme-scheme-label = Schéma de couleurs
schema-theme-scheme-description = Jeu de couleurs clair ou sombre.
schema-accent-color-label = Couleur d’accentuation
schema-accent-color-description = Un nom de la palette, qui suit les jeux de couleurs clair et sombre, ou une couleur #RRGGBB.
schema-rounded-corners-label = Coins arrondis
schema-rounded-corners-description = Le Dock, la barre supérieure, les décorations de fenêtre et les panneaux du bureau.
schema-frosting-label = Effet givré
schema-frosting-description = Le matériau translucide et flouté derrière le dock, la barre supérieure, le lanceur et les panneaux du bureau.
schema-window-controls-side-label = Boutons de fenêtre
schema-window-controls-side-description = À quelle extrémité de la barre de titre se trouvent les boutons de fermeture, de réduction et d’agrandissement.
schema-show-maximize-button-label = Bouton d’agrandissement
schema-show-maximize-button-description = Affiche le bouton d’agrandissement dans la barre de titre d’une fenêtre. Désactivé par défaut : un double-clic sur la barre de titre agrandit la fenêtre de toute façon.
schema-font-family-label = Police de l’interface
schema-font-family-description = Famille de police utilisée par l’interface propre d’Otto.
schema-desk-enabled-label = Afficher les fichiers sur le bureau
schema-desk-enabled-description = Les fichiers du dossier Bureau, derrière les fenêtres.
schema-canvas-width-label = Largeur du canevas latéral
schema-canvas-width-description = Largeur du canevas latéral, en points logiques. Tout ce qu’il contient est dessiné à cette largeur.
schema-canvas-show-in-expose-label = Afficher le canevas latéral dans Exposé
schema-canvas-show-in-expose-description = Affiche le canevas latéral à droite d’Exposé. Désactivé, il s’efface tant qu’Exposé est ouvert.
schema-desktop-widget-label = Widget d’arrière-plan
schema-desktop-widget-description = Une page plein écran dessinée sur le fond d’écran, derrière les fenêtres. Nécessite ewwii.
schema-topbar-show-clock-label = Afficher la date et l’heure
schema-topbar-show-clock-description = L’horloge à l’extrémité droite de la barre supérieure.
schema-topbar-clock-format-label = Format de l’horloge
schema-topbar-clock-format-description = Comment la barre supérieure écrit la date et l’heure, au format strftime. Vide suit la langue.
schema-topbar-show-app-menu-label = Afficher les menus des applications
schema-topbar-show-app-menu-description = Les menus de l’application active, à côté de son nom dans la barre supérieure.
schema-background-color-label = Couleur d’arrière-plan
schema-background-color-description = Couleur d’arrière-plan du bureau, sous forme de chaîne hexadécimale : le dégradé affiché sans image, et ce qui apparaît autour d’une image adaptée ou centrée.
schema-background-image-label = Image d’arrière-plan
schema-background-image-description = Chemin de l’image d’arrière-plan du bureau. Vide pour aucune.
schema-background-mode-label = Ajustement de l’arrière-plan
schema-background-mode-description = Comment l’image d’arrière-plan remplit l’écran.
schema-background-position-x-label = Position horizontale de l’arrière-plan
schema-background-position-x-description = Partie visible d’une image d’arrière-plan recadrée, et emplacement d’une image plus petite, de 0 (gauche) à 1 (droite).
schema-background-position-y-label = Position verticale de l’arrière-plan
schema-background-position-y-description = Partie visible d’une image d’arrière-plan recadrée, et emplacement d’une image plus petite, de 0 (haut) à 1 (bas).
schema-background-zoom-label = Zoom de l’arrière-plan
schema-background-zoom-description = Agrandissement d’une image d’arrière-plan qui remplit l’écran ou s’étend sur les écrans, à partir de 1 (couvre tout juste l’écran).
schema-cursor-theme-label = Thème du curseur
schema-cursor-theme-description = Nom du thème XCursor.
schema-cursor-size-label = Taille du curseur
schema-cursor-size-description = Taille du curseur en pixels logiques.
schema-icon-theme-label = Thème d’icônes
schema-icon-theme-description = Nom du thème d’icônes. Vide pour une détection automatique.
schema-gtk-theme-label = Thème GTK
schema-gtk-theme-description = Nom du thème GTK transmis aux clients. Vide pour une détection automatique.
schema-locales-label = Langues
schema-locales-description = Langues préférées, la plus préférée en premier.

# --- tiling ---
schema-tiling-decoration-label = Décoration en mosaïque
schema-tiling-decoration-description = Quelle quantité d’habillage une fenêtre conserve lorsqu’elle est en mosaïque : une barre de la hauteur d’une ligne de texte, avec son titre et un bouton de fermeture, ou aucune barre, la fenêtre active étant marquée par une bordure très fine.
schema-tiling-inner-gap-label = Espacement entre les fenêtres
schema-tiling-inner-gap-description = Pixels logiques laissés entre deux fenêtres voisines.
schema-tiling-outer-gap-label = Espacement autour des fenêtres
schema-tiling-outer-gap-description = Pixels logiques laissés entre les fenêtres et le bord de l’écran.
schema-tiling-smart-gaps-label = Aucun espacement pour une fenêtre seule
schema-tiling-smart-gaps-description = Un bureau qui ne contient qu’une fenêtre ne laisse aucun espacement, pour qu’une fenêtre seule ne paraisse pas encadrée sans raison.
schema-tiling-resize-step-label = Pas de redimensionnement
schema-tiling-resize-step-description = De combien un conteneur change à chaque pas de redimensionnement au clavier, en fraction de sa largeur ou de sa hauteur.
schema-tiling-layout-duration-label = Animation de la disposition
schema-tiling-layout-duration-description = Secondes que prend un changement de disposition : une fenêtre qui rejoint l’arbre ou le quitte, un déplacement, un échange, une égalisation. Zéro passe d’un coup.
schema-tiling-layout-bounce-label = Rebond de la disposition
schema-tiling-layout-bounce-description = De combien un changement de disposition dépasse avant de se stabiliser. Zéro se stabilise sans dépassement.
schema-tiling-mode-duration-label = Animation du mode mosaïque
schema-tiling-mode-duration-description = Secondes que met le bureau à se réorganiser quand la mosaïque est activée ou désactivée et que chaque fenêtre rejoint sa cellule. Zéro passe d’un coup.
schema-tiling-mode-bounce-label = Rebond du mode mosaïque
schema-tiling-mode-bounce-description = De combien cette réorganisation dépasse avant de se stabiliser.

# --- dock ---
schema-dock-size-label = Taille
schema-dock-size-description = Multiplicateur de taille du Dock.
schema-dock-position-label = Position à l’écran
schema-dock-position-description = Bord de l’écran sur lequel se trouve le Dock.
schema-dock-autohide-label = Masquer automatiquement
schema-dock-autohide-description = Masquer le Dock jusqu’à ce que le pointeur atteigne son bord d’écran.
schema-dock-magnification-label = Grossissement
schema-dock-magnification-description = Agrandir les icônes sous le pointeur.
schema-dock-genie-scale-label = Niveau de grossissement
schema-dock-genie-scale-description = Ampleur du grossissement des icônes sous le pointeur.
schema-dock-genie-span-label = Étendue du grossissement
schema-dock-genie-span-description = Nombre d’icônes voisines atteintes par le grossissement.
schema-dock-colorize-icons-label = Teinter les icônes
schema-dock-colorize-icons-description = Teinter les icônes du Dock d’une seule couleur.
schema-dock-colorize-color-label = Teinte des icônes
schema-dock-colorize-color-description = Couleur utilisée pour teinter les icônes du Dock, sous forme de chaîne hexadécimale.
schema-dock-colorize-intensity-label = Intensité de la teinte
schema-dock-colorize-intensity-description = Intensité avec laquelle la teinte est appliquée.

# --- general ---
schema-keyboard-repeat-delay-label = Délai de répétition des touches
schema-keyboard-repeat-delay-description = Millisecondes pendant lesquelles une touche est maintenue avant qu’elle ne commence à se répéter.
schema-keyboard-repeat-rate-label = Vitesse de répétition des touches
schema-keyboard-repeat-rate-description = Répétitions par seconde pendant qu’une touche est maintenue.

# --- input ---
schema-input-xkb-layout-label = Disposition du clavier
schema-input-xkb-layout-description = Noms de disposition XKB, séparés par des virgules ; la première est active au démarrage. Vide utilise la valeur par défaut du système.
schema-input-xkb-variant-label = Variante du clavier
schema-input-xkb-variant-description = Noms de variante XKB, séparés par des virgules, une par disposition. Vide utilise la variante standard de chaque disposition.
schema-input-xkb-options-label = Options du clavier
schema-input-xkb-options-description = Chaînes d’options XKB.
schema-input-show-layout-in-bar-label = Afficher la disposition dans la barre
schema-input-show-layout-in-bar-description = Affiche la disposition de clavier active dans otto-bar quand il y en a plusieurs.
schema-input-press-and-hold-accents-label = Accents par appui long
schema-input-press-and-hold-accents-description = Maintenir une lettre comme e ou n affiche ses formes accentuées au curseur de texte au lieu de la répéter.
schema-input-caps-lock-dictation-label = Dicter avec Verr. Maj
schema-input-caps-lock-dictation-description = Verr. Maj lance et arrête la dictée au lieu de verrouiller les majuscules, et son voyant s’allume pendant que la dictée écoute.
schema-input-tap-enabled-label = Toucher pour cliquer
schema-input-tap-enabled-description = Traiter un toucher sur le pavé tactile comme un clic.
schema-input-tap-drag-enabled-label = Toucher-glisser
schema-input-tap-drag-enabled-description = Démarrer un glissement à partir d’un toucher suivi d’un contact maintenu.
schema-input-tap-drag-lock-enabled-label = Verrouillage du glissement
schema-input-tap-drag-lock-enabled-description = Maintenir un toucher-glisser malgré une brève levée du doigt.
schema-input-touchpad-click-method-label = Méthode de clic
schema-input-touchpad-click-method-description = Détermine si un clic se base sur le nombre de doigts ou sur des zones de bouton.
schema-input-touchpad-dwt-enabled-label = Désactiver pendant la frappe
schema-input-touchpad-dwt-enabled-description = Ignorer le pavé tactile pendant l’utilisation du clavier.
schema-input-touchpad-natural-scroll-enabled-label = Défilement naturel
schema-input-touchpad-natural-scroll-enabled-description = Le contenu suit les doigts.
schema-input-touchpad-left-handed-label = Gaucher
schema-input-touchpad-left-handed-description = Inverser les boutons principal et secondaire.
schema-input-touchpad-middle-emulation-enabled-label = Émulation du clic central
schema-input-touchpad-middle-emulation-enabled-description = Appuyer sur les deux boutons ensemble équivaut à un clic central.
schema-input-scroll-speed-label = Vitesse de défilement
schema-input-scroll-speed-description = Multiplicateur logiciel appliqué aux événements de défilement.
schema-input-pointer-accel-speed-label = Vitesse du pointeur
schema-input-pointer-accel-speed-description = Accélération du pointeur, de -1 (le plus lent) à 1 (le plus rapide).
schema-input-pointer-accel-profile-label = Accélération du pointeur
schema-input-pointer-accel-profile-description = Constante correspond à la vitesse brute ; adaptative suit la courbe de libinput.

# --- audio ---
schema-audio-sound-enabled-label = Sons de l’interface
schema-audio-sound-enabled-description = Jouer un retour sonore pour les événements de l’interface.
schema-audio-sound-theme-label = Thème sonore
schema-audio-sound-theme-description = Nom du thème sonore XDG. Vide pour une détection automatique.

# --- power_management ---
schema-power-management-manage-lid-switch-label = Gérer le capot
schema-power-management-manage-lid-switch-description = Laisser Otto agir sur le capot plutôt que de laisser logind s’en charger.
schema-power-management-on-lid-close-label = À la fermeture du capot
schema-power-management-on-lid-close-description = Ce qui se passe à la fermeture du capot de l’ordinateur portable. La mise en veille suit le Mode veille.
schema-power-management-on-power-button-label = À l’appui sur le bouton d’alimentation
schema-power-management-on-power-button-description = Ce qui se passe à l’appui sur le bouton d’alimentation physique. Veille suit le Mode veille.

# --- lock ---
schema-lock-locker-command-label = Commande de l’écran de verrouillage
schema-lock-locker-command-description = Le verrouilleur lancé pour verrouiller la session.
schema-lock-locker-args-label = Arguments de l’écran de verrouillage
schema-lock-locker-args-description = Arguments transmis au verrouilleur.
schema-lock-on-suspend-label = Verrouiller quand l’ordinateur se met en veille
schema-lock-on-suspend-description = Verrouiller l’écran avant la mise en veille, pour que l’ordinateur se réveille sur l’écran de verrouillage.

# --- login ---
schema-login-greeter-command-label = Commande de l’écran de connexion
schema-login-greeter-command-description = Le programme d’écran de connexion lancé en mode connexion.
schema-login-greeter-args-label = Arguments de l’écran de connexion
schema-login-greeter-args-description = Arguments transmis à l’écran de connexion.

# --- search ---
schema-search-folders-label = Dossiers indexés
schema-search-folders-description = Les dossiers où regarde l’index des fichiers, avec tout ce qu’ils contiennent. ~ est votre dossier personnel.
schema-search-skip-code-repositories-label = Ignorer les dépôts de code
schema-search-skip-code-repositories-description = Laisser de côté tout dossier qui contient un dossier .git.
schema-search-index-removable-drives-label = Chercher sur les supports amovibles
schema-search-index-removable-drives-description = Indexer les clés USB et autres disques tant qu’ils sont branchés.

# --- rendering ---
schema-rendering-renderer-label = Moteur de rendu
schema-rendering-renderer-description = L’API GPU avec laquelle Otto dessine dans une session ouverte depuis l’écran de connexion. Les sessions en fenêtre utilisent toujours OpenGL.

# --- appswitcher ---
schema-appswitcher-follow-cursor-label = L’alternateur suit le pointeur
schema-appswitcher-follow-cursor-description = Afficher l’alternateur d’applications sur la sortie où se trouve le pointeur.
schema-appswitcher-colorize-icons-label = Teinter les icônes de l’alternateur
schema-appswitcher-colorize-icons-description = Appliquer la teinte des icônes du Dock à l’alternateur d’applications. Sans effet tant que la teinte du Dock est désactivée.

## Late additions

# The auto-detect entry in a theme pop-up, offered when no theme is set.
settings-choice-automatic = Automatique
settings-choice-system-language = Langue du système


## Accent colour names
##
## The named accents Otto offers. Colour names, translated the way the
## platform names colours — not invented.

settings-choice-accent-blue = Bleu
settings-choice-accent-purple = Violet
settings-choice-accent-pink = Rose
settings-choice-accent-red = Rouge
settings-choice-accent-orange = Orange
settings-choice-accent-yellow = Jaune
settings-choice-accent-green = Vert
settings-choice-accent-mint = Menthe
settings-choice-accent-teal = Sarcelle
settings-choice-accent-cyan = Cyan
settings-choice-accent-indigo = Indigo
settings-choice-accent-brown = Marron
settings-choice-accent-graphite = Graphite
# A workspace nobody has named, in the switcher and expose. `number` counts
# from 1. Follow the platform's own word for a virtual desktop.
workspace-numbered = Bureau { $number }


## Launcher

# What the search field says when empty. It names the mode, because the
# launcher has three and the field is the only thing that says which is up.
launcher-search-everything = Rechercher des applications et des fenêtres…
launcher-search-apps = Rechercher des applications…
launcher-search-windows = Rechercher des fenêtres…
# What is typed matched nothing.
launcher-no-results = Aucun résultat
# Ask mode: what is typed is a request for an AI agent, not a search.
launcher-search-ask = Demander à un agent…
# Ask mode, with an agent picked from the list: the empty field says whose
# request it is. { $agent } is the agent's name.
launcher-search-ask-agent = Demander à @{ $agent }…
# Ask mode, once a request has been sent: the empty field takes the next one.
launcher-search-ask-more = Poser une autre question…
# Agents mode: what is typed narrows the list of agent sessions to pick one
# to open.
launcher-search-agents = Rechercher des sessions d’agent…
# Agents mode: a session in the list. Its title, when it has none yet.
launcher-agents-untitled = Session sans titre
# Agents mode: what a session in the list is doing, before its folder.
launcher-agents-idle = Inactive
launcher-agents-done = Terminée
launcher-agents-working = En cours
launcher-agents-needs-input = En attente d’une réponse
launcher-agents-error = Échec
launcher-agents-none = Aucune session d’agent pour l’instant
canvas-sessions-heading = Agents
stash-drop-invite = Déposez des fichiers ici pour la collecte
# Ask mode: the files that go with a request, under it in the log, or above
# the field before it is sent. { $files } is their names, comma-separated.
# Ask mode, while an existing session is being opened to continue it.
launcher-ask-opening = Ouverture de la session…
launcher-ask-loading = Chargement de la conversation…
# The session is going to its terminal window.
launcher-ask-handing-over = Poursuite dans le terminal…
launcher-ask-handing-over-busy = Fin de ce qui est en cours, puis poursuite dans le terminal…
# The terminal window's title, as the dock shows it.
launcher-ask-window-title = Ask : @{ $agent } : { $title }
launcher-ask-window-title-agent = Ask : @{ $agent }
launcher-ask-window-title-plain = Ask : { $title }
launcher-ask-window-title-bare = Ask
# Ask mode: the last line of the log above the field, saying what the agent is
# doing now.
launcher-ask-starting = Démarrage de { $agent }…
launcher-ask-starting-agent = Démarrage de l’agent…
launcher-ask-thinking = Réflexion…
launcher-ask-writing = Rédaction…
launcher-ask-running = Exécution de { $tool }…
launcher-ask-working = En cours…
launcher-ask-sending = Envoi du message suivant…
# The agent asked for permission; its answers are the rows under the field.
launcher-ask-waiting = En attente d’une réponse ci-dessous
# Ask mode: the line under the status naming the agent and the mode it is in.
# The agent is shown as a handle, like "@Claude"; the mode's name follows in a
# pill of its own, and the hint after it, only when the agent has more than one
# mode. Keep the hint's brackets: they hold it apart from the mode.
launcher-ask-agent = @{ $agent }
launcher-ask-mode-hint = (Shift+Tab pour changer)
# Ask mode: a tool call the agent made, in the log. { $tool } is the command or
# file, as the agent names it.
launcher-ask-step-running = ▸ { $tool }
launcher-ask-step-done = ✓ { $tool }
launcher-ask-step-failed = ✗ { $tool }
launcher-ask-step-denied = Refusé : { $tool }
# Ask mode: under a request in the log, what became of it.
launcher-ask-queued = En file d’attente
launcher-ask-cancelled = Annulée
launcher-ask-failed = Échec : { $error }
# Ask mode, when the agent service is not running to take a request.
launcher-ask-unreachable = Le service d’agents n’est pas en cours d’exécution
# Ask mode: the agent asked the person something (a choice, a value, a link to
# open). The rows under the field are the answers; these are their labels.
launcher-input-yes = Oui
launcher-input-no = Non
launcher-input-continue = Continuer
launcher-input-skip = Passer celle-ci
launcher-input-decline = Ne pas répondre
launcher-input-open-link = Ouvrir le lien
# Sends a request that only asked to open a link.
launcher-input-done = Terminé
launcher-input-send = Envoyer les réponses
# Beside an option the agent suggests.
launcher-input-suggested = Suggérée
# What the empty field says while it takes the answer.
launcher-input-type-answer = Ta réponse…
launcher-input-type-number = Un nombre…
launcher-input-type-other = Ou ta propre réponse…
# In the log, above a question when the agent asked several.
launcher-input-progress = Question { $current } sur { $total }
# In the log, a question already answered, and its answer.
launcher-input-answer = { $question } : { $answer }
launcher-input-skipped = Passée
# In the log, under a request nobody answered the usual way.
launcher-input-declined = Refusée
launcher-input-dismissed = Ignorée
launcher-input-unanswered = Sans réponse
# In the log, under a question, when the answer typed can’t be taken.
launcher-input-error-empty = Une réponse est nécessaire
launcher-input-error-number = Un nombre est attendu
launcher-input-error-integer = Un nombre entier est attendu
launcher-input-error-min = Au moins { $min }
launcher-input-error-max = Au plus { $max }
launcher-input-error-short = Caractères : au moins { $min }
launcher-input-error-long = Caractères : au plus { $max }
launcher-input-error-pick-min = Choix : au moins { $min }
launcher-input-error-pick-max = Choix : au plus { $max }

# The badge on a result row, saying what kind of thing it is. Very short —
# it sits in a small pill beside the result.
launcher-badge-app = App
launcher-badge-window = Fenêtre
launcher-badge-calc = Calc


## Agent service

## The dialog otto-agents puts up when an agent asks to use a tool. The
## sentence is composed by the service and drawn by the islands.

# { $agent } is the agent's name; { $action } one of the phrases below.
agents-permission-title = { $agent } veut { $action }
# What the tool does, by kind. Each completes "{ $agent } wants to …".
agents-permission-read = lire un fichier
agents-permission-edit = modifier un fichier
agents-permission-delete = supprimer un fichier
agents-permission-move = déplacer un fichier
agents-permission-search = faire une recherche
agents-permission-execute = exécuter une commande
agents-permission-fetch = récupérer du contenu sur le web
agents-permission-switch-mode = changer son fonctionnement
agents-permission-tool = utiliser un outil
# The dialog's body: the session's folder, as ~/… when it is under home.
agents-permission-in-folder = dans { $folder }
# The dialog's own words for the answer buttons, chosen by the option's kind
# rather than the agent's label, which the agent could word misleadingly.
agents-permission-allow = Autoriser
agents-permission-allow-always = Toujours autoriser
agents-permission-reject = Refuser
agents-permission-reject-always = Ne jamais autoriser
# The button that hands the question to the Ask window instead.
agents-permission-open-in-ask = Ouvrir dans Ask
# The same button for a session started in Preview about a file: the
# question opens there, beside the file. Use the app's name as in its menu entry.
agents-permission-open-in-preview = Ouvrir dans Studio


## Emoji picker

# What the search field says when empty.
emoji-search = Rechercher un emoji…
# Shown in the grid when nothing matches what was typed.
emoji-no-results = Aucun emoji trouvé
# The section and tab titles. These are Unicode's own category names, and
# the CLDR translations of them are the reference where one exists.
emoji-group-recent = Récents
emoji-group-smileys = Smileys et émotions
emoji-group-people = Personnes et corps
emoji-group-nature = Animaux et nature
emoji-group-food = Nourriture et boissons
emoji-group-travel = Voyages et lieux
emoji-group-activities = Activités
emoji-group-objects = Objets
emoji-group-symbols = Symboles
emoji-group-flags = Drapeaux


## Login, lock and authentication
##
## The greeter, the lock screen, and the panel both of them draw. Text that
## arrives from PAM or greetd at runtime is not here: those localise
## themselves, and restating them would be guessing at another program's words.
# Button under the login/lock card, offered only while the fingerprint reader
# is being waited on: it abandons the finger and asks for a password instead.
# The button sizes itself to the text, but it sits on a card 380pt wide — keep
# it to roughly 20 characters so it does not overhang.
auth-enter-password = Saisir le mot de passe

# Stands in for the person's name above the field when nobody has been
# identified yet — the greeter before a username is typed. Drawn 22pt bold and
# centred on a 380pt card; two or three words at most.
auth-sign-in = Connexion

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
greeter-prompt-username = Nom d’utilisateur

# Label above the input field once a password is what is being asked for.
# Replaces the username label in the same place, same width.
greeter-prompt-password = Mot de passe

# Label above the field during the pause between the username being submitted
# and the login service asking its first question. It replaces the prompt, so
# it must fit the same one-line slot. Ends in an ellipsis: work is in progress.
greeter-prompt-authenticating = Authentification…

# Status line under the field: the login service (greetd) could not be reached
# or stopped responding mid-login. { $error } is the operating system's own
# error text and arrives in English. The line is clipped, not wrapped, so keep
# the part before the error short.
greeter-error-service-unavailable = Service de connexion indisponible : { $error }

# Status line under the field: the login service closed the connection while a
# login was in progress. The screen has returned to the username field.
greeter-error-service-gone = Service de connexion interrompu

# Status line under the field: the session was asked to start and the login
# screen is still here several seconds later, so the session did not launch.
# { $session } is the session's own name from its .desktop file ("Otto",
# "GNOME") and is never translated.
greeter-error-session-did-not-start = { $session } n’a pas démarré

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the session starts. One short line.
greeter-status-authenticated = Authentifié

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
greeter-status-place-finger = Poser le doigt sur le lecteur

# As above, for a swipe reader rather than one you rest a finger on.
greeter-status-swipe-finger = Faire glisser le doigt sur le lecteur

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names, in the middle of the sentence
# — reorder the line freely, but keep it to the same one clipped line. The
# lock screen says the same thing in lock-status-*-named-finger; the two are
# separate keys because the two screens are separate places.
greeter-status-place-named-finger = Poser { $finger } sur le lecteur
greeter-status-swipe-named-finger = Faire glisser { $finger } sur le lecteur

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
greeter-status-no-match = Empreinte non reconnue

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
greeter-status-waiting-for-reader = En attente du lecteur d’empreintes…

# Replaces the input field entirely once the login has succeeded and the
# session is being launched. Centred on the card, one short line.
greeter-status-starting-session = Démarrage de la session…

# Status line under the field: the system refused the suspend request from the
# login screen (a policy decision, not a failure). One short line.
greeter-power-suspend-denied = Mise en veille non autorisée

# As above, for the restart request.
greeter-power-restart-denied = Redémarrage non autorisé

# As above, for the shut down request.
greeter-power-shutdown-denied = Arrêt non autorisé

# Status line under the field: the suspend request could not be run at all —
# the system tool behind it is missing or failed to launch. One short line.
greeter-power-suspend-failed = Mise en veille impossible

# As above, for the restart request.
greeter-power-restart-failed = Redémarrage impossible

# As above, for the shut down request.
greeter-power-shutdown-failed = Arrêt impossible

### otto-lock — the lock screen shown over a running session.
### Everything here is drawn on the unlock card, centred on each screen.
### The card is narrow: the prompt sits above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field on the lock screen. Also the fallback when the
# authentication stack asks a question with no readable text of its own.
# One line, above a field roughly 20 characters wide — one or two words.
lock-prompt-password = Mot de passe

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the screen unlocks. One short line.
lock-status-authenticated = Authentifié

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
lock-status-place-finger = Poser le doigt sur le lecteur

# As above, for a swipe reader rather than one you rest a finger on.
lock-status-swipe-finger = Faire glisser le doigt sur le lecteur

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names below, in the middle of the
# sentence — reorder the line freely, but keep it to the same one clipped line.
lock-status-place-named-finger = Poser { $finger } sur le lecteur
lock-status-swipe-named-finger = Faire glisser { $finger } sur le lecteur

# The ten fingers a fingerprint reader can ask for by name, as they appear
# inside the two lines above and nowhere else. Lower case, no article: the
# sentence supplies it. If the local grammar needs an article or a possessive
# glued to the name, move it out of the sentence and into these instead.
auth-finger-left-thumb = le pouce gauche
auth-finger-left-index = l’index gauche
auth-finger-left-middle = le majeur gauche
auth-finger-left-ring = l’annulaire gauche
auth-finger-left-little = l’auriculaire gauche
auth-finger-right-thumb = le pouce droit
auth-finger-right-index = l’index droit
auth-finger-right-middle = le majeur droit
auth-finger-right-ring = l’annulaire droit
auth-finger-right-little = l’auriculaire droit

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
lock-status-no-match = Empreinte non reconnue

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
lock-status-waiting-for-reader = En attente du lecteur d’empreintes…

# Status line under the field: the lock screen could not work out whose
# session it is locking, so there is no account to authenticate against.
# Rare, and not recoverable from the lock screen. One line.
lock-error-no-user = Aucun utilisateur à authentifier

# Status line under the field: the authentication stack stopped answering
# part-way through an attempt. The card offers another try afterwards.
lock-error-service-failed = Service d’authentification interrompu

# Status line under the field: the account name of the locked session cannot
# be used for authentication (it contains something the stack rejects).
lock-error-invalid-user = Nom d’utilisateur non valide

# Status line under the field: the authentication stack could not be started
# at all, so no password can be checked.
lock-error-unavailable = Authentification indisponible

# Status line under the field: an attempt failed and the authentication stack
# gave no reason. { $status } is its numeric result code, shown so a support
# request has something to quote; do not translate it.
lock-error-auth-failed = Échec de l’authentification ({ $status })

# Status line under the field: the system refused the suspend request from the
# lock screen (a policy decision, not a failure). One short line.
lock-power-suspend-denied = Mise en veille non autorisée

# As above, for the restart request.
lock-power-restart-denied = Redémarrage non autorisé

# As above, for the shut down request.
lock-power-shutdown-denied = Arrêt non autorisé

# Status line under the field: the suspend request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
# The line is clipped, not wrapped, so keep the part before the error short.
lock-power-suspend-failed = Mise en veille impossible : { $error }

# As above, for the restart request.
lock-power-restart-failed = Redémarrage impossible : { $error }

# As above, for the shut down request.
lock-power-shutdown-failed = Arrêt impossible : { $error }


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
peek-fact-kind = Genre
# Column heading for the file's size on disk. Max ~12 characters.
peek-fact-size = Taille
# Column heading for an image's or a video's pixel dimensions. Max ~12 characters.
peek-fact-dimensions = Dimensions
# Column heading for a video's or an audio track's running time. Max ~12 characters.
peek-fact-duration = Durée
# Column heading for an image's total pixel count, in megapixels. Max ~12 characters.
peek-fact-pixels = Pixels
# Column heading for a PDF's page count. Max ~12 characters.
peek-fact-pages = Pages
# Column heading for a PDF's document title, taken from the document itself.
# Max ~12 characters.
peek-fact-title = Titre
# Column heading for a song's performer, from its ID3 tags. Max ~12 characters.
peek-fact-artist = Artiste
# Column heading for a song's album, from its ID3 tags. Max ~12 characters.
peek-fact-album = Album
# Column heading for a song's year of release, from its ID3 tags. Max ~12 characters.
peek-fact-year = Année

# Subtitle of the card for a file that is zero bytes long. Shown under the
# file's name in place of its type.
peek-empty-file = Fichier vide
# Subtitle for an image with too many pixels to decode safely. Its real
# dimensions are still listed below it.
peek-image-too-large = Trop grande pour un aperçu
# The value beside "Pixels" on that card. $count is a whole number of
# megapixels.
peek-megapixels = { $count } mégapixels
# Subtitle for a PDF when no page rasteriser is installed. $packages is a
# comma-separated list of package names — pdftoppm's package and so on — and
# is not translated. Wraps to two lines if it has to.
peek-pdf-install-rasteriser = Installer l’un de ces paquets : { $packages } — pour voir les pages
# Which page of a PDF the panel is showing, in the corner of its title strip.
# $page and $pages are whole numbers. Very little room — keep it to a few
# characters, and drop the word for "page" if the language can.
peek-page-of = { $page } / { $pages }


## Preview — chat

# The chat field beside a file in Preview, before anything is typed.
# $name is the file's name.
preview-chat-placeholder = Poser une question sur { $name }
# Shown in the empty chat beside a file, until something is asked.
preview-chat-empty = Interrogez un agent sur ce fichier, ou demandez-lui de le modifier.
# Over the chat field in Preview, when marks drawn on the file will go with
# the next message. $marks lists their numbers ("1, 2"); $count is how many.
preview-chat-marks = { $count ->
    [one] La marque { $marks } part avec votre message
   *[other] Les marques { $marks } partent avec votre message
}


## Peek — listings
##
## A folder or an archive is previewed as a list of what is inside, with one
## summary line under it.

# Summary line for a folder with nothing in it.
peek-empty-folder = Dossier vide
# Summary line for a folder or archive: how many entries it holds. Hidden
# entries are counted.
peek-item-count =
    { $count ->
        [one] { $count } élément
        [many] { $count } éléments
       *[other] { $count } éléments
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
peek-error-not-previewable = ce n’est pas un fichier dont on puisse avoir un aperçu
# The file's metadata could not be read.
peek-error-stat-file = impossible de lire les informations du fichier : { $error }
# The file's bytes could not be read. Also used by the text previewer.
peek-error-read-file = impossible de lire le fichier : { $error }
# The file cannot be rewound, so it cannot be identified and then read.
peek-error-not-seekable = le fichier ne permet pas le repositionnement
# The worker refused to parse the file because it could not confine itself
# first. Parsing an untrusted file uncontained is not something Otto does.
peek-error-sandbox = impossible d’isoler le visualiseur : { $error }

# Image previewer.
peek-error-read-image = impossible de lire l’image : { $error }
# The bytes are an image format this build has no decoder for.
peek-error-image-unsupported = pas une image que cette version sait décoder
peek-error-image-no-size = l’image n’indique aucune taille
peek-error-image-decode = l’image ne s’est pas décodée : { $error }
peek-error-image-readback = impossible de relire l’image décodée

# SVG previewer. "the drawing" means the SVG, as distinct from a photograph.
peek-error-read-drawing = impossible de lire le dessin : { $error }
peek-error-drawing-parse = le dessin n’a pas pu être analysé
peek-error-drawing-surface = aucune surface pour l’afficher
peek-error-drawing-readback = impossible de relire le dessin

# Text previewer: the bytes are not text in UTF-8 or in Latin-1.
peek-error-not-text = ce fichier n’est du texte dans aucun encodage que l’on lise

# PDF previewer.
peek-error-read-document = impossible de lire le document : { $error }
peek-error-page-readback = impossible de lire la page rendue

# Folder listing.
peek-error-read-folder = impossible de lire le dossier

## The worker process itself failed. "the previewer" is the separate program
## that parses the file; a person never sees it by name anywhere else, so
## describing it as "the previewer" rather than naming it is deliberate.

peek-error-previewer-missing = visualiseur introuvable : { $error }
peek-error-previewer-start = impossible de démarrer le visualiseur : { $error }
peek-error-previewer-no-output = le visualiseur n’a rien produit
peek-error-previewer-unreadable = le visualiseur a produit quelque chose d’illisible
peek-error-previewer-failed = le visualiseur s’est interrompu : { $error }
# The worker was still going after the deadline and was killed.
peek-error-timeout = l’aperçu de ce fichier a pris trop de temps

## Islands
##
## The dynamic island: the small dark bubble at the top of the screen that
## grows into a notification card, and the permission dialogs the portal
## raises through it. Space is very tight — a card is about 320 px wide and
## 64 px tall, drawn at 9–13 px.


## Islands — notification card

islands-music-elsewhere = Lecture sur un autre appareil
islands-dictation = À l’écoute …
islands-dictation-sending = Envoi…
islands-dictation-needs-model = La dictée a besoin d’un modèle
islands-dictation-needs-model-body = Cliquez pour en télécharger un dans Réglages

# The button that dismisses a notification card. Drawn inside a fixed 40 px
# column at 9 px, so it must fit in roughly 7 characters — a shorter word is
# better than a truer one here.
islands-close = Fermer

# Age of a notification, shown at the bottom right of its card. Under a
# minute old.
islands-elapsed-just-now = à l’instant
# Age of a notification between one minute and an hour old. $count is whole
# minutes. English abbreviates hard ("5m ago") because there is no room for
# more; keep it to about 7 characters.
islands-elapsed-minutes = il y a { $count } min
# Age of a notification an hour or more old. $count is whole hours. Same
# width constraint as above.
islands-elapsed-hours = il y a { $count } h


## Islands — permission dialogs
##
## Default button labels for a dialog raised by the desktop portal — screen
## sharing, file access. An application may supply its own labels instead, in
## which case these are not used. Buttons are side by side and narrow: one
## word each.

# Grants the request outright, when the dialog asks nothing else.
islands-dialog-allow = Autoriser
# Grants the request when the dialog also asks the person to choose something
# — which screen to share, for instance — so it carries them onward rather
# than simply consenting.
islands-dialog-continue = Continuer
# Refuses the request.
islands-dialog-deny = Refuser


## Islands — agents' questions
##
## An agent (Claude, say) asking the person something: one question a page,
## with the options as rows beneath it. The dialog owns these words, not the
## agent — only the question and its options come from the agent itself.
## Buttons sit side by side and narrow: one word each.

# Sends the answers back to the agent, on the last (or only) question.
islands-dialog-answer = Répondre
# Leaves every question unanswered and lets the agent carry on without them.
islands-dialog-skip = Ignorer
# Goes on to the next question, keeping what has been picked so far. Shown in
# the place of "Answer" until the last question.
islands-dialog-next = Suivant
# Goes back to the question before. A small button at the top-left corner; the
# chevron pointing back is drawn, so the word alone belongs here.
islands-dialog-back = Retour
# Which question of how many this is: a caption on its own line between the
# options and the buttons, shown whenever there is more than one question.
islands-dialog-page = { $current } sur { $total }
# Under a question that takes any number of answers, where the rows are
# toggles rather than a single choice. No full stop: it is a hint, not a
# sentence of instructions.
islands-dialog-multi-hint = Plusieurs choix possibles


## Accessibility
##
## Spoken by a screen reader, never drawn on screen, so these are the only
## strings in the catalogue with no width limit — say the whole thing rather
## than abbreviating. They name parts of the desktop a sighted person
## recognises by shape: read them as answers to "what is this?".

a11y-dock = Dock
a11y-app-running = En cours d’exécution
a11y-app-not-running = Pas en cours d’exécution
a11y-app-switcher = Sélecteur d’applications
a11y-windows = Fenêtres
a11y-workspaces = Bureaux
a11y-untitled-window = Fenêtre sans titre
a11y-menu-bar = Barre des menus
a11y-status = État
a11y-tray-item = Élément { $number }
a11y-notifications = Notifications
a11y-categories = Catégories
a11y-search-settings = Rechercher dans les réglages
a11y-results = Résultats
a11y-settings = Réglages
a11y-preview = Aperçu
a11y-preview-page = Aperçu, page { $page } sur { $pages }
a11y-preview-pages = Aperçu, { $pages } pages
a11y-preview-shortened = Aperçu, abrégé

## The Photos view

files-view-photos = Photos
files-photos-day = { $weekday } { $day } { $month }
files-photos-day-year = { $weekday } { $day } { $month } { $year }
files-photos-undated = Sans date
files-photos-other = Autres fichiers
files-photos-summary = { $images }, { $folders }
files-photos-images =
    { $count ->
        [one] 1 image
       *[other] { $count } images
    }
files-photos-folders =
    { $count ->
        [one] 1 dossier
       *[other] { $count } dossiers
    }

files-weekday-sun = Dimanche
files-weekday-mon = Lundi
files-weekday-tue = Mardi
files-weekday-wed = Mercredi
files-weekday-thu = Jeudi
files-weekday-fri = Vendredi
files-weekday-sat = Samedi

files-month-long-jan = janvier
files-month-long-feb = février
files-month-long-mar = mars
files-month-long-apr = avril
files-month-long-may = mai
files-month-long-jun = juin
files-month-long-jul = juillet
files-month-long-aug = août
files-month-long-sep = septembre
files-month-long-oct = octobre
files-month-long-nov = novembre
files-month-long-dec = décembre
files-photos-month = { $month } { $year }
files-photos-folders-title = Dossiers
files-photos-group-day = Grouper par jour
files-photos-group-month = Grouper par mois
files-photos-group-none = Sans regroupement
files-photos-info-kind = Image { $format }
files-photos-info-copied = Copié
files-photos-info-dimensions = Dimensions
files-photos-info-modified = Modifié
files-photos-info-taken = Pris le
files-photos-info-where = Emplacement
files-photos-info-camera = Appareil
files-photos-info-lens = Objectif
files-photos-info-exposure = Exposition
files-photos-info-location = Lieu
files-photos-info-many =
    { $count ->
        [one] 1 élément
       *[other] { $count } éléments
    }


## otto-authorize — the panel that asks for the password before a sensitive setting changes.
## The reason line is composed by Otto from the setting and the value asked for; { $value } is the program or options, quoted.

authorize-cancel = Annuler
authorize-error-failed = Échec de l’authentification
authorize-path-in = { $name } (dans { $dir })
polkit-unknown-program = Un programme inconnu

## Settings › Privacy: what apps were allowed, read from xdg-permission-store.

settings-pane-notifications = Notifications
notifications-do-not-disturb = Ne pas déranger
notifications-do-not-disturb-detail = Les nouvelles notifications vont directement dans leur pile sans s’ouvrir, sauf si elles sont urgentes
notifications-show-in-top-bar = Afficher dans la barre du haut
notifications-show-in-top-bar-detail = Une cloche avec un menu pour activer ou couper Ne pas déranger
notifications-group-apps = Apps
notifications-apps-none = Aucune app n’a encore envoyé de notification
notifications-delivery-banners = Bannières
notifications-delivery-stack-only = Pile seulement
notifications-delivery-off = Désactivées

privacy-applies-to-unsandboxed = s’applique à toutes les apps hors bac à sable
privacy-app-unsandboxed = Apps hors bac à sable
privacy-decision-allow = Autoriser
privacy-decision-ask = Demander
privacy-decision-deny = Ne pas autoriser
privacy-forget = Oublier
privacy-group-screen = Partage d’écran
privacy-reading = Lecture…
privacy-remembered-by = mémorisé par { $desktop }
privacy-remote-desktop = Contrôle votre souris et votre clavier et voit votre écran
privacy-reset = Réinitialiser
privacy-screencast = Enregistre votre écran
privacy-screencast-monitor = Enregistre l’écran { $screen }
privacy-screencast-window = Enregistre une fenêtre
privacy-screen-none = Aucune app n’est mémorisée comme autorisée à partager votre écran
privacy-screenshot = Fait des captures d’écran
privacy-screenshot-allowed = Fait des captures d’écran sans demander
privacy-screenshot-denied = N’est pas autorisée à faire des captures d’écran
privacy-store-unavailable = Impossible de lire ce qui a été autorisé
privacy-store-unavailable-detail = Le magasin d’autorisations (xdg-permission-store, fourni avec xdg-desktop-portal) n’est pas disponible
settings-pane-privacy = Confidentialité

screencast-picker-remember = Mémoriser pour { $app }

## Users pane

settings-pane-account = Utilisateurs
settings-account-picture = Image
settings-account-picture-detail = Affichée sur les écrans de connexion et de verrouillage
settings-account-choose-picture = Choisir une image
settings-account-picture-unreadable = Ce fichier n’est pas une image qu’Otto sait lire
settings-account-full-name = Nom complet
settings-account-name = Nom du compte
settings-account-type = Type de compte
settings-account-type-administrator = Administrateur
settings-account-type-standard = Standard
settings-account-no-accountsservice = Modification impossible ici : AccountsService n’est pas lancé
settings-account-not-permitted = Le système n’a pas autorisé cette modification
settings-group-password = Mot de passe
settings-account-current-password = Mot de passe actuel
settings-account-new-password = Nouveau mot de passe
settings-account-confirm-password = Confirmer le nouveau mot de passe
settings-account-change-password = Changer le mot de passe
settings-account-change-password-ellipsis = Changer le mot de passe…
settings-account-password-detail = Sert à se connecter, à déverrouiller l’écran et à approuver les modifications
settings-account-password-changing = Changement du mot de passe…
settings-account-password-changed = Mot de passe changé
settings-account-password-missing = Saisissez votre mot de passe actuel et un nouveau
settings-account-password-mismatch = Les nouveaux mots de passe ne correspondent pas
settings-account-password-same = Le nouveau mot de passe est identique à l’actuel
settings-account-password-wrong-current = Le mot de passe actuel est incorrect
settings-account-password-failed = Le mot de passe n’a pas pu être changé
settings-account-reset-password-ellipsis = Réinitialiser le mot de passe…
settings-account-reset-detail = Définir un nouveau mot de passe pour ce compte
settings-account-working = En attente du système…
settings-users-you = { $kind } · Vous
settings-users-reset-title = Réinitialiser le mot de passe de { $name }
settings-users-reset-action = Réinitialiser le mot de passe
settings-users-add-title = Ajouter un utilisateur
settings-users-add-action = Ajouter l’utilisateur
settings-users-delete-title = Supprimer { $name } ?
settings-users-delete-body = Cette personne ne pourra plus se connecter. Son dossier personnel est conservé.
settings-users-delete-action = Supprimer l’utilisateur
settings-users-invalid-name = Les noms de compte commencent par une minuscule et n’utilisent que a–z, 0–9, - et _
settings-users-name-taken = Un compte porte déjà ce nom
settings-users-password-missing = Saisissez un mot de passe pour le compte

## Réglages › Dictée

settings-pane-dictation = Dictée
settings-dictation-intro = La parole est saisie dans un champ de texte et reconnue sur cet ordinateur. Ctrl+D dicte dans le lanceur, et Ctrl+Alt+M dans les autres apps. Sans champ de texte actif, les mots vont à Ask.
settings-dictation-model = Modèle
settings-dictation-model-missing = { $name } n’est pas encore téléchargé ({ $size }). Téléchargez-le pour commencer à dicter.
settings-dictation-models = Modèles
settings-dictation-models-checking = Vérification…
settings-dictation-models-unavailable = Le service vocal, otto-stt, n’est pas installé ou n’a pas démarré.
settings-dictation-download = Télécharger
settings-dictation-cancel = Annuler
settings-dictation-use = Utiliser
settings-dictation-remove = Supprimer
settings-dictation-show = Afficher
settings-dictation-hide = Masquer
settings-dictation-more-models = { $count } autres modèles
settings-dictation-fewer-models = Moins de modèles
settings-dictation-more-models-detail = Pour d’autres langues, ou plus grands et plus précis.
settings-dictation-in-use = Utilisé
settings-dictation-downloading = Téléchargement… { $done } sur { $total }
settings-dictation-download-failed = Le téléchargement n’a pas abouti : { $error }
settings-dictation-language = Langue
settings-dictation-language-auto = Automatique
settings-dictation-language-detail = La langue parlée. Les modèles multilingues la reconnaissent eux-mêmes en Automatique.
settings-dictation-sounds = Sons
settings-dictation-sounds-detail = Un son quand le micro s’ouvre et un autre quand il se ferme
settings-dictation-caps-lock = Dicter avec Verr. Maj
settings-dictation-caps-lock-detail = Verr. Maj lance et arrête la dictée au lieu de verrouiller les majuscules. Son voyant s’allume pendant que la dictée écoute
settings-dictation-caps-lock-remapped = Tes options de clavier donnent déjà un autre rôle à Verr. Maj, qui le garde
settings-dictation-autostart = Lancer la dictée à l’ouverture de session
settings-dictation-autostart-detail = Lance otto-dictate avec la session, comme la barre du haut. S’applique à la prochaine ouverture de session

## Studio — menus and the keyboard shortcuts sheet

studio-menu-file = Fichier
studio-menu-edit = Édition
studio-menu-marks = Marques
studio-menu-view = Présentation
studio-menu-help = Aide
studio-close = Fermer la fenêtre
studio-undo = Annuler
studio-redo = Rétablir
studio-copy = Copier
studio-select-all = Tout sélectionner
studio-pen = Montrer à l'agent
studio-show-marks = Afficher les marques
studio-delete-mark = Supprimer la dernière marque
studio-zoom-in = Zoom avant
studio-zoom-out = Zoom arrière
studio-zoom-fit = Ajuster à la fenêtre
studio-previous-page = Page précédente
studio-next-page = Page suivante
studio-sidebar = Afficher les pages
studio-chat = Afficher la discussion
studio-shortcuts = Raccourcis clavier
studio-sheet-document = Document
studio-sheet-chat = Discussion
studio-sheet-scroll = Défiler
studio-sheet-page = Écran suivant
studio-sheet-ends = Début et fin
studio-sheet-zoom-pointer = Zoomer sur le pointeur
studio-sheet-stop = Poser le crayon
studio-sheet-send = Envoyer
studio-sheet-dictate = Dicter
studio-sheet-stop-agent = Arrêter l’agent
studio-sheet-to-document = Retour au document
studio-sheet-cmd = Cmd fonctionne partout comme Ctrl
# Toggle: the strip of tools that fill in and mark up a PDF, written into
# the file itself.
studio-markup = Outils d’annotation
# Writes a PDF's form and markup changes over the file.
studio-save = Enregistrer
# Saves the PDF under another name or in another folder, and carries on with that file.
studio-save-as = Enregistrer sous…
# The save dialog's title.
studio-save-as-title = Enregistrer une copie
studio-open-title = Ouvrir dans Studio
studio-open-filter-all = Images et documents
studio-open-filter-pictures = Images
studio-pick-hint = Choisissez un fichier à ouvrir
# The line under the file's name in the header: how many pages it has.
studio-subtitle-pages =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
# The same line, while the file holds changes not yet saved.
studio-subtitle-edited = Modifié
# Asked when a window with unsaved changes is closed. $name is the file's name.
studio-close-title = Enregistrer les modifications de « { $name } » ?
studio-close-body = Tes modifications sont perdues si tu ne les enregistres pas.
studio-close-discard = Ne pas enregistrer
studio-close-cancel = Annuler
# Asked when saving would replace changes made to the file by another app
# since it was opened. $name is the file's name.
studio-changed-title = « { $name } » a été modifié sur le disque
studio-changed-body = L’enregistrement remplace les modifications faites ailleurs.
# Saves over the file anyway, replacing the changes made elsewhere.
studio-changed-overwrite = Enregistrer quand même
# Shown when a PDF's changes couldn't be written; the reason follows on its
# own line. $name is the file's name.
studio-save-failed-title = Impossible d’enregistrer « { $name } »
studio-save-failed-body = Enregistre une copie ailleurs pour garder tes modifications.
# Deletes the highlight, drawing, text or signature selected on the page.
studio-delete-selection = Supprimer la sélection
studio-sheet-next-field = Champ de formulaire suivant
# The card a signature is drawn on, once, before it is placed on a PDF.
studio-signature-title = Dessiner une signature
studio-signature-hint = Signer au-dessus de la ligne
studio-signature-clear = Effacer
studio-signature-cancel = Annuler
studio-signature-done = Terminé
studio-menu-markup = Annotation
studio-markup-select = Sélectionner
studio-markup-highlight = Surligner
studio-markup-underline = Souligner
studio-markup-strike-out = Barrer
studio-markup-draw = Dessiner
studio-markup-text = Texte
studio-markup-signature = Signature
studio-new-signature = Dessiner une nouvelle signature…
studio-signature-from-photo = Prendre une photo…
studio-manage-signatures = Gérer les signatures…
studio-signature-row = Signature { $number }
studio-photo-title = Signature à partir d'une photo
studio-photo-hint = Signe sur du papier blanc et présente-le à la caméra.
studio-photo-asking = Demande d'accès à la caméra…
studio-photo-starting = Démarrage de la caméra…
studio-photo-no-camera = Aucune caméra trouvée
studio-photo-refused = Studio n'a pas le droit d'utiliser la caméra
studio-photo-failed = La caméra ne fonctionne plus
studio-photo-picture-failed = Impossible d'ouvrir cette image
studio-photo-result-empty = Ta signature s'affiche ici
studio-photo-contrast = Contraste
studio-photo-choose = Choisir une image…
studio-photo-use = Utiliser
studio-photo-open-title = Choisis une image de ta signature
studio-manage-title = Tes signatures
studio-manage-empty = Aucune signature pour l'instant
studio-manage-delete = Supprimer

## Network: the top bar's indicator, its password dialog, and the Settings pane

settings-pane-network = Réseau
settings-network-reading = Lecture du réseau…
settings-network-unavailable = NetworkManager n’est pas lancé
settings-network-unavailable-detail = Otto affiche et modifie le réseau par NetworkManager. Lance-le, ou utilise les outils de ton service réseau.
settings-network-wifi = Wi-Fi
settings-network-wifi-hard-blocked = Désactivé par l’interrupteur sans fil de l’ordinateur
settings-network-wifi-soft-blocked = Désactivé par le mode avion. Activer le Wi-Fi y met fin.
settings-network-current = Réseau
settings-network-not-connected = Non connecté
settings-show-network = Afficher l’état du réseau dans la barre supérieure
settings-show-sound = Afficher le son dans la barre supérieure
settings-group-network-status = État
settings-group-network-known = Réseaux connus
settings-network-kind-wifi = Wi-Fi
settings-network-kind-ethernet = Ethernet
settings-network-kind-vpn = VPN
settings-network-state-connected = Connecté
settings-network-state-connecting = Connexion…
settings-network-state-disconnecting = Déconnexion…
settings-network-state-disconnected = Non connecté
settings-network-state-unplugged = Câble débranché
settings-network-state-off = Désactivé
settings-network-state-failed = Connexion impossible
settings-network-ipv4 = Adresse IPv4
settings-network-router = Routeur
settings-network-dns = Serveurs DNS
settings-network-ipv6 = Adresse IPv6
settings-network-hardware-address = Adresse matérielle
settings-network-limited = Connecté, mais Internet est injoignable. Une page de connexion attend peut-être dans le navigateur.
settings-network-known-none = Aucun réseau enregistré
settings-network-known-detail = Connexion automatique
settings-network-known-in-use = Utilisé · Connexion automatique
settings-network-forget = Oublier
settings-group-network-connection = Connexion
settings-network-signal = Signal
settings-network-signal-weak = Faible
settings-network-signal-fair = Moyen
settings-network-signal-good = Bon
settings-network-signal-excellent = Excellent
settings-network-band = Bande
settings-network-band-value = { $band }, canal { $channel }
settings-network-link-rate = Débit de la liaison
settings-network-security = Sécurité
settings-network-security-open = Aucune
settings-network-security-wpa2 = WPA2 Personnel
settings-network-security-wpa3 = WPA3 Personnel
settings-network-security-enterprise = WPA Entreprise
settings-network-bssid = Point d’accès
settings-group-network-tcpip = TCP/IP — { $name }
settings-group-network-options = Options — { $name }
settings-network-mac-wifi = Adresse Wi-Fi privée
settings-network-mac-wired = Adresse privée
settings-network-mac-off = Non
settings-network-mac-stable = Fixe pour ce réseau
settings-network-mac-random = Change avec le temps
settings-network-mac-unset = Par défaut
settings-network-mac-preserve = Celle de l’appareil
settings-network-mac-detail = S’applique à la prochaine connexion
settings-network-metered = Connexion limitée
settings-network-metered-detail = Les apps qui en tiennent compte retiennent les gros téléchargements
settings-network-metered-auto = Automatique
settings-network-metered-on = Oui
settings-network-metered-off = Non
settings-network-metered-now = Limitée
settings-network-metered-yes = Oui
settings-network-metered-guessed = Oui (supposé)
settings-network-password = Mot de passe
settings-network-password-show = Afficher…
settings-network-password-detail = Le voir, ou le partager avec un code QR
settings-network-password-reading = Lecture du mot de passe…
settings-network-password-not-stored = Le mot de passe n’est pas enregistré avec ce réseau, il ne peut pas être affiché
settings-network-password-enterprise = Ce réseau se connecte avec un compte, il n’y a pas de mot de passe à partager
settings-network-password-denied = Lecture du mot de passe de ce réseau non autorisée
settings-network-share-body = Pointez l’appareil photo d’un téléphone vers le code pour rejoindre ce réseau.
settings-network-share-open = Ce réseau n’a pas de mot de passe. Pointez l’appareil photo d’un téléphone vers le code pour le rejoindre.
settings-network-share-too-long = Le nom et le mot de passe sont trop longs pour tenir dans un code.
settings-network-share-done = OK
settings-network-settings-for = Réglages de
settings-network-configure-ipv4 = Configurer IPv4
settings-network-configure-ipv6 = Configurer IPv6
settings-network-method-dhcp = Automatiquement (DHCP)
settings-network-method-auto = Automatiquement
settings-network-method-dhcp-only = Automatiquement, DHCP seul
settings-network-method-manual = Manuellement
settings-network-method-link-local = Lien local uniquement
settings-network-method-shared = Partager cette connexion
settings-network-method-off = Désactivé
settings-network-router-v6 = Routeur IPv6
settings-network-address-detail-v4 = Avec son préfixe, par exemple 192.168.1.20/24
settings-network-address-detail-v6 = Avec son préfixe, par exemple fd00::20/64
settings-group-network-dns = DNS
settings-network-dns-auto = DNS automatique
settings-network-dns-auto-detail = Interroger aussi les serveurs du réseau
settings-network-dns-detail = Interrogés en premier. Séparer par des virgules.
settings-network-dns-search = Domaines de recherche
settings-network-dns-search-detail = Ajoutés aux noms sans point. ~domaine route seulement.
settings-network-dns-in-use = Serveurs utilisés
settings-network-changes = Modifications
settings-network-revert = Rétablir
settings-network-apply = Appliquer
settings-network-unsaved = Pas encore appliqué
settings-network-applying = Application…
settings-network-apply-failed = NetworkManager a refusé la modification : { $reason }
settings-network-error-no-address = { $family } est réglé sur Manuellement mais n’a pas d’adresse.
settings-network-error-bad-address = { $family } : « { $value } » n’est pas une adresse avec préfixe.
settings-network-error-bad-router = { $family } : « { $value } » n’est pas une adresse de routeur.
settings-network-error-address-v4 = Une adresse IPv4 n’est pas encore complète.
settings-network-error-address-v6 = Une adresse IPv6 n’est pas encore complète.
settings-network-error-bad-dns = « { $value } » n’est pas une adresse de serveur DNS.
settings-network-error-bad-domain = « { $value } » n’est pas un nom de domaine.
settings-network-ethernet-no-profile = Aucune connexion filaire enregistrée. Une fois un câble branché, NetworkManager en crée une.
settings-group-network-vpn = VPN
settings-network-vpn-none = Aucune connexion VPN
settings-network-vpn-add = Ajouter un VPN
settings-network-vpn-add-detail = Un fichier .conf WireGuard ou .ovpn OpenVPN
settings-network-vpn-import = Importer…
settings-network-vpn-import-title = Importer un VPN
settings-network-vpn-import-filter = Configurations VPN
settings-network-vpn-import-unknown = Seuls les fichiers .conf WireGuard et .ovpn OpenVPN peuvent être importés
settings-network-vpn-import-failed = Non importé : { $reason }
settings-network-vpn-import-no-nmcli = Non importé : nmcli n’est pas installé
bar-network-wifi = Wi-Fi
bar-network-wifi-hard-blocked = Wi-Fi — désactivé par l’interrupteur sans fil
bar-network-wifi-soft-blocked = Désactivé par le mode avion
bar-network-connecting = { $name } — connexion…
bar-network-secured = Sécurisé
bar-network-joining = Connexion…
bar-network-join-failed = Connexion impossible
bar-network-none-found = Aucun réseau trouvé
bar-network-other = Autres réseaux
bar-network-ethernet-connected = Ethernet — connecté
bar-network-ethernet-connecting = Ethernet — connexion…
bar-network-ethernet-unplugged = Ethernet — câble débranché
bar-network-ethernet-disconnected = Ethernet — non connecté
bar-network-disconnect = Se déconnecter de « { $name } »
bar-network-settings = Réglages réseau…
bar-network-join-other = Rejoindre un autre réseau…
bar-network-ethernet-connected-speed = Ethernet — connecté, { $speed }
bar-network-channel = canal { $channel }

## Top bar — sound
##
## The speaker in the top bar and the menu under it.

# Captions over the menu's groups: where sound plays, where it is recorded
# from, and the apps playing.
bar-sound-output = Sortie
bar-sound-input = Entrée
bar-sound-apps = Apps
# Screen-reader names of the sliders. $app is an app's name, e.g. Firefox.
bar-sound-output-volume = Volume de sortie
bar-sound-input-volume = Volume d’entrée
bar-sound-app-volume = Volume de { $app }
# Screen-reader names of the round mute buttons beside the sliders.
bar-sound-mute-output = Couper la sortie
bar-sound-mute-input = Couper l’entrée
bar-sound-mute-app = Couper { $app }
bar-sound-app-output-default = Par défaut
bar-sound-app-follow-default = Suivre la sortie par défaut
bar-sound-app-output = Sortie de { $app }
# Beside each output and input, in the shortcut column: what kind of device
# it is. Virtual is one made in software, such as a mix or an effect.
bar-sound-kind-bluetooth = Bluetooth
bar-sound-kind-usb = USB
bar-sound-kind-hdmi = HDMI
bar-sound-kind-virtual = Virtuel
bar-sound-kind-built-in = Intégré
bar-sound-kind-airplay = AirPlay
# The menu's last row, which opens the Mixer app.
bar-sound-open-mixer = Ouvrir le mixeur…
bar-sound-recording = Enregistrement
bar-sound-recording-stop-dictation = Arrêter la dictée
bar-sound-recording-dictation-settings = Réglages de la dictée…
# What a screen reader calls the indicator. $percent is a whole number and
# $device the output's name.
bar-sound-label = Son, { $percent } %, { $device }
bar-sound-label-muted = Son coupé, { $device }
bar-sound-label-none = Son, aucune sortie
bar-sound-label-recording = Micro utilisé par { $apps }
bar-join-title = Rejoindre « { $name } »
bar-join-body = Saisis le mot de passe de ce réseau Wi-Fi.
bar-join-body-wep = Saisis la clé WEP de ce réseau Wi-Fi.
bar-join-body-retry = Le mot de passe n’a pas été accepté. Saisis-le à nouveau.
bar-join-hidden-title = Rejoindre un réseau masqué
bar-join-hidden-body = Saisis le nom du réseau et sa sécurité.
bar-join-name = Nom du réseau
bar-join-password = Mot de passe
bar-join-show-password = Afficher le mot de passe
bar-join-security-none = Aucune
bar-join-cancel = Annuler
bar-join-join = Rejoindre
bar-network-label-disconnected = Réseau : non connecté
bar-network-label-off = Réseau : Wi-Fi désactivé
bar-network-label-hard-blocked = Réseau : Wi-Fi désactivé par l’interrupteur sans fil
bar-network-label-connecting = Réseau : connexion
bar-network-label-wired = Réseau : filaire, connecté
bar-network-label-wifi = Wi-Fi : connecté à { $name }, signal { $signal }
bar-network-label-limited = { $state }, pas d’Internet
bar-network-signal-weak = faible
bar-network-signal-fair = moyen
bar-network-signal-good = bon
bar-network-signal-excellent = excellent
schema-topbar-show-network-label = Afficher l’état du réseau
schema-topbar-show-network-description = L’indicateur Wi-Fi et filaire de la barre supérieure, avec un menu pour rejoindre un réseau. Présent là où NetworkManager est lancé.
schema-topbar-show-sound-label = Afficher le son
schema-topbar-show-sound-description = Le haut-parleur de la barre supérieure, avec un menu pour le volume, la sortie et l’entrée, et les apps qui jouent du son. Présent là où PipeWire est lancé.
schema-topbar-show-notifications-label = Afficher les notifications
schema-topbar-show-notifications-description = Une cloche dans la barre supérieure, avec un menu pour Ne pas déranger et les réglages des notifications.
schema-notifications-do-not-disturb-label = Ne pas déranger
schema-notifications-do-not-disturb-description = Les nouvelles notifications vont dans leur pile sans s’ouvrir, sauf les urgentes.

## otto-mixer: the PipeWire graph as a patchbay (Graph), and the sound
## server's rate and buffer size (Engine). A card is about 220 px wide; the
## toolbar and the banner share one line with their buttons.

audio-title = Mixeur
audio-window-title = Mixeur d’Otto — { $pane }
audio-pane-graph = Graphe
audio-pane-engine = Moteur
audio-no-server-title = Le serveur de son n’est pas lancé
audio-no-server-body = Le mixeur se connectera dès que PipeWire démarrera.
audio-no-server-start = Lancer PipeWire
audio-graph-empty = Rien à afficher avec ces filtres
audio-filter-audio = Audio
audio-filter-midi = MIDI
audio-filter-video = Vidéo
# Zooms the canvas so every card is in view.
audio-fit = Ajuster
# The toolbar's key to the wires: solid ones are kept by the audio service.
audio-legend-saved = Enregistrés
audio-legend-unsaved = Non enregistrés
# Headings over the canvas's default columns.
audio-column-sources = Sources
audio-column-between = Effets et périphériques virtuels
audio-column-destinations = Destinations
audio-column-midi-video = MIDI et vidéo
# The title bar's readout of the engine, e.g. "48 kHz · 256 · 5.3 ms".
audio-readout = { $rate } · { $frames } · { $ms } ms
# Saves every link on the canvas so the audio service puts them back.
audio-save-routing = Enregistrer le routage
# On the selected wire.
audio-save-link = Enregistrer le lien
audio-forget-link = Oublier
audio-remove-link = Supprimer
audio-service-down = Les liens enregistrés ne sont pas conservés tant que le service audio est arrêté.
audio-service-start = Lancer le service
# The sidebar's foot: whether the audio service is keeping saved links.
audio-service-on = Le service audio est actif
audio-service-off = Le service audio est arrêté
# What a card stands for, under its name.
audio-role-playing = Lit du son
audio-role-recording = Enregistre
audio-role-output-device = Périphérique de sortie
audio-role-input-device = Périphérique d’entrée
audio-role-virtual-output = Sortie virtuelle
audio-role-virtual-input = Entrée virtuelle
audio-role-airplay = Enceinte AirPlay
audio-role-duplex = Entrée et sortie
audio-role-midi = MIDI
audio-role-video = Vidéo
audio-role-other = Autre
# A folded row with more channels than fit, e.g. "8 channels".
audio-channels = { $count } canaux
# A sink's monitor ports folded into one row, e.g. "Monitor FL FR".
audio-monitor = Moniteur { $channels }
audio-state-running = En cours
audio-state-idle = Inactif
audio-state-suspended = Suspendu
audio-state-error = Erreur
audio-state-creating = Démarrage
audio-detail-app = App
audio-detail-class = Classe de média
audio-detail-state = État
# How saved links name this node across plugs and restarts.
audio-detail-identity = Enregistré sous
# Over the details panel's name.
audio-detail-selected = Sélection
audio-detail-format = Format
audio-detail-latency = Latence
audio-detail-delay = Décalage
# A channel count in the format, e.g. "F32 · 48 kHz · 2 ch".
audio-detail-channels = { $count ->
    [one] { $count } canal
    [many] { $count } canaux
   *[other] { $count } canaux
}
audio-detail-links = Liens
audio-detail-no-links = Aucun lien
# A connection the audio service keeps.
audio-detail-saved = Enregistré
# Saves one connection, from the details panel.
audio-save = Enregistrer
# Connections past the ones listed, e.g. "3 more".
audio-detail-more-links = { $count } de plus
# The node's raw PipeWire properties, folded away, e.g. "Properties (42)".
audio-detail-properties-count = Propriétés ({ $count })
audio-engine-title = Moteur
audio-engine-rate = Fréquence d’échantillonnage
audio-engine-rate-auto = { $rate }, choisie par le moteur
audio-engine-rate-forced = { $rate }, définie ici
# Lets the engine pick the value itself.
audio-engine-auto = Auto
# A sample rate, e.g. "48 kHz" or "44.1 kHz".
audio-khz = { $value } kHz
audio-engine-quantum = Taille du tampon
# Under the buffer tiles, e.g. "Default 1024, from 32 to 2048 frames".
audio-engine-quantum-range-short = Par défaut : { $default }, de { $min } à { $max } trames
audio-engine-intro = La fréquence d’exécution du serveur de son, et la quantité de son qu’il traite à chaque fois.
audio-engine-latency-now = Latence actuelle
# e.g. "256 frames at 48000 Hz"
audio-engine-frames-at = { $frames } trames à { $rate } Hz
# A value forced in this app rather than left to the engine.
audio-engine-set-here = Défini ici
audio-engine-rate-note = Les flux à d’autres fréquences sont rééchantillonnés.
# Milliseconds, alone after a large number, and with one.
audio-ms = ms
audio-ms-value = { $ms } ms
# A rate in a tight control, e.g. "48k" or "44.1k".
audio-khz-short = { $value }k
audio-engine-reset = Réinitialiser
audio-engine-note = Les changements s’appliquent immédiatement. Le service audio les rétablit au redémarrage du serveur de son.
audio-pane-devices = Périphériques
audio-devices-title = Périphériques
audio-devices-intro = Les changements s’appliquent immédiatement et le serveur de son les mémorise.
audio-devices-empty = Aucun périphérique audio
# Row labels on a device's card.
audio-devices-profile = Profil
audio-devices-codec = Codec
audio-devices-output-port = Port de sortie
audio-devices-input-port = Port d’entrée
# Where the device's volume is set: on its own hardware mixer, or in software.
audio-devices-volume = Contrôle du volume
audio-devices-volume-hardware = Matériel
audio-devices-volume-software = Logiciel
# When output and input differ, e.g. "Output: Hardware · Input: Software".
audio-devices-volume-output = Sortie : { $control }
audio-devices-volume-input = Entrée : { $control }
# A port with nothing plugged in, e.g. "Headphones (unplugged)".
audio-devices-unplugged = { $port } (débranché)
# Under a Bluetooth device's codecs.
audio-devices-codec-note = Changer de codec coupe le son un instant.
# Beside a device's name: the channels it records and plays now, e.g. "2 in · 2 out".
audio-devices-inputs = { $count ->
    [one] { $count } entrée
    [many] { $count } entrées
   *[other] { $count } entrées
}
audio-devices-outputs = { $count ->
    [one] { $count } sortie
    [many] { $count } sorties
   *[other] { $count } sorties
}
# Beside a device's name when its profile is Off.
audio-devices-off = Désactivé
# What a device is, under its name.
audio-devices-kind-bluetooth = Périphérique Bluetooth
audio-devices-kind-bluetooth-headphones = Casque Bluetooth
audio-devices-kind-bluetooth-headset = Casque-micro Bluetooth
audio-devices-kind-bluetooth-speaker = Enceinte Bluetooth
audio-devices-kind-usb = Audio USB
audio-devices-kind-built-in = Audio intégré
audio-devices-kind-other = Carte son

# The AirPlay speakers card under the device cards: a switch that has the
# audio service look for AirPlay speakers on the network.
audio-airplay-title = Enceintes AirPlay
audio-airplay-intro = Lecture sur les enceintes et récepteurs AirPlay du réseau.
audio-airplay-service-down = Les enceintes AirPlay n’apparaissent que tant que le service audio est lancé.
# { $package } is a package name, such as pipewire-zeroconf.
audio-airplay-missing-module = AirPlay nécessite { $package }, qui n’est pas installé.
# The command is typed as is; keep it untranslated.
audio-airplay-missing-avahi = AirPlay nécessite Avahi pour trouver les enceintes. Pour l’activer : systemctl enable --now avahi-daemon
audio-airplay-searching = Recherche d’enceintes sur le réseau…
# Beside a speaker that's playing now; the others say audio-airplay-tag.
audio-airplay-playing = Lecture
audio-airplay-tag = AirPlay
audio-airplay-delay = Les enceintes AirPlay jouent avec environ 2 secondes de retard et ne restent donc pas synchronisées avec la vidéo.
# The value of the Delay fact in the Graph's details panel.
audio-airplay-delay-short = Environ 2 s, via le réseau

## otto-mixer — Virtual devices: outputs, inputs and loopbacks the audio
## service makes. The cards are about 260 px wide; the form's labels sit in a
## column of about 78 px.

audio-pane-virtual = Périphériques virtuels
audio-virtual-title = Périphériques virtuels
audio-virtual-intro = Sorties, entrées et loopbacks créés par le service audio. Les apps les voient comme n’importe quel autre périphérique.
audio-virtual-service-down = Les périphériques virtuels n’existent que tant que le service audio est lancé.
audio-virtual-new-heading = Nouveau périphérique virtuel
audio-virtual-name = Nom
# Greyed out in the empty name field.
audio-virtual-name-placeholder = Mix de stream, Entrée d’appel…
audio-virtual-kind = Type
audio-virtual-channels = Canaux
audio-virtual-add = Ajouter
audio-virtual-kind-output = Sortie
audio-virtual-kind-input = Entrée
# Plays what reaches its input straight out of its output.
audio-virtual-kind-loopback = Loopback
audio-virtual-about-output = Les apps y jouent comme dans un haut-parleur. Ce qu’elles jouent sort par son moniteur, pour qu’une autre app l’enregistre.
audio-virtual-about-input = Les apps y enregistrent comme depuis un micro. Tout peut y être relié dans Graphe.
audio-virtual-about-loopback = Transmet son entrée directement à sa sortie. Il démarre sans lien : ses deux côtés se relient dans Graphe.
# Channel layouts. 5.1 and 7.1 are surround layouts; keep the numbers.
audio-virtual-mono = Mono
audio-virtual-stereo = Stéréo
audio-virtual-quad = Quad
audio-virtual-surround-51 = 5.1
audio-virtual-surround-71 = 7.1
audio-virtual-made-heading = Périphériques
audio-virtual-none = Aucun périphérique virtuel pour l’instant
# Under a device's name, e.g. "Output · Stereo".
audio-virtual-card-kind = { $kind } · { $channels }
# The service runs but the device has not appeared yet.
audio-virtual-state-waiting = En cours de création
audio-virtual-state-no-service = Créé au lancement du service audio
audio-virtual-rename = Renommer
audio-virtual-remove = Supprimer
audio-virtual-save-name = Enregistrer
audio-virtual-cancel = Annuler
# Example devices the offscreen preview shows when none are saved.
audio-virtual-sample-output = Mix de stream
audio-virtual-sample-input = Entrée d’appel
audio-virtual-sample-loopback = Retour micro

# The Graph section's view switch, in its toolbar: cards and wires, a grid
# of sources against destinations, or one row per path the sound takes.
audio-view-patchbay = Patchbay
audio-view-matrix = Matrice
audio-view-lanes = Voies
# The matrix's top-left corner: rows are where sound comes from, columns
# where it goes.
audio-matrix-corner = De ↓ · Vers →
# Over the Lanes view, which shows links but does not make them.
audio-lanes-note = Chaque voie suit le son de son point de départ à son point d’arrivée. Les liaisons se font dans Patchbay ou Matrice.
audio-lanes-empty = Rien n’est relié avec ces filtres
## otto-mixer — Effects: equalisers, limiters, compressors and noise
## suppression the audio service hosts, each sitting on a device. The list
## beside the editor is about 230 px wide; band cards are about 130 px wide.

audio-pane-effects = Effets
audio-effects-service-down = Les effets n’existent que tant que le service audio est lancé.
# List headings, shown in small capitals.
audio-effects-outputs = Effets de sortie
audio-effects-inputs = Effets d’entrée
audio-effects-none = Aucun pour l’instant
audio-effects-new = Nouvel effet
# Under an effect's name in the list, e.g. "Equaliser · Headphones".
audio-effects-caption = { $kind } · { $place }
# The list caption of an effect that is switched off.
audio-effects-caption-off = { $caption } · Désactivé
# Where an effect that sits on another effect is, e.g. "after Headphone EQ".
audio-effects-after = après { $name }
audio-effects-kind-equaliser = Égaliseur
audio-effects-kind-limiter = Limiteur
audio-effects-kind-compressor = Compresseur
audio-effects-kind-noise = Suppression du bruit
audio-effects-about-equaliser = Façonne le son avec jusqu’à dix bandes, ou un profil de casque issu d’AutoEQ.
audio-effects-about-limiter = Maintient les crêtes sous un plafond, pour que rien ne dépasse le niveau que tu as fixé.
audio-effects-about-compressor = Équilibre les passages forts et faibles, pour une écoute régulière.
audio-effects-about-noise = Retire le bruit de fond d’une voix. Pour les micros.
audio-effects-kind-voice = Nettoyage de la voix
audio-effects-about-voice = Retire ce que jouent les haut-parleurs, pour que les autres ne s'entendent pas, et au choix le bruit de fond constant, les clics du clavier, les grondements et le volume irrégulier. Pour les micros.
audio-effects-kind-speaker = Correction des haut-parleurs
audio-effects-about-speaker = Règle les haut-parleurs avec un fichier de réponse impulsionnelle, comme le réglage que livre le fabricant d’un portable. Peut d’abord couper les graves.
# A kind whose plugin is missing, in the new effect form. $package is a
# distribution package name; keep it as it is.
audio-effects-missing = Nécessite { $package }, qui n’est pas installé
# Over an effect whose plugin is missing.
audio-effects-missing-made = Cet effet nécessite { $package }, qui n’est pas installé : le service audio ne peut donc pas le créer.
audio-effects-new-heading = Nouvel effet
# Whether the effect is for what plays (output) or what is recorded (input).
audio-effects-side = Pour
audio-effects-side-output = Sortie
audio-effects-side-input = Entrée
# The device the new effect sits on.
audio-effects-device = Périphérique
audio-effects-no-device = Aucun périphérique
audio-effects-add = Ajouter l’effet
audio-effects-cancel = Annuler
# Beside the switch that turns the effect on and off.
audio-effects-on = Activé
audio-effects-remove = Supprimer
audio-effects-import = Importer
# The equaliser's preset pop-up, showing the preset last applied.
audio-effects-preset-custom = Personnalisé
audio-effects-preset-flat = Plat
audio-effects-preset-import = Importer un fichier AutoEQ…
# A preset imported from an AutoEQ file named after the headphones.
audio-effects-preset-autoeq = { $name } (AutoEQ)
audio-effects-import-title = Importer un profil AutoEQ
# File dialog filters.
audio-effects-import-filter = Profils AutoEQ (ParametricEQ.txt)
audio-effects-import-all = Tous les fichiers
audio-effects-imported =
    { $count ->
        [one] Une bande importée.
        [many] { $count } bandes importées.
       *[other] { $count } bandes importées.
    }
audio-effects-imported-skipped =
    { $count ->
        [one] Une bande importée
        [many] { $count } bandes importées
       *[other] { $count } bandes importées
    } ; { $skipped ->
        [one] un filtre a été ignoré.
        [many] { $skipped } filtres ont été ignorés.
       *[other] { $skipped } filtres ont été ignorés.
    }
audio-effects-import-failed = Ce fichier n’est pas un profil ParametricEQ d’AutoEQ.
audio-effects-import-unreadable = Ce fichier n’a pas pu être lu.
# The first step of the chain line when nothing plays through the effect.
audio-effects-chain-no-apps = Aucune app
# Heading of the frequency response curve, in small capitals.
audio-effects-response = Réponse
# The gain applied before the bands.
audio-effects-preamp = Préampli
audio-effects-band = Bande { $number }
audio-effects-band-low-shelf = Plateau bas
audio-effects-band-peak = Cloche
audio-effects-band-high-shelf = Plateau haut
audio-effects-band-low-pass = Passe-bas
audio-effects-band-high-pass = Passe-haut
# Band card rows: frequency, gain and Q (the band's width). Keep them short.
audio-effects-freq = Fréq.
audio-effects-gain = Gain
audio-effects-q = Q
audio-effects-add-band = Ajouter une bande
audio-effects-hint = Faire glisser un point de la courbe déplace une bande ; faire défiler dessus change sa largeur. Faire glisser une valeur sur le côté la modifie. Chaque changement s’entend aussitôt.
# Units. $value is already formatted, with its sign.
audio-effects-db = { $value } dB
audio-effects-hz = { $value } Hz
audio-effects-khz = { $value } kHz
audio-effects-seconds = { $value } s
# A compression ratio, e.g. "4.0:1".
audio-effects-ratio = { $value }:1
audio-effects-percent = { $value } %
audio-effects-param-input-gain = Gain d’entrée
audio-effects-param-limit = Plafond
audio-effects-param-release = Relâchement
audio-effects-param-threshold = Seuil
audio-effects-param-ratio = Ratio
audio-effects-param-attack = Attaque
audio-effects-param-knee = Coude
audio-effects-param-makeup = Gain de compensation
# How sure noise suppression must be that it hears a voice before it lets
# sound through.
audio-effects-param-voice-threshold = Seuil de voix
# How long sound keeps going through after the voice stops.
audio-effects-param-grace = Maintien
audio-effects-param-strength = Intensité
audio-effects-param-rumble = Couper les grondements
audio-effects-param-auto-gain = Égaliser le volume
audio-effects-param-clicks = Clics du clavier
audio-effects-level-in = Microphone
audio-effects-level-out = Nettoyé
audio-effects-listen = Écouter
audio-effects-listen-hint = Utilisez un casque, sinon le micro s'entend lui-même
# Noise suppression's Cleaned row: whether it lets the mic through.
audio-effects-gate-open = Micro ouvert
audio-effects-gate-closed = Coupé
# Tips under the noise suppression and voice cleanup controls.
audio-effects-hint-strength = Baissez-la pour laisser revenir un peu du son de la pièce si votre voix semble trop traitée.
audio-effects-hint-threshold = À quel point il doit être sûr que vous parlez avant d'ouvrir le micro. Restez silencieux et montez-le jusqu'à ce que Nettoyé indique Coupé ; baissez-le si vos premiers mots sont coupés.
audio-effects-hint-grace = Combien de temps le micro reste ouvert après que vous vous arrêtez. Montez-le si la fin des mots est coupée.
audio-effects-hint-cleaned = La partie grise, c'est le son retiré.
# Example effects the offscreen preview shows when none are saved.
audio-effects-sample-eq = EQ casque
audio-effects-sample-mic = Nettoyage micro
audio-effects-sample-preset = WH-1000XM5 (AutoEQ)
# Speaker correction: the impulse response file it plays through, and
# Choose File… to pick one.
audio-effects-impulse = Réponse impulsionnelle
audio-effects-impulse-none = Aucune pour l’instant, le son passe tel quel
audio-effects-choose-file = Choisir un fichier…
audio-effects-impulse-title = Choisir une réponse impulsionnelle
# File dialog filter.
audio-effects-impulse-filter = Réponses impulsionnelles (.irs, .wav, .flac)
audio-effects-impulse-failed = Cette réponse impulsionnelle n’a pas pu être copiée.
# $file is the impulse response's file name.
audio-effects-impulse-gone = { $file } manque dans le dossier de données d’Otto : le service audio ne peut donc pas créer cet effet. Choisis à nouveau le fichier.
# A switch and a frequency slider: sound below the frequency is cut.
audio-effects-param-highpass = Couper les graves sous
audio-effects-param-output-gain = Gain de sortie
# Importing an EasyEffects output preset into a speaker correction.
audio-effects-import-easyeffects = Importer un préréglage EasyEffects…
audio-effects-easyeffects-title = Importer un préréglage EasyEffects
# File dialog filter.
audio-effects-easyeffects-filter = Préréglages EasyEffects (.json)
audio-effects-easyeffects-failed = Ce fichier n’est pas un préréglage de sortie EasyEffects avec convolveur.
# $file is the impulse response the preset names.
audio-effects-easyeffects-find-kernel = La réponse impulsionnelle du préréglage, { $file }, n’est pas à côté. Choisis-la pour terminer l’importation.
audio-effects-easyeffects-stopped = Importation interrompue : le préréglage a besoin de sa réponse impulsionnelle.
audio-effects-easyeffects-imported = Préréglage importé avec { $file }.
audio-effects-easyeffects-imported-limiter = Préréglage importé avec { $file }, suivi d’un limiteur.
# $imported is one of the two lines above; $skipped lists the preset's
# effects this one doesn't do, from the names below.
audio-effects-easyeffects-skipped = { $imported } Ignoré : { $skipped }.
audio-effects-ee-bass-enhancer = amplificateur de basses
audio-effects-ee-multiband-compressor = compresseur multibande
audio-effects-ee-stereo-tools = outils stéréo
audio-effects-ee-limiter = limiteur
audio-effects-ee-filter = filtre

audio-pane-mixer = Mélangeur
audio-pane-status = État
audio-sidebar-advanced = Avancé
audio-status-line-on = Service audio actif
audio-status-line-off = Service audio arrêté
audio-status-short-device-missing = { $device } n'est pas connecté
audio-status-short-no-output = { $app } n'a pas de sortie
audio-status-short-dropouts = Coupures sur { $device }
audio-status-short-clipping = { $name } sature
audio-status-line-more = { $first } +{ $count }
audio-kind-hdmi = HDMI
audio-kind-virtual = Virtuel
audio-mixer-title = Mélangeur
audio-mixer-intro = Où le son est joué, à quel volume, et quelles apps l'utilisent.
audio-mixer-service-down = Les règles des apps et la baisse du son pendant les appels ne marchent que si le service audio tourne.
audio-mixer-outputs = Sorties
audio-mixer-apps = Apps en lecture
audio-mixer-inputs = Entrées
audio-mixer-calls-heading = Pendant les appels
audio-mixer-no-tuning = Aucun réglage
audio-mixer-tuning-off = { $name } (désactivé)
audio-mixer-used-by = Utilisé par { $apps }
audio-mixer-not-used = Aucune app n'enregistre depuis cette entrée
audio-mixer-no-outputs = Aucune sortie trouvée
audio-mixer-no-inputs = Aucune entrée trouvée
audio-mixer-nothing-playing = Rien n'est joué pour le moment.
audio-mixer-follow-default = Suivre la sortie par défaut
audio-mixer-default-output = Par défaut ({ $name })
audio-mixer-always-here = Toujours jouer { $app } ici
audio-mixer-calls-lower = Quand une app utilise le micro, baisser les autres apps à
audio-status-title = État
audio-effects-not-in-use = Inutilisé
audio-devices-details = Profil, codec et ports
audio-devices-sound = Son
audio-devices-sound-intro = Le son de cette sortie, pour chaque app qui y joue.
audio-devices-tuning = Réglage
audio-devices-compare = Comparer
audio-devices-loudness = Volume perçu
audio-devices-protect = Éviter la saturation
audio-devices-tuning-none = Aucun
audio-devices-tuning-edit = Modifier…
audio-devices-tuning-new = Nouvel égaliseur
audio-devices-tuning-new-name = EQ { $device }
audio-devices-compare-off = Désactivé
audio-devices-compare-on = Réglé
audio-devices-bt-title = Meilleur son ou micro
audio-devices-bt-about = En Bluetooth, un casque n'offre son meilleur son que micro coupé. Le profil casque-micro active le micro, mais le son passe en qualité téléphone.
audio-devices-bt-best = Meilleur son
audio-devices-bt-headset = Casque avec micro
audio-devices-bt-switch = Passer en casque-micro quand un appel a besoin du micro, puis revenir
audio-status-intro = Ce qui mérite votre attention, et où va le son en ce moment.
audio-status-worth-a-look = À voir
audio-status-nothing = Rien ne demande votre attention.
audio-status-playing = En lecture
audio-status-facts = En bref
audio-status-service-off = Le service audio est arrêté : les règles, les effets et les liens enregistrés ne sont pas appliqués.
audio-status-rule-missing = { $app } doit jouer sur { $device }, qui n'est pas connecté.
audio-status-stream-missing = { $app } a été envoyé vers un appareil qui n'est pas connecté.
audio-status-dropouts =
    { $count ->
        [one] 1 coupure sur { $device } ces 10 dernières minutes.
       *[other] { $count } coupures sur { $device } ces 10 dernières minutes.
    }
audio-status-raise-buffer = Passer à { $frames } trames
audio-status-boost = { $name } monte jusqu'à { $db } dB, les passages forts peuvent saturer.
audio-status-lower-preamp = Baisser le préampli de { $db } dB
audio-status-not-playing-anywhere = Pas encore relié
audio-status-fact-dropouts = Coupures, 10 dernières minutes
audio-status-dropouts-count = { $count }
audio-status-fact-delay = Délai
audio-status-delay = { $ms } ms ({ $frames } trames à { $rate })
audio-status-fact-service = Service audio
audio-status-service-is-on = En marche
audio-status-service-is-off = Arrêté
audio-status-fact-airplay = AirPlay
audio-status-airplay-off = Désactivé
audio-status-airplay-no-module = Activé, mais le module AirPlay de PipeWire n'est pas installé
audio-status-airplay-no-avahi = Activé, mais Avahi ne tourne pas
audio-status-airplay-found =
    { $count ->
        [0] Activé, recherche d'enceintes
        [one] Activé, 1 enceinte trouvée
       *[other] Activé, { $count } enceintes trouvées
    }
audio-virtual-recording-mix = Mix d'enregistrement
audio-virtual-recording-mix-add = Mix pour enregistrer
audio-virtual-hears-none = N'entend rien pour l'instant. Les apps apparaissent ici pendant leur lecture.
audio-engine-low-latency = Faible latence


## Sleep, hibernate, restart and shut down

settings-sleep = Mode veille
settings-sleep-detail = Pour l’inactivité, le capot, le bouton d’alimentation et les commandes Veille des menus
settings-sleep-detail-hibernate = Pour l’inactivité, le capot, le bouton d’alimentation et les commandes Veille des menus. Hiberne après { $duration } de veille
settings-sleep-detail-hibernate-unknown = Pour l’inactivité, le capot, le bouton d’alimentation et les commandes Veille des menus. Hiberne après un certain temps de veille, fixé par le système
settings-sleep-detail-no-hibernate = Cet ordinateur ne peut pas hiberner, il se met donc en veille
settings-group-plugged-in = Sur secteur
settings-group-on-battery = Sur batterie
settings-group-sleep = Veille
settings-screen-off-after = Éteindre l’écran après
settings-sleep-after = Mettre en veille après
settings-hibernate-after = Hiberner après
settings-choice-sleep-suspend = Suspendre
settings-choice-sleep-suspend-then-hibernate = Suspendre, puis hiberner
settings-choice-sleep-hibernate = Hiberner
bar-otto-sleep = Veille
bar-otto-hibernate = Hiberner
bar-otto-restart = Redémarrer…
bar-otto-shut-down = Éteindre…
bar-restart-title = Redémarrer maintenant ?
bar-restart-body = Ce qui n'est pas enregistré dans tes apps sera perdu.
bar-restart-grant = Redémarrer
bar-shutdown-title = Éteindre maintenant ?
bar-shutdown-body = Ce qui n'est pas enregistré dans tes apps sera perdu.
bar-shutdown-grant = Éteindre
schema-power-management-sleep-label = Mode veille
schema-power-management-sleep-description = Comment l’ordinateur se met en veille : en cas d’inactivité, à la fermeture du capot, par le bouton d’alimentation et par les boutons de veille. Avec Cmd enfoncé sur un bouton de veille, il hiberne, ou se suspend si Hiberner est choisi.
schema-power-management-hibernate-delay-label = Hiberner après
schema-power-management-hibernate-delay-description = Combien de temps l’ordinateur reste en veille avant d’hiberner, quand le Mode veille est Suspendre, puis hiberner.
schema-power-management-ac-lock-label = Verrouiller après
schema-power-management-ac-lock-description = Secondes sans activité avant le verrouillage de la session sur secteur. 0 ne verrouille jamais.
schema-power-management-ac-screen-off-label = Éteindre les écrans après
schema-power-management-ac-screen-off-description = Secondes sans activité avant l’extinction des écrans sur secteur. 0 jamais.
schema-power-management-ac-sleep-label = Mettre en veille après
schema-power-management-ac-sleep-description = Secondes sans activité avant la mise en veille de l’ordinateur sur secteur, selon le Mode veille. 0 jamais.
schema-power-management-battery-lock-label = Verrouiller après
schema-power-management-battery-lock-description = Secondes sans activité avant le verrouillage de la session sur batterie. 0 ne verrouille jamais.
schema-power-management-battery-screen-off-label = Éteindre les écrans après
schema-power-management-battery-screen-off-description = Secondes sans activité avant l’extinction des écrans sur batterie. 0 jamais.
schema-power-management-battery-sleep-label = Mettre en veille après
schema-power-management-battery-sleep-description = Secondes sans activité avant la mise en veille de l’ordinateur sur batterie, selon le Mode veille. 0 jamais.
greeter-power-hibernate-denied = Hibernation non autorisée
greeter-power-hibernate-failed = Impossible d'hiberner
lock-power-hibernate-denied = Hibernation non autorisée
lock-power-hibernate-failed = Impossible d'hiberner : { $error }
