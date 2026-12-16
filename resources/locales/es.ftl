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

common-open = Abrir
common-save = Guardar
common-cancel = Cancelar
common-add = Añadir
common-remove = Quitar
common-quit = Salir
common-cut = Cortar
common-copy = Copiar
common-paste = Pegar
common-rename = Cambiar nombre
common-delete = Eliminar
common-replace = Reemplazar
common-move = Mover


## Dock
##
## The dock's context menus. "Dock" is a product noun and stays untranslated.
## A tick prefixes the label when the setting is on; it is part of the string
## so the tick and the text can be reordered together if a language needs it.

dock-auto-hide = Ocultar automáticamente
dock-auto-hide-on = ✓ Ocultar automáticamente
dock-magnification = Aumento
dock-magnification-on = ✓ Aumento
dock-position-bottom = Abajo
dock-position-bottom-on = ✓ Abajo
dock-position-left = Izquierda
dock-position-left-on = ✓ Izquierda
dock-position-right = Derecha
dock-position-right-on = ✓ Derecha

# Shown on an app's icon when the app is not running.
dock-open = Abrir
# Pins an application to the dock so it stays after it quits.
dock-keep-in-dock = Mantener en el Dock
dock-keep-in-dock-on = ✓ Mantener en el Dock
dock-quit = Salir


## Settings — pane names
##
## The sidebar of the settings application. These are short by necessity: the
## sidebar does not grow to fit them.

settings-pane-general = General
settings-pane-appearance = Apariencia
settings-pane-displays = Pantallas
settings-pane-dock = Dock
settings-pane-top-bar = Barra superior
settings-pane-tiling = Mosaico
settings-pane-keyboard = Teclado
settings-pane-pointing = Trackpad y ratón
settings-pane-sound = Sonido
settings-pane-power = Energía
settings-pane-lock-and-login = Bloqueo e inicio de sesión
settings-pane-search = Búsqueda
settings-pane-agents = Agentes
settings-pane-about = Acerca de
settings-sidebar-search = Buscar
settings-sidebar-search-none = Ningún ajuste coincide con «{ $query }»
settings-group-about-machine = Acerca de este equipo
settings-about-version-line = Versión { $version }
settings-about-computer-name = Nombre del equipo
settings-about-os = Sistema operativo
settings-about-kernel = Kernel
settings-about-processor = Procesador
settings-about-memory = Memoria
settings-about-memory-gb = { $size } GB


## Settings — General

settings-group-appearance = Apariencia
settings-colour-scheme = Esquema de color
settings-accent-colour = Color de acento
settings-rounded-corners = Esquinas redondeadas
settings-frosting = Efecto esmerilado
settings-frosting-detail = El material translúcido y difuminado tras el dock, la barra y los paneles del escritorio
settings-window-controls = Controles de ventana
settings-maximize-button = Botón de maximizar
settings-maximize-button-detail = Muestra el punto de ampliar; un doble clic en la barra de título también amplía
settings-font = Tipo de letra del sistema
settings-gtk-theme = Tema GTK

settings-group-desktop = Escritorio
settings-background-colour = Color de fondo
settings-background-image = Imagen de fondo
settings-background-image-detail = Elegida a través del selector de archivos del portal de escritorio
settings-background-layout = Ajuste
settings-background-zoom = Zoom
settings-background-position-x = Posición horizontal
settings-background-position-y = Posición vertical
settings-background-position-detail = O haz clic en la parte de la imagen que debe quedar a la vista
settings-desktop-widget = Widget de fondo
settings-desktop-widget-needs-ewwii = Necesita ewwii, que no está instalado
# { $folder } is a path such as ~/.config/otto/widgets/ewwii.
settings-desktop-widget-detail = Dibujado por ewwii. Añade tus propios widgets en { $folder }
# Stands in for the wallpaper thumbnail when the file cannot be decoded.
settings-background-image-unavailable = No se puede mostrar
settings-show-desk = Mostrar archivos en el escritorio
settings-show-desk-detail = Los archivos de la carpeta Escritorio, detrás de las ventanas

settings-group-desk = Escritorio
settings-group-side-canvas = Lienzo lateral
settings-canvas-show-in-expose = Mostrar en Exposé
settings-canvas-show-in-expose-detail = El lienzo lateral se queda a la derecha de Exposé. Desactivado, se desvanece mientras Exposé está abierto
settings-desk-folder = Carpeta
settings-desk-folder-default = Tu carpeta Escritorio
settings-desk-choose-folder-title = Elige una carpeta para el escritorio
settings-desk-layout = Tamaño y posición
settings-desk-layout-edit = Editar…
settings-desk-layout-reset = Restablecer
settings-desk-layout-fill = Ocupa toda la pantalla. Editar muestra tiradores en el escritorio para colocarlo
settings-desk-layout-placed = Colocado a mano. Restablecer hace que vuelva a ocupar toda la pantalla
settings-desk-icon-size = Tamaño de los iconos
settings-desk-arrange = Disposición
settings-desk-arrange-grid = Cuadrícula ordenada
# Icons stay where they are dragged, snapped to the grid.
settings-desk-arrange-free = Libre
settings-desk-arrange-detail = Cuadrícula ordenada mantiene los iconos en orden. Libre deja cada uno donde lo sueltas, ajustado a la cuadrícula
settings-desk-overflow = Cuando los iconos no caben
settings-desk-overflow-scroll = Desplazar
settings-desk-overflow-stack = Mostrar en superposición
settings-desk-overflow-detail = Desplazar mueve la cuadrícula. Mostrar en superposición deja el resto en la última casilla y los abre sobre las ventanas

settings-group-pointer-and-icons = Puntero e iconos
settings-cursor-theme = Tema del cursor
settings-cursor-size = Tamaño del cursor
settings-icon-theme = Tema de iconos

settings-group-app-menu = Menús de las aplicaciones
settings-show-app-menu = Mostrar los menús de las aplicaciones
settings-show-app-menu-detail = Junto al nombre de la aplicación activa. Las aplicaciones abiertas mientras esté desactivado conservan el menú en su propia ventana

settings-group-clock = Reloj
settings-show-clock = Mostrar fecha y hora
settings-show-clock-detail = En el extremo derecho de la barra superior
settings-clock-format = Formato
settings-clock-format-detail = También sirve cualquier formato strftime, como clock_format en [topbar] del archivo de configuración
settings-clock-format-automatic = { $preview } (predeterminado del idioma)

settings-group-window-switcher = Selector de ventanas
settings-follow-cursor = Mostrar en la pantalla del puntero

settings-group-language = Idioma
settings-display-language = Idioma de la interfaz

settings-group-configuration = Configuración
settings-configuration-file = Archivo de configuración
# Shown in place of the file's path when the compositor does not answer.
settings-configuration-file-unknown = desconocido: el compositor no responde


## Settings — Displays

settings-display-active = Activa
settings-display-active-detail = Una pantalla inactiva conserva su lugar en la disposición
settings-display-primary = Usar como principal
settings-display-primary-detail = El dock y la barra están en la pantalla principal
settings-display-x-position = Posición X
settings-display-y-position = Posición Y
settings-display-x-position-detail = Esquina superior izquierda en el espacio de coordenadas del escritorio
settings-display-width = Anchura
settings-display-width-detail = Píxeles. Una salida sin cabezal puede tener cualquier tamaño
settings-display-height = Altura
settings-display-refresh = Frecuencia de actualización
settings-display-refresh-detail = Hercios: cada cuánto se envía un fotograma a la transmisión
settings-display-resolution = Resolución
settings-display-scale = Escala de la pantalla
settings-display-scale-detail = Se aplica en el siguiente inicio de sesión. El escritorio no se reajusta en vivo
settings-display-subpixel = Texto por subpíxeles
settings-display-subpixel-detail = Hace el texto más nítido en pantallas LCD. Si las letras muestran bordes de colores, prueba BGR. Se aplica en el siguiente inicio de sesión
settings-display-subpixel-vrgb = RGB vertical
settings-display-subpixel-vbgr = BGR vertical
settings-display-subpixel-off = Desactivado
settings-renderer = Renderizador
settings-renderer-detail = Afecta a la sesión iniciada desde la pantalla de bienvenida. Las sesiones en ventana siempre usan OpenGL. Se aplica en el siguiente inicio de sesión.
settings-renderer-no-vulkan-detail = Vulkan no está disponible aquí, así que Otto dibuja con OpenGL.
settings-renderer-windowed-detail = Las sesiones en ventana siempre usan OpenGL. Se cambia desde una sesión iniciada en la pantalla de bienvenida.

# Shown when the compositor reports no outputs at all.
settings-display-none = Sin pantallas
settings-display-none-detail = El compositor no controla ninguna salida
# Under the display arrangement canvas, explaining what clicking one does.
settings-arrangement-hint = Haz clic en una pantalla para cambiar sus ajustes abajo

settings-virtual-displays = Pantallas virtuales
# $count is how many headless outputs exist. These are streamed to other
# machines rather than shown on a panel.
settings-virtual-displays-detail =
    { $count ->
        [one] { $count } salida sin cabezal, transmitida por PipeWire. Quitar retira la seleccionada
        [many] { $count } salidas sin cabezal, transmitidas por PipeWire. Quitar retira la seleccionada
       *[other] { $count } salidas sin cabezal, transmitidas por PipeWire. Quitar retira la seleccionada
    }
# Pill on a row whose setting the compositor cannot apply until it restarts.
# Kept short: it is drawn inside a badge beside the row's label.
settings-restart-required = Requiere reinicio


## Settings — Dock

settings-dock-size = Tamaño
settings-dock-position = Posición en la pantalla
settings-dock-autohide = Ocultar automáticamente
settings-dock-magnification = Aumento
settings-group-magnification-and-icons = Aumento e iconos
settings-dock-magnification-amount = Nivel de aumento
settings-dock-tint-icons = Teñir iconos
settings-switcher-colorize-icons = Teñir el selector
settings-dock-icon-tint = Tinte de los iconos
settings-dock-icon-tint-strength = Intensidad del tinte


## Settings — Tiling

settings-tiling-intro = Un escritorio en mosaico llena la pantalla con sus ventanas, una junto a otra. Estos son los valores predeterminados; cada escritorio puede cambiar su espaciado.
settings-tiling-decoration = Decoración en mosaico
settings-group-tiling-gaps = Espaciado
settings-tiling-inner-gap = Entre ventanas
settings-tiling-outer-gap = Alrededor de las ventanas
settings-tiling-smart-gaps = Sin espaciado con una sola ventana
settings-group-tiling-keyboard = Teclado
settings-tiling-resize-step = Paso de redimensionado
settings-group-tiling-animation = Animación
settings-tiling-layout-duration = Cambio de disposición
settings-tiling-layout-bounce = Rebote de la disposición
settings-tiling-mode-duration = Entrar en modo mosaico
settings-tiling-mode-bounce = Rebote del modo mosaico


## Settings — Keyboard

settings-key-repeat-delay = Retardo de repetición de tecla
settings-key-repeat-rate = Velocidad de repetición de tecla
settings-press-and-hold-accents = Acentos al mantener
settings-group-input-source = Fuente de entrada
settings-xkb-layout-nth = Distribución { $n }
settings-xkb-layout-default = Predeterminada del sistema
settings-xkb-layout-remove = Quitar esta distribución
settings-xkb-layouts = Distribuciones
settings-xkb-layouts-detail = Hasta cuatro, en orden. La sesión empieza con la primera.
settings-xkb-variant = Variante
settings-xkb-variant-standard = Estándar
settings-xkb-switch = Cambiar de distribución con
settings-xkb-switch-detail = Las teclas que pasan a la siguiente distribución.
settings-xkb-switch-none = Ninguna
settings-xkb-show-in-bar = Mostrar en la barra
settings-xkb-options = Opciones
settings-group-shortcuts = Atajos
# Names of keys in a shortcut, shown after the modifier symbols.
key-name-ctrl = Ctrl
key-name-alt = Alt
key-name-shift = Mayús
key-name-super = Super
key-name-return = Intro
key-name-tab = Tab
key-name-page-up = Re Pág
key-name-page-down = Av Pág
key-name-backspace = Retroceso
key-name-delete = Supr
key-name-home = Inicio
key-name-end = Fin
key-name-space = Espacio
key-name-escape = Esc
key-name-brightness-up = Más brillo
key-name-brightness-down = Menos brillo
key-name-volume-up = Subir volumen
key-name-volume-down = Bajar volumen
key-name-mute = Silencio
key-name-mic-mute = Silenciar micrófono
key-name-play = Reproducir
key-name-pause = Pausa
key-name-next-track = Pista siguiente
key-name-previous-track = Pista anterior
key-name-stop = Detener
# The shortcuts table in the Keyboard pane and its New Shortcut sheet.
settings-shortcuts-title = Atajos de teclado
settings-shortcuts-done = Hecho
settings-shortcuts-row = Atajos de teclado
settings-shortcuts-row-detail = Las teclas que abren apps, mueven ventanas y más.
settings-shortcuts-customise = Personalizar…
settings-shortcuts-search = Buscar atajos
# Above the shortcuts table: how a shortcut is changed.
# Where a shortcut has no keys. Lower case: it reads as a value.
settings-shortcuts-unset = ninguno
settings-shortcuts-listening = Pulsa teclas…
settings-shortcuts-none = Aún no hay atajos
settings-shortcuts-no-match = Nada coincide con esa búsqueda
settings-shortcuts-restore = Restaurar valores predeterminados
# $keys is a combination drawn as symbols, $action the label of the
# shortcut that has it now.
settings-shortcuts-conflict = { $keys } lo usa «{ $action }».
settings-shortcuts-replace = Reemplazar
settings-shortcuts-name = Nombre
settings-shortcuts-kind-run = Ejecutar un comando
settings-shortcuts-kind-open = Abrir una app
settings-shortcuts-kind-action = Acción de Otto
settings-shortcuts-command = Comando
settings-shortcuts-app = App
settings-shortcuts-record = Grabar
settings-shortcuts-add-line = Añadir
settings-shortcuts-edit = Editar…
settings-shortcuts-choose-action = Elige una acción…
settings-shortcuts-draft-conflict = { $keys } lo usa «{ $action }». Este atajo se lo quedará.
# browser, terminal, files and firefox.desktop are literal values: keep them.
# The groups the shortcuts table lists actions under.
settings-shortcuts-group-launch = Abrir
settings-shortcuts-group-windows = Ventanas
settings-shortcuts-group-tiling = Mosaico
settings-shortcuts-group-apps = Apps
settings-shortcuts-group-workspaces = Escritorios y Exposé
settings-shortcuts-group-capture = Captura y voz
settings-shortcuts-group-media = Multimedia y brillo
settings-shortcuts-group-system = Sistema
settings-shortcuts-group-custom = Personalizados
# What each shortcut does, as the shortcuts table lists it.
settings-shortcut-canvas-toggle = Mostrar u ocultar el lienzo lateral
settings-shortcut-close-window = Cerrar ventana
settings-shortcut-maximize-window = Maximizar ventana
settings-shortcut-tile-left = Ajustar ventana a la izquierda
settings-shortcut-tile-right = Ajustar ventana a la derecha
settings-shortcut-tiling-toggle = Activar o desactivar el mosaico
settings-shortcut-focus-left = Enfocar el mosaico de la izquierda
settings-shortcut-focus-right = Enfocar el mosaico de la derecha
settings-shortcut-focus-up = Enfocar el mosaico de arriba
settings-shortcut-focus-down = Enfocar el mosaico de abajo
settings-shortcut-move-left = Mover ventana a la izquierda
settings-shortcut-move-right = Mover ventana a la derecha
settings-shortcut-move-up = Mover ventana arriba
settings-shortcut-move-down = Mover ventana abajo
settings-shortcut-split-horizontal = Dividir la siguiente ventana en horizontal
settings-shortcut-split-vertical = Dividir la siguiente ventana en vertical
settings-shortcut-grow-width = Ensanchar mosaico
settings-shortcut-shrink-width = Estrechar mosaico
settings-shortcut-grow-height = Alargar mosaico
settings-shortcut-shrink-height = Acortar mosaico
settings-shortcut-equalize = Igualar el tamaño de los mosaicos
settings-shortcut-floating-toggle = Hacer flotar o encajar la ventana
settings-shortcut-focus-mode-toggle = Cambiar entre ventanas flotantes y en mosaico
settings-shortcut-focus-mode-toggle-detail = Lleva el teclado entre las ventanas flotantes y las del mosaico
settings-shortcut-next-app = App siguiente
settings-shortcut-previous-app = App anterior
settings-shortcut-next-window = Siguiente ventana de esta app
settings-shortcut-quit-app = Salir de la app en el selector
settings-shortcut-quit-app-detail = Cierra la app resaltada en el selector de apps
settings-shortcut-show-all = Mostrar todas las ventanas
settings-shortcut-show-desktop = Mostrar el escritorio
settings-shortcut-brightness-up = Más brillo
settings-shortcut-brightness-down = Menos brillo
settings-shortcut-volume-up = Subir volumen
settings-shortcut-volume-down = Bajar volumen
settings-shortcut-mute = Silencio
settings-shortcut-play-pause = Reproducir o pausar
settings-shortcut-next-track = Pista siguiente
settings-shortcut-previous-track = Pista anterior
settings-shortcut-stop = Detener la reproducción
settings-shortcut-quit = Salir de Otto
settings-shortcut-lock = Bloquear la pantalla
settings-shortcut-scale-up = Agrandar todo
settings-shortcut-scale-down = Reducir todo
settings-shortcut-rotate = Girar la pantalla
settings-shortcut-decorations = Cambiar quién dibuja las barras de título
settings-shortcut-decorations-detail = Alterna cada ventana entre dibujar su propia barra de título y que la dibuje Otto
settings-shortcut-scene-snapshot = Guardar una instantánea de la escena
settings-shortcut-skp-snapshot = Guardar una instantánea del renderizado
settings-shortcut-launcher = Abrir el lanzador
settings-shortcut-find-window = Buscar una ventana
settings-shortcut-emoji = Selector de emojis
settings-shortcut-stash-add = Añadir la selección a Stash
settings-shortcut-stash-region = Añadir una zona de la pantalla a Stash
settings-shortcut-stash-send = Enviar Stash a Ask
settings-shortcut-stash-cancel = Vaciar Stash
settings-shortcut-dictate = Dictar
settings-shortcut-dictate-ask = Preguntar por voz
settings-shortcut-open-terminal = Abrir la terminal
settings-shortcut-open-browser = Abrir el navegador
settings-shortcut-open-files = Abrir Archivos
# A command or app with no label of its own. $command and $app are
# literal, as the config writes them.
settings-shortcut-run = Ejecutar { $command }
settings-shortcut-open = Abrir { $app }
# $number counts from 1.
settings-shortcut-workspace = Ir al escritorio { $number }
settings-shortcut-screen = Llevar el puntero a la pantalla { $number }


## Settings — Trackpad & Mouse

settings-group-trackpad = Trackpad
settings-tap-to-click = Tocar para pulsar
settings-tap-and-drag = Tocar y arrastrar
settings-drag-lock = Bloqueo de arrastre
settings-click-method = Método de clic
settings-ignore-while-typing = Ignorar mientras se escribe
settings-natural-scrolling = Desplazamiento natural
settings-left-handed = Zurdo
settings-middle-click-emulation = Emulación de clic central
settings-group-pointer = Puntero
settings-tracking-speed = Velocidad de seguimiento
settings-pointer-acceleration = Aceleración
settings-scrolling-speed = Velocidad de desplazamiento


## Settings — Sound

settings-interface-sounds = Sonidos de la interfaz
settings-sound-theme = Tema de sonido
settings-group-sound-output = Dispositivos de salida
settings-group-sound-input = Dispositivos de entrada
settings-sound-output-device = Dispositivo de salida
settings-sound-input-device = Dispositivo de entrada
settings-sound-volume = Volumen
settings-sound-mute = Silenciar
settings-sound-no-outputs = No hay dispositivos de salida
settings-sound-no-inputs = No hay dispositivos de entrada
settings-sound-unavailable = Ningún servidor de sonido responde. El sonido necesita PipeWire con pipewire-pulse, o PulseAudio, y pactl.
settings-sound-show = Mostrar
settings-sound-view-playback = Reproducción
settings-sound-view-recording = Grabación
settings-sound-view-configuration = Configuración
settings-sound-port = Puerto
settings-sound-unplugged = desconectado
settings-sound-default = Usar como predeterminado
settings-sound-profile = Perfil
settings-sound-no-playback = Ninguna app está reproduciendo sonido
settings-sound-no-recording = Ninguna app está grabando sonido
settings-sound-no-cards = No hay tarjetas de sonido


## Settings — Power

settings-manage-lid-switch = Gestionar el interruptor de la tapa
settings-manage-lid-switch-detail = Otto pone el ordenador en reposo al cerrar la tapa en lugar de logind
settings-on-lid-close = Al cerrar la tapa
settings-on-lid-close-detail = Entra en reposo según el Modo de reposo. Sigue activo con una pantalla externa o una conexión remota
settings-on-power-button = Botón de encendido


## Settings — Lock & Login

settings-group-lock = Bloqueo
settings-lock-after = Bloquear tras
settings-lock-screen = Pantalla de bloqueo
settings-lock-screen-detail = Se aplica la próxima vez que se bloquee la pantalla
settings-lock-screen-arguments = Argumentos de la pantalla de bloqueo
settings-lock-on-suspend = Bloquear al entrar en reposo
settings-group-login = Inicio de sesión
settings-greeter = Pantalla de bienvenida
settings-greeter-detail = Se aplica en el siguiente inicio de sesión
settings-greeter-arguments = Argumentos de la pantalla de bienvenida
settings-group-start-at-login = Abrir al iniciar sesión
settings-startup-bar = Barra superior
settings-startup-bar-detail = La barra de la parte superior de la pantalla
settings-startup-islands = Isla dinámica
settings-startup-islands-detail = Notificaciones, actividades y diálogos del sistema
settings-startup-dictate = Dictado
settings-startup-dictate-detail = Voz a texto en cualquier campo de texto
settings-startup-stash = Reserva
settings-startup-stash-detail = La tarjeta que reúne lo que quieres preguntar en Preguntar
settings-startup-canvas = Panel de agentes
settings-startup-canvas-detail = El lienzo lateral que aparece al deslizar desde el borde derecho
settings-startup-add = Añadir comando
settings-startup-add-detail = Escribe un comando y pulsa Intro. Se aplica al próximo inicio de sesión
settings-startup-choose-title = Elige una app o un programa
settings-startup-filter-apps = Aplicaciones
settings-startup-filter-all = Todos los archivos
settings-startup-xdg-detail = Las entradas de ~/.config/autostart y /etc/xdg/autostart. Se aplica al próximo inicio de sesión
settings-startup-apps = Apps de inicio
settings-startup-apps-otto = Solo Otto
settings-startup-apps-xdg = Otto + XDG
settings-startup-list = Apps que se abren al iniciar sesión
settings-startup-menu-app = App o programa…
settings-startup-menu-command = Comando…
settings-startup-open-config = Abrir archivo de configuración
settings-lock-never = Nunca
settings-value-on = Activado
settings-value-off = Desactivado
settings-value-empty = Ninguno
settings-locked-by-admin = Establecido por tu administrador
settings-saved-for-everyone = Se guarda para todos en este ordenador, con la contraseña de un administrador
settings-overrides-system = Sustituye el ajuste de todo el sistema: { $value }
settings-use-system-setting = Restablecer
settings-system-wide-row = Para todos en este ordenador
settings-system-wide-detail = Hacer que sean los ajustes iniciales de cada usuario
settings-system-wide-button = Guardar para todo el sistema…
settings-system-wide-title = Guardar los ajustes de { $pane } para todos
settings-system-wide-body = Todos en este ordenador empiezan con estos ajustes. Pueden cambiarlos para sí mismos, salvo que los bloquees.
settings-system-wide-lock = No dejar que otros usuarios los cambien
settings-system-wide-save = Guardar para todos
settings-system-wide-waiting = Esperando la contraseña de un administrador…
settings-system-wide-cancelled = No se ha guardado nada.
settings-login-background-failed = No se pudo cambiar el fondo de la pantalla de inicio de sesión
settings-login-background-not-image = No es una imagen PNG, JPEG ni WebP
settings-login-background-too-large = Ocupa más de 20 MB
settings-images-filter = Imágenes
# The auto-lock interval pop-up.
settings-interval-minutes =
    { $count ->
        [one] { $count } minuto
       *[other] { $count } minutos
    }
settings-interval-hours =
    { $count ->
        [one] { $count } hora
       *[other] { $count } horas
    }
settings-interval-seconds =
    { $count ->
        [one] { $count } segundo
       *[other] { $count } segundos
    }


## Settings — Search
##
## The file index Files searches, which LocalSearch keeps. These rows show
## what it is doing and change what it looks at, through the [search] section
## of Otto's configuration.

settings-search-intro = Archivos busca en un índice de tus archivos que LocalSearch mantiene al día en segundo plano.
# The row showing what the indexer is doing.
settings-search-index = Índice de archivos
settings-search-checking = Comprobando…
# $files is already written with its digits grouped, such as 48,210.
settings-search-idle = Al día · { $files } archivos
settings-search-idle-uncounted = Al día
# $percent is how far through the indexer is, 0 to 99.
settings-search-indexing = Indexando… { $percent } %
# $minutes is the indexer's own estimate, rounded up.
settings-search-indexing-minutes = Indexando… { $percent } % · quedan unos { $minutes } min
settings-search-indexing-hours = Indexando… { $percent } % · quedan unas { $hours } h
settings-search-paused = En pausa
settings-search-paused-detail = El indexador se pausa con poca batería o poco espacio en disco, y cuando una app se lo pide. Luego sigue solo.
# Under a Start button. A search starts the indexer by itself too.
settings-search-stopped = No está en marcha. Una búsqueda lo inicia, o puedes iniciarlo ahora.
settings-search-start = Iniciar
settings-search-missing = No instalado
# localsearch is the package name; keep it as is.
settings-search-missing-detail = La búsqueda de archivos necesita el paquete localsearch. Instálalo y vuelve a abrir esta página.
# What goes between groups of three digits in a count: 48,210. Written as
# a string so a space survives.
settings-search-digit-separator = { "." }
# The heading over the folders, switches and Re-index.
settings-search-looks-in = Qué se indexa
settings-search-folders = Carpetas
# The home folder, in the list of folders the index looks in.
settings-search-folder-home = Carpeta personal
settings-search-folders-none = Ninguna
# The row under the folders, whose button opens a folder picker.
settings-search-add-folder = Añadir carpeta
settings-search-choose = Elegir…
settings-search-add-folder-detail = La búsqueda mira en cada carpeta y en todo lo que contiene
# $folder is the folder just chosen, named as the list names it.
settings-search-folder-duplicate = { $folder } ya está en la lista
# $folder is the folder just chosen; $parent is the listed folder it is in,
# such as Home.
settings-search-folder-covered = { $folder } ya se busca, como parte de { $parent }
# Under Folders when the list is empty.
settings-search-folders-empty = No se indexa nada, así que la búsqueda no encontrará archivos
# The title of the folder picker.
settings-search-choose-folder-title = Elige una carpeta para buscar
settings-search-picker-failed = No se pudo abrir el selector de carpetas
# Leaves out folders that hold a .git folder, which is to say code.
settings-search-skip-repos = Omitir repositorios de código
settings-search-skip-repos-detail = Deja fuera cualquier carpeta que tenga dentro una carpeta .git
settings-search-removable = Buscar en unidades extraíbles
settings-search-removable-detail = Indexa memorias USB y otras unidades mientras están conectadas
settings-search-reindex = Reindexar la carpeta personal
# The button on the Re-index Home row.
settings-search-reindex-button = Reindexar
settings-search-reindex-detail = Para cuando los resultados parezcan desfasados. Se vuelve a revisar todo tu carpeta personal.
settings-search-reindex-asked = El indexador va a revisar de nuevo tu carpeta personal. Puede tardar un rato.
settings-search-reindex-failed = No se pudo contactar con el indexador. ¿Está en marcha?


## Settings — Agents
##
## The agents Ask sends requests to, read from agents.toml. Changes wait for
## Apply, which saves the file and restarts the agent service.

settings-agents-intro = Los agentes a los que Ask puede pasar una petición. Los permisos deciden qué pasa cuando uno pide hacer algo, y su carpeta es todo lo que puede leer.
settings-agents-default = Agente predeterminado
settings-agents-default-detail = A quién va una petición si no eliges ninguno
settings-agents-backend = Las sesiones se ejecutan en
settings-agents-backend-auto-herdr = En herdr, porque está instalado
settings-agents-backend-auto-acp = En Otto, porque herdr no está instalado
settings-agents-backend-herdr-detail = Cada agente en su propio terminal. Solo Claude Code, pi y opencode
settings-agents-backend-acp-detail = Otto ejecuta cada agente por sí mismo
settings-agents-backend-auto = Automático
settings-agents-backend-herdr = herdr
settings-agents-backend-acp = Otto
# The row holding the Revert and Apply buttons.
settings-agents-changes = Cambios
settings-agents-revert = Revertir
settings-agents-apply = Aplicar
settings-agents-saved = Todo está guardado
settings-agents-unsaved = Sin guardar todavía. Aplicar escribe agents.toml y reinicia el servicio de agentes.
# $error is the reason, as the system gives it.
settings-agents-failed = No se pudo guardar: { $error }
# The otto-agents service, which runs the agents; the row shows whether it is
# up, with Start or Restart.
settings-agents-service = Servicio de agentes
settings-agents-service-checking = Comprobando…
settings-agents-service-running = En ejecución
settings-agents-service-stopped = Detenido. Ask no llega a ningún agente hasta que se inicie.
settings-agents-service-failed = Detenido tras un error. journalctl --user -u otto-agents indica el motivo.
settings-agents-service-missing = No instalado
# The system has no systemctl, so the app can't tell whether the service runs.
settings-agents-service-unmanaged = No se sabe: este sistema no tiene systemctl
settings-agents-start = Iniciar
settings-agents-restart = Reiniciar
# The row that opens agents.toml. Its path is shown under it.
settings-agents-file = Archivo de configuración
settings-agents-none = No hay agentes configurados
settings-agents-none-detail = Añádelos en { $path }. La guía de Ask y agentes explica cómo.
# Titles an agent's section. $id is how agents.toml and the agent's sessions
# know it, such as claude.
settings-agent-id = id: { $id }
# The field that replaces that row while the agent is being renamed.
settings-agent-name = Nombre
settings-agents-rename = Renombrar
# The row under the list of agents, holding its Add button.
settings-agents-add = Nuevo agente
# What an agent is called until it is renamed.
settings-agents-new-name = Nuevo agente
# The program an agent runs on: Claude Code, Codex, OpenCode and so on.
settings-agent-harness = Programa
# A harness Settings doesn't recognise, set up by its command alone.
settings-agent-harness-custom = Personalizado
settings-agent-command = Comando
# Which agent file the agent runs as: who it is and how it answers.
settings-agent-instructions = Instrucciones
# No instructions from Otto: the harness runs as itself, Claude Code as
# Claude Code and so on.
settings-agent-instructions-default = Predeterminadas
settings-agent-instructions-detail = Los archivos de agente están en ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file the agent names, which wasn't found.
settings-agent-instructions-missing = No hay ningún archivo de agente llamado { $name }. Ponlo en ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file; Hermes runs it in a profile of that name, which
# Hermes has to make.
settings-agent-instructions-hermes = Hermes necesita un perfil para esto: ejecuta hermes profile create { $name }
# The row that opens the agent file. Its path is shown under it.
settings-agent-instructions-file = Archivo de instrucciones
settings-agent-permissions = Permisos
settings-agent-permissions-deny = Rechazar siempre
settings-agent-permissions-ask = Preguntarme
settings-agent-permissions-allow = Permitir siempre
settings-agent-model = Modelo
settings-agent-folder = Carpeta
# Under an agent's Folder when none is set. $path is Ask's scratch folder,
# such as ~/.local/state/otto/ask.
settings-agent-folder-unset = Sin definir: las sesiones empiezan en { $path }, una carpeta temporal
settings-agent-folder-detail = El agente puede leer todo lo que contiene
# The tint of an agent's cards in Ask. None keeps the plain material.
settings-agent-colour = Color
settings-agent-colour-none = Ninguno
settings-agent-colour-red = Rojo
settings-agent-colour-orange = Naranja
settings-agent-colour-amber = Ámbar
settings-agent-colour-yellow = Amarillo
settings-agent-colour-lime = Lima
settings-agent-colour-green = Verde
settings-agent-colour-teal = Verde azulado
settings-agent-colour-cyan = Cian
settings-agent-colour-blue = Azul
settings-agent-colour-indigo = Índigo
settings-agent-colour-violet = Violeta
settings-agent-colour-magenta = Magenta


## Settings — choices
##
## The options inside pop-up menus. Each belongs to the setting named in its
## key, so the same English word may need different translations in different
## languages depending on what it modifies.

settings-choice-light = Claro
settings-choice-dark = Oscuro
settings-choice-controls-left = Izquierda
settings-choice-controls-right = Derecha
settings-choice-position-bottom = Abajo
settings-choice-position-left = Izquierda
settings-choice-position-right = Derecha
settings-choice-clickfinger = Pulsar con los dedos
settings-choice-buttonareas = Pulsar en las esquinas
settings-choice-accel-flat = Velocidad constante
settings-choice-accel-adaptive = Velocidad según el movimiento
settings-choice-lid-auto = Reposo
settings-choice-lid-disable-internal = Seguir activo
settings-choice-power-ignore = No hacer nada
settings-choice-power-lock = Bloquear la pantalla
settings-choice-power-suspend = Reposo
settings-choice-power-shutdown = Apagar
settings-choice-widget-none = Ninguno
settings-choice-widget-calendar = Calendario
# The next two name pages whose text is in English, so they stay as written.
settings-choice-widget-cross-pad = Cross pad
settings-choice-widget-grid-pad = Grid pad
# How a background image fills the screen.
settings-choice-background-fill = Llenar la pantalla
settings-choice-background-fit = Ajustar a la pantalla
settings-choice-background-stretch = Estirar para llenar
settings-choice-background-center = Centrar
settings-choice-background-tile = Mosaico
settings-choice-background-span = Extender por las pantallas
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

files-window-title = Archivos
# The Get Info panel's own window.
files-info-window-title = Información


## Files — commands

files-get-info = Obtener información
files-open-with = Abrir con…
files-open-with-window-title = Abrir con
files-open-with-count =
    { $count ->
        [one] { $count } archivo
        [many] { $count } archivos
       *[other] { $count } archivos
    }
files-open-with-mixed = Distintos tipos de archivo
files-open-with-search = Buscar aplicaciones
files-open-with-default = Predeterminada
files-open-with-other-apps = Otras aplicaciones
files-open-with-no-match = Ninguna aplicación coincide
files-open-with-always = Usar siempre esta aplicación para «{ $kind }»
files-open-with-not-remembered = Se abrió, pero no se guardó la elección: { $error }
files-new-folder = Nueva carpeta
files-desk-open-in-files = Abrir en Archivos
# The desk's background menu: how the icons are laid out. Grid keeps them
# sorted; Free leaves each where it was dropped.
files-desk-arrange = Disposición
files-desk-arrange-grid = Cuadrícula ordenada
files-desk-arrange-free = Libre
# Puts every icon on the desk back in sorted order.
files-desk-clean-up = Ordenar
files-desk-edit-done = Listo
# The desk's overflow tile: the caption under it, and what a screen reader
# says for it. $count is how many items it holds.
files-desk-overflow-caption = Más elementos
files-desk-overflow =
    { $count ->
        [one] 1 elemento más
       *[other] { $count } elementos más
    }
files-move-to-trash = Mover a la papelera
# $count is always two or more; the single-item case uses files-move-to-trash.
files-move-count-to-trash =
    { $count ->
        [one] Mover { $count } elemento a la papelera
        [many] Mover { $count } elementos a la papelera
       *[other] Mover { $count } elementos a la papelera
    }
files-put-back = Devolver
files-empty-trash = Vaciar papelera
files-delete-immediately = Eliminar de inmediato
# $count siempre es dos o más; para un solo elemento se usa files-delete-immediately.
files-delete-count-immediately =
    { $count ->
        [one] Eliminar { $count } elemento de inmediato
        [many] Eliminar { $count } elementos de inmediato
       *[other] Eliminar { $count } elementos de inmediato
    }


## Files — sidebar and columns

files-places = Lugares
files-recent = Recientes
files-home = Carpeta personal
files-desktop = Escritorio
files-documents = Documentos
files-downloads = Descargas
files-music = Música
files-pictures = Imágenes
files-videos = Vídeos
files-trash = Papelera

# Los encabezados por día de la lista «Recientes», sobre los archivos
# guardados en cada uno.
files-recent-today = Hoy
files-recent-yesterday = Ayer
files-recent-this-week = Esta semana
files-recent-this-month = Este mes
files-recent-earlier = Anteriores
# Se muestra al usar un comando que necesita una carpeta —cambiar nombre, abrir,
# mover a la papelera, previsualizar— en una lista que no tiene ninguna detrás:
# «Recientes» o los resultados de una búsqueda.
files-synthetic-no-action = Esta lista no tiene ninguna carpeta detrás.
files-recent-grid-only = «Recientes» se muestra como cuadrícula.
files-recent-not-a-folder = «Recientes» es una lista, no una carpeta.
files-recent-no-location = «Recientes» no tiene una ubicación a la que ir.

# La barra de filtro entre la cabecera y la lista, y lo que informa.
files-search-placeholder = Filtrar «{ $folder }»
files-search-scope-folder = Esta carpeta
files-search-scope-everywhere = En todas partes
files-search-found =
    { $count ->
        [one] { $count } resultado
        [many] { $count } resultados
       *[other] { $count } resultados
    }
files-search-none = No se encontró nada
files-search-no-columns = Los resultados no tienen columnas que mostrar.
# Se muestra en lugar del número de resultados cuando la indexación de archivos
# del sistema no está en marcha. La búsqueda y «Recientes» pasan por ella, así
# que ninguna de las dos puede responder sin ella —y una lista vacía se leería
# como «no existe ese archivo» en vez de como «nada pudo mirar».
files-search-unavailable = Indexación de archivos desactivada
files-search-indexing = Aún indexando ({ $percent } %), puede que falten resultados
files-search-indexing-paused = La indexación está en pausa, puede que falten resultados

files-preview-dimensions = { $width } × { $height }
files-preview-animation = { $width } × { $height } · { $duration }

files-column-name = Nombre
files-column-size = Tamaño
files-column-kind = Tipo
files-column-date-modified = Fecha de modificación
# El encabezado de la columna «Tipo» en la ventana de la papelera, donde
# importa más de dónde viene un archivo que qué tipo de archivo es.
files-column-original-location = Ubicación original


## Files — kinds
##
## The Kind column. These name what a file is, as a user would say it.

files-kind-folder = Carpeta
attachments-screen-region = Región de la pantalla
files-add-to-stash = Añadir a la recopilación
files-add-to-sidebar = Añadir a la barra lateral
files-remove-from-sidebar = Quitar de la barra lateral
files-sidebar-show = Mostrar «{ $place }»
files-sidebar-save-failed = No se pudo actualizar la barra lateral: { $error }
files-kind-image = Imagen
files-kind-movie = Película
files-kind-audio = Audio
files-kind-text = Texto
files-kind-document = Documento
files-kind-archive = Archivo comprimido
files-kind-application = Aplicación


## Files — status
##
## The line under the listing. It reports what just happened; it never
## apologises and never blames.

files-loading = Cargando…
files-empty = Vacía
# The idle line: what the folder holds.
files-status-no-items = Sin elementos
files-status-items =
    { $count ->
        [one] { $count } elemento
        [many] { $count } elementos
       *[other] { $count } elementos
    }
# $items is an already-formatted count from files-status-items.
files-status-items-hidden = { $items }, { $hidden } ocultos
files-status-selected = { $count } de { $total } seleccionados
files-status-opening-preview = Abriendo la previsualización…
files-task-copying = Copiando { $done } de { $total }
files-task-moving = Moviendo { $done } de { $total }
# The status bar's fuller line: $name is the file being handled right now.
files-task-progress = { $name } — { $done } de { $total }
files-task-already-running = Una operación cada vez — esta todavía sigue
files-nothing-to-undo = Nada que deshacer
# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undid = Se deshizo: { $label }
files-undo-move = Mover
files-undo-copy = Copiar
files-undo-link = Crear enlace
files-undo-delete = Eliminar
files-undo-rename = Cambiar nombre
files-undo-rotate = Rotación
files-undo-flip = Volteo
files-turn-failed = No se pudo girar «{ $name }»: { $error }
# $name is a file or folder name, already wrapped in quotation marks.
files-renamed-to = Nombre cambiado a «{ $name }»
files-new-folder-created = Nueva carpeta «{ $name }»
files-gone = «{ $name }» ya no está ahí
files-no-such-folder = «{ $path }» no existe
files-rename-failed = No se pudo cambiar el nombre: { $error }
files-new-folder-failed = No se pudo crear la carpeta: { $error }
files-open-failed = No se pudo abrir ese archivo: { $error }
files-open-app-broken = el comando de inicio de la app no es válido
files-open-no-app = ninguna app instalada abre este tipo de archivo
files-new-window-failed = No se pudo abrir una nueva ventana: { $error }
files-settings-open-failed = No se pudo abrir Configuración: { $error }


## Files — the listing

files-folder-empty = Esta carpeta está vacía.
files-trash-empty = La papelera está vacía.
# Abrir un archivo de la papelera lanzaría una aplicación sobre algo que se ha
# tirado; lo que se ofrece es devolverlo primero.
files-trash-cant-open = Los elementos de la papelera no se pueden abrir. Devuélvelo primero.
files-trash-cant-rename = Los elementos de la papelera no se pueden renombrar.
files-folder-denied = No hay permisos para ver el contenido de esta carpeta.
files-folder-gone = Esta carpeta ya no existe.
files-folder-open-failed = No se pudo abrir esta carpeta: { $error }


## Files — Get Info
##
## The panel behind Get Info. The left column is a set of field names; keep
## them short, they share a narrow column with the values beside them.

files-info-where = Ubicación
files-info-kind = Tipo
files-info-text = Texto
files-info-text-reading = Leyendo…
files-info-text-words =
    { $count ->
        [one] { $count } palabra
       *[other] { $count } palabras
    }
files-info-text-none = Sin texto
files-info-text-unread = Aún sin leer
files-info-modified = Modificado
files-info-created = Creado
files-info-accessed = Último acceso
files-info-owner = Propietario
files-info-links-to = Enlaza a
files-info-permissions = Permisos
# Column headers over the permission checkboxes — narrower still.
files-perm-read = Lectura
files-perm-write = Escritura
files-perm-exec = Ejecución
# Row labels: who each set of permissions applies to.
files-perm-owner = Propietario
files-perm-group = Grupo
files-perm-everyone = Todos

## Files — the file picker
##
## Shown to other applications through the desktop portal, so these are the
## first Otto strings many users see.

files-picker-open = Abrir
files-picker-save-as = Guardar como
files-picker-save-files = Guardar archivos
files-picker-all-files = Todos los archivos
# The label beside the name field, so it carries its colon.
files-picker-save-as-field = Guardar como:

# Why the Save button is refusing. Each states the situation, not the mistake.
files-save-enter-a-name = Introduzca un nombre
files-save-name-has-slash = Un nombre no puede contener «/»
files-save-name-reserved = Ese nombre está reservado
files-save-nowhere = No hay dónde guardar
files-save-permission-denied = No hay permisos para guardar aquí

# Confirming an overwrite. $name is a file name, already in quotation marks;
# $count is always two or more.
files-replace-one = «{ $name }» ya existe. ¿Reemplazar?
files-replace-one-detail = Al reemplazarlo se sobrescribe su contenido actual.
files-replace-many = { $count } de estos archivos ya existen. ¿Reemplazarlos?
files-replace-many-detail = Al reemplazarlos se sobrescribe su contenido actual.
files-delete-forever-one = ¿Eliminar «{ $name }» permanentemente?
files-delete-forever-many = ¿Eliminar { $count } elementos permanentemente?
files-delete-forever-detail = Esto no se puede deshacer.
files-empty-trash-confirm = ¿Vaciar la papelera?
files-empty-trash-detail =
    { $count ->
        [one] { $count } elemento se eliminará permanentemente. Esto no se puede deshacer.
        [many] { $count } elementos se eliminarán permanentemente. Esto no se puede deshacer.
       *[other] { $count } elementos se eliminarán permanentemente. Esto no se puede deshacer.
    }


## Files — sizes
##
## Byte units. Otto counts in powers of 1000, so these are the SI units — KB,
## not KiB. Most languages keep the symbols as they are; translate only the
## spelled-out "bytes".

size-bytes =
    { $count ->
        [one] { $count } byte
        [many] { $count } bytes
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

files-date-modified = { $day } { $month } { $year }, { $time }

files-month-jan = ene
files-month-feb = feb
files-month-mar = mar
files-month-apr = abr
files-month-may = may
files-month-jun = jun
files-month-jul = jul
files-month-aug = ago
files-month-sep = sep
files-month-oct = oct
files-month-nov = nov
files-month-dec = dic


## Files — commands

files-new-folder-with-selection = Nueva carpeta con la selección
# $count is always two or more; the single-item case uses
# files-new-folder-with-selection.
files-new-folder-with-count =
    { $count ->
        [one] Nueva carpeta con { $count } elemento
        [many] Nueva carpeta con { $count } elementos
       *[other] Nueva carpeta con { $count } elementos
    }


## Files — command palette

# The panel opened with Ctrl+P: type a few letters of a command's name to run it.
files-palette-placeholder = Ejecutar un comando
files-palette-no-matches = Ningún comando coincide
files-palette-menu-item = Paleta de comandos…
# $count is how many commands the palette is offering; announced when it opens.
files-palette-opened =
    { $count ->
        [one] Paleta de comandos, { $count } comando
        [many] Paleta de comandos, { $count } comandos
       *[other] Paleta de comandos, { $count } comandos
    }

files-command-group-go = Ir
files-command-group-file = Archivo
files-command-group-edit = Edición
files-command-group-view = Visualización

files-command-back = Atrás
files-command-forward = Adelante
files-command-up = Subir
files-command-go-to-path = Ir a la ruta
files-command-go-to-place = Ir al lugar
files-command-undo = Deshacer
files-command-select-all = Seleccionar todo
files-command-select-matching = Seleccionar coincidencias
files-command-move-to = Mover a la carpeta
files-command-change-view = Cambiar vista
files-command-sort-by = Ordenar por
files-command-show-hidden = Mostrar archivos ocultos
files-command-hide-hidden = Ocultar archivos ocultos
files-command-quick-look = Vista rápida
files-command-search = Buscar
files-command-recognise-text = Ejecutar reconocimiento de texto
files-recognise-no-pictures = Aquí no hay texto que leer

# The non-editable prefix the palette's field wears while an argument is being
# typed. A colon and a space are added after it.
files-command-go-to-path-prompt = Ir a la ruta
files-command-go-to-place-prompt = Ir al lugar
files-command-rename-prompt = Cambiar nombre a
files-command-new-folder-prompt = Nueva carpeta llamada
files-command-change-view-prompt = Vista
files-command-sort-by-prompt = Ordenar por
files-command-search-prompt = Buscar
files-command-select-matching-prompt = Seleccionar coincidencias
files-command-move-to-prompt = Mover a
files-command-rename-many-prompt = Cambiar nombre a

# The one-word name of what a command is asking for, shown dimmed after its
# title in the list.
files-command-arg-path = ruta
files-command-arg-place = lugar
files-command-arg-name = nombre
files-command-arg-view = vista
files-command-arg-sort = criterio
files-command-arg-query = texto
files-command-arg-pattern = patrón

files-view-list = Lista
files-view-grid = Cuadrícula
files-view-columns = Columnas
# Refused when a name could not belong to a file — empty, or with a slash in it.
files-name-invalid = Un archivo no puede llamarse así
files-no-pattern = Escribe un patrón, como *.png
files-nothing-matches = Nada coincide con «{ $pattern }»

# Renaming a selection from one pattern — see `rename.rs` for the pattern.
files-rename-many = Cambiar el nombre de { $count } elementos
# The dry run's summary line under the palette's rows.
files-rename-preview = Cambia { $count } de { $total }
files-rename-preview-unchanged = No cambiaría nada
files-rename-conflicts = { $count ->
    [one] Un nombre ya está en uso
    [many] { $count } nombres ya están en uso
   *[other] { $count } nombres ya están en uso
}
files-rename-invalid = { $count ->
    [one] Un nombre quedaría vacío
    [many] { $count } nombres quedarían vacíos
   *[other] { $count } nombres quedarían vacíos
}
files-renamed-count = Se cambió el nombre de { $count } elementos

# Scripts in ~/.config/otto/files-scripts/; see components/otto-files/src/scripts.rs.
files-script-running = Ejecutando { $title }…
files-script-failed-quietly = El script falló sin decir por qué
files-script-timed-out = El script tardó demasiado
files-nothing-selected = No hay nada seleccionado
files-cant-move-into-itself = Una carpeta no se puede mover dentro de sí misma
# $count is how many entries a pattern selected.
files-selected-count =
    { $count ->
        [one] { $count } elemento seleccionado
        [many] { $count } elementos seleccionados
       *[other] { $count } elementos seleccionados
    }
files-name-taken = «{ $name }» ya está ahí


## Files — status

files-undo-new-folder-with-selection = Nueva carpeta con la selección


## Bar
##
## The menu bar across the top of the screen.

# The clock's format, as chrono specifiers — NOT prose. Rewrite it to the
# locale's own convention: 24-hour here, 12-hour with %p for en-US, and the
# day before the month everywhere except en-US. Do not add or remove %S:
# whether seconds show is a user setting, and it changes how often the bar
# redraws.
bar-clock-format = %A %-d de %B  %H:%M

## Top bar — battery

bar-battery-percent = Batería { $percent } %
bar-battery-remaining = Batería { $percent } % — quedan { $time }
bar-battery-charging-time = Batería { $percent } % — { $time } para la carga completa
bar-battery-full = Batería { $percent } % — carga completa
bar-battery-charging = Batería { $percent } % — cargando
bar-battery-plugged = Batería { $percent } % — conectada, sin cargar
bar-cpu-frequency = CPU { $avg } GHz de media, { $max } GHz de pico
bar-cpu-governor = Gobernador: { $governor }
bar-power-saver = Ahorro de energía
bar-power-balanced = Equilibrado
bar-power-performance = Rendimiento
bar-power-settings = Configuración de energía…
bar-keyboard-settings = Configuración del teclado…
bar-notifications-do-not-disturb = No molestar
bar-notifications-settings = Ajustes de notificaciones…
bar-notifications-label = Notificaciones
bar-notifications-label-dnd = Notificaciones, No molestar activado
bar-keyboard-layout-label = Distribución del teclado: { $layout }
bar-otto-menu = Otto
bar-otto-update-available = Nueva versión disponible…
bar-otto-about = Acerca de Otto
bar-otto-settings = Configuración…
bar-otto-lock = Bloquear pantalla
bar-otto-lock-shortcut = Ctrl+Alt+Esc
bar-otto-log-out = Cerrar sesión
# The menu under the focused application's name in the top bar.
bar-app-minimize = Minimizar
bar-app-quit = Salir de { $app }
bar-logout-title = ¿Cerrar sesión ahora?
bar-logout-body = Primero se pedirá a tus apps que se cierren, para que puedas guardar lo que no esté guardado.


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
settings-not-set = No establecido
# The button that opens the file picker, and the field beside it before a file
# has been chosen.
settings-choose = Elegir…
settings-no-file-chosen = Ningún archivo elegido
settings-choose-background-image = Elegir una imagen de fondo

# The settings window's title bar. $pane is the selected pane's name.
settings-window-title = Configuración de Otto — { $pane }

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
schema-screen-scale-label = Escala de pantalla
schema-screen-scale-description = Factor de escala global aplicado al escritorio.
schema-theme-scheme-label = Esquema de color
schema-theme-scheme-description = Esquema de colores claro u oscuro.
schema-accent-color-label = Color de acento
schema-accent-color-description = Un nombre de la paleta, que sigue los esquemas claro y oscuro, o un color #RRGGBB.
schema-rounded-corners-label = Esquinas redondeadas
schema-rounded-corners-description = El Dock, la barra superior, las decoraciones de ventana y los paneles del escritorio.
schema-frosting-label = Efecto esmerilado
schema-frosting-description = El material translúcido y difuminado tras el dock, la barra superior, el lanzador y los paneles del escritorio.
schema-window-controls-side-label = Controles de ventana
schema-window-controls-side-description = En qué extremo de la barra de título están los controles de cerrar, minimizar y ampliar.
schema-show-maximize-button-label = Botón de maximizar
schema-show-maximize-button-description = Muestra el control de ampliar en la barra de título de una ventana. Desactivado por defecto: un doble clic en la barra de título amplía la ventana igualmente.
schema-font-family-label = Tipo de letra de la interfaz
schema-font-family-description = Familia tipográfica usada por la propia interfaz de Otto.
schema-desk-enabled-label = Mostrar archivos en el escritorio
schema-desk-enabled-description = Los archivos de la carpeta Escritorio, detrás de las ventanas.
schema-canvas-width-label = Ancho del lienzo lateral
schema-canvas-width-description = Ancho del lienzo lateral, en puntos lógicos. Todo lo que contiene se dibuja con este ancho.
schema-canvas-show-in-expose-label = Mostrar el lienzo lateral en Exposé
schema-canvas-show-in-expose-description = Muestra el lienzo lateral a la derecha de Exposé. Desactivado, se desvanece mientras Exposé está abierto.
schema-desktop-widget-label = Widget de fondo
schema-desktop-widget-description = Una página a pantalla completa sobre el fondo, detrás de las ventanas. Necesita ewwii.
schema-topbar-show-clock-label = Mostrar fecha y hora
schema-topbar-show-clock-description = El reloj en el extremo derecho de la barra superior.
schema-topbar-clock-format-label = Formato del reloj
schema-topbar-clock-format-description = Cómo escribe la barra superior la fecha y la hora, como formato strftime. Vacío sigue al idioma.
schema-topbar-show-app-menu-label = Mostrar los menús de las aplicaciones
schema-topbar-show-app-menu-description = Los menús de la aplicación activa, junto a su nombre en la barra superior.
schema-background-color-label = Color de fondo
schema-background-color-description = Color de fondo del escritorio, en formato hexadecimal: el degradado que se muestra sin imagen y lo que se ve alrededor de una imagen ajustada o centrada.
schema-background-image-label = Imagen de fondo
schema-background-image-description = Ruta de la imagen de fondo del escritorio. Vacío para ninguna.
schema-background-mode-label = Ajuste del fondo
schema-background-mode-description = Cómo llena la pantalla la imagen de fondo.
schema-background-position-x-label = Posición horizontal del fondo
schema-background-position-x-description = Qué parte de una imagen de fondo recortada se ve y dónde se sitúa una más pequeña, de 0 (izquierda) a 1 (derecha).
schema-background-position-y-label = Posición vertical del fondo
schema-background-position-y-description = Qué parte de una imagen de fondo recortada se ve y dónde se sitúa una más pequeña, de 0 (arriba) a 1 (abajo).
schema-background-zoom-label = Zoom del fondo
schema-background-zoom-description = Ampliación de una imagen de fondo que llena la pantalla o se extiende por varias, desde 1 (cubre justo la pantalla).
schema-cursor-theme-label = Tema del cursor
schema-cursor-theme-description = Nombre del tema XCursor.
schema-cursor-size-label = Tamaño del cursor
schema-cursor-size-description = Tamaño del cursor en píxeles lógicos.
schema-icon-theme-label = Tema de iconos
schema-icon-theme-description = Nombre del tema de iconos. Vacío para detección automática.
schema-gtk-theme-label = Tema GTK
schema-gtk-theme-description = Nombre del tema GTK proporcionado a los clientes. Vacío para detección automática.
schema-locales-label = Idiomas
schema-locales-description = Idiomas preferidos, en orden de preferencia.

# --- tiling ---
schema-tiling-decoration-label = Decoración en mosaico
schema-tiling-decoration-description = Cuánta decoración conserva una ventana mientras está en mosaico: una barra de la altura de una línea de texto, con su título y un botón de cerrar, o ninguna barra, con la ventana activa marcada por un borde muy fino.
schema-tiling-inner-gap-label = Espacio entre ventanas
schema-tiling-inner-gap-description = Píxeles lógicos que quedan entre dos ventanas contiguas.
schema-tiling-outer-gap-label = Espacio alrededor de las ventanas
schema-tiling-outer-gap-description = Píxeles lógicos que quedan entre las ventanas y el borde de la pantalla.
schema-tiling-smart-gaps-label = Sin espaciado con una sola ventana
schema-tiling-smart-gaps-description = Un escritorio con una sola ventana no deja ningún espacio, para que una ventana sola no aparezca recuadrada sin motivo.
schema-tiling-resize-step-label = Paso de redimensionado
schema-tiling-resize-step-description = Cuánto cambia un contenedor en cada paso de redimensionado con el teclado, como fracción de su anchura o de su altura.
schema-tiling-layout-duration-label = Animación de la disposición
schema-tiling-layout-duration-description = Segundos que tarda un cambio de disposición: una ventana que entra en el árbol o sale de él, un movimiento, un intercambio, un reparto por igual. Cero lo hace al instante.
schema-tiling-layout-bounce-label = Rebote de la disposición
schema-tiling-layout-bounce-description = Cuánto se pasa un cambio de disposición antes de asentarse. Cero se asienta sin rebasar.
schema-tiling-mode-duration-label = Animación del modo mosaico
schema-tiling-mode-duration-description = Segundos que tarda el escritorio en reorganizarse al activar o desactivar el mosaico, cuando cada ventana vuela a su celda. Cero lo hace al instante.
schema-tiling-mode-bounce-label = Rebote del modo mosaico
schema-tiling-mode-bounce-description = Cuánto se pasa esa reorganización antes de asentarse.

# --- dock ---
schema-dock-size-label = Tamaño
schema-dock-size-description = Multiplicador del tamaño del Dock.
schema-dock-position-label = Posición en la pantalla
schema-dock-position-description = Borde de la pantalla en el que se encuentra el Dock.
schema-dock-autohide-label = Ocultar automáticamente
schema-dock-autohide-description = Oculta el Dock hasta que el puntero alcanza su borde de la pantalla.
schema-dock-magnification-label = Aumento
schema-dock-magnification-description = Aumenta el tamaño de los iconos bajo el puntero.
schema-dock-genie-scale-label = Nivel de aumento
schema-dock-genie-scale-description = Cuánto crecen los iconos bajo el puntero.
schema-dock-genie-span-label = Alcance del aumento
schema-dock-genie-span-description = A cuántos iconos vecinos llega el aumento.
schema-dock-colorize-icons-label = Teñir iconos
schema-dock-colorize-icons-description = Tiñe los iconos del Dock con un único color.
schema-dock-colorize-color-label = Tinte de los iconos
schema-dock-colorize-color-description = Color usado para teñir los iconos del Dock, en formato hexadecimal.
schema-dock-colorize-intensity-label = Intensidad del tinte
schema-dock-colorize-intensity-description = Con qué intensidad se aplica el tinte.

# --- general ---
schema-keyboard-repeat-delay-label = Retardo de repetición de tecla
schema-keyboard-repeat-delay-description = Milisegundos que se mantiene pulsada una tecla antes de empezar a repetirse.
schema-keyboard-repeat-rate-label = Velocidad de repetición de tecla
schema-keyboard-repeat-rate-description = Repeticiones por segundo mientras se mantiene pulsada una tecla.

# --- input ---
schema-input-xkb-layout-label = Distribución del teclado
schema-input-xkb-layout-description = Nombres de distribución XKB, separados por comas; la primera está activa al iniciar. Vacío usa la predeterminada del sistema.
schema-input-xkb-variant-label = Variante del teclado
schema-input-xkb-variant-description = Nombres de variante XKB, separados por comas, una por distribución. Vacío usa la variante estándar de cada distribución.
schema-input-xkb-options-label = Opciones del teclado
schema-input-xkb-options-description = Cadenas de opciones XKB.
schema-input-show-layout-in-bar-label = Mostrar la distribución en la barra
schema-input-show-layout-in-bar-description = Muestra la distribución de teclado activa en otto-bar cuando hay más de una.
schema-input-press-and-hold-accents-label = Acentos al mantener
schema-input-press-and-hold-accents-description = Mantener pulsada una letra como e o n muestra sus formas acentuadas junto al cursor de texto en lugar de repetirla.
schema-input-caps-lock-dictation-label = Dictar con Bloq Mayús
schema-input-caps-lock-dictation-description = Bloq Mayús inicia y detiene el dictado en lugar de fijar las mayúsculas, y su luz se enciende mientras el dictado escucha.
schema-input-tap-enabled-label = Tocar para pulsar
schema-input-tap-enabled-description = Trata un toque en el trackpad como una pulsación.
schema-input-tap-drag-enabled-label = Tocar y arrastrar
schema-input-tap-drag-enabled-description = Inicia un arrastre a partir de un toque seguido de un contacto mantenido.
schema-input-tap-drag-lock-enabled-label = Bloqueo de arrastre
schema-input-tap-drag-lock-enabled-description = Mantiene el toque-y-arrastre activo durante un breve levantamiento del dedo.
schema-input-touchpad-click-method-label = Método de clic
schema-input-touchpad-click-method-description = Si una pulsación se determina por el número de dedos o por zonas de botón.
schema-input-touchpad-dwt-enabled-label = Ignorar mientras se escribe
schema-input-touchpad-dwt-enabled-description = Ignora el trackpad mientras se usa el teclado.
schema-input-touchpad-natural-scroll-enabled-label = Desplazamiento natural
schema-input-touchpad-natural-scroll-enabled-description = El contenido sigue a los dedos.
schema-input-touchpad-left-handed-label = Zurdo
schema-input-touchpad-left-handed-description = Intercambia el botón principal con el secundario.
schema-input-touchpad-middle-emulation-enabled-label = Emulación de clic central
schema-input-touchpad-middle-emulation-enabled-description = Pulsar ambos botones a la vez equivale a una pulsación central.
schema-input-scroll-speed-label = Velocidad de desplazamiento
schema-input-scroll-speed-description = Multiplicador por software aplicado a los eventos de desplazamiento.
schema-input-pointer-accel-speed-label = Velocidad del puntero
schema-input-pointer-accel-speed-description = Aceleración del puntero, de -1 (más lenta) a 1 (más rápida).
schema-input-pointer-accel-profile-label = Aceleración del puntero
schema-input-pointer-accel-profile-description = Constante es la velocidad sin ajustes; adaptativa sigue la curva de libinput.

# --- audio ---
schema-audio-sound-enabled-label = Sonidos de la interfaz
schema-audio-sound-enabled-description = Reproduce un sonido de confirmación para los eventos de la interfaz.
schema-audio-sound-theme-label = Tema de sonido
schema-audio-sound-theme-description = Nombre del tema de sonido XDG. Vacío para detección automática.

# --- power_management ---
schema-power-management-manage-lid-switch-label = Gestionar el interruptor de la tapa
schema-power-management-manage-lid-switch-description = Permite que sea Otto quien gestione la tapa en lugar de logind.
schema-power-management-on-lid-close-label = Al cerrar la tapa
schema-power-management-on-lid-close-description = Qué ocurre cuando se cierra la tapa del portátil. Entra en reposo según el Modo de reposo.
schema-power-management-on-power-button-label = Al pulsar el botón de encendido
schema-power-management-on-power-button-description = Qué ocurre cuando se pulsa el botón físico de encendido. La opción Reposo sigue el Modo de reposo.

# --- lock ---
schema-lock-locker-command-label = Comando de bloqueo de pantalla
schema-lock-locker-command-description = El programa de bloqueo que se lanza para bloquear la sesión.
schema-lock-locker-args-label = Argumentos de la pantalla de bloqueo
schema-lock-locker-args-description = Argumentos que se pasan al programa de bloqueo.
schema-lock-on-suspend-label = Bloquear cuando el equipo entra en reposo
schema-lock-on-suspend-description = Bloquear la pantalla antes de que el equipo entre en reposo, para que se despierte en la pantalla de bloqueo.

# --- login ---
schema-login-greeter-command-label = Comando de la pantalla de bienvenida
schema-login-greeter-command-description = El programa de bienvenida que se lanza en modo de inicio de sesión.
schema-login-greeter-args-label = Argumentos de la pantalla de bienvenida
schema-login-greeter-args-description = Argumentos que se pasan a la pantalla de bienvenida.

# --- search ---
schema-search-folders-label = Carpetas indexadas
schema-search-folders-description = Carpetas en las que mira el índice de archivos, con todo lo que contienen. ~ es tu carpeta personal.
schema-search-skip-code-repositories-label = Omitir repositorios de código
schema-search-skip-code-repositories-description = Dejar fuera cualquier carpeta que tenga dentro una carpeta .git.
schema-search-index-removable-drives-label = Buscar en unidades extraíbles
schema-search-index-removable-drives-description = Indexar memorias USB y otras unidades mientras están conectadas.

# --- rendering ---
schema-rendering-renderer-label = Renderizador
schema-rendering-renderer-description = La API de GPU con la que Otto dibuja en una sesión iniciada desde la pantalla de bienvenida. Las sesiones en ventana siempre usan OpenGL.

# --- appswitcher ---
schema-appswitcher-follow-cursor-label = El selector sigue al puntero
schema-appswitcher-follow-cursor-description = Muestra el selector de aplicaciones en la pantalla donde está el puntero.
schema-appswitcher-colorize-icons-label = Teñir los iconos del selector
schema-appswitcher-colorize-icons-description = Aplica también al selector de aplicaciones el tinte de iconos del Dock. No hace nada mientras el tinte del Dock está desactivado.

## Late additions

# The auto-detect entry in a theme pop-up, offered when no theme is set.
settings-choice-automatic = Automático
settings-choice-system-language = Idioma del sistema


## Accent colour names
##
## The named accents Otto offers. Colour names, translated the way the
## platform names colours — not invented.

settings-choice-accent-blue = Azul
settings-choice-accent-purple = Morado
settings-choice-accent-pink = Rosa
settings-choice-accent-red = Rojo
settings-choice-accent-orange = Naranja
settings-choice-accent-yellow = Amarillo
settings-choice-accent-green = Verde
settings-choice-accent-mint = Menta
settings-choice-accent-teal = Verde azulado
settings-choice-accent-cyan = Cian
settings-choice-accent-indigo = Índigo
settings-choice-accent-brown = Marrón
settings-choice-accent-graphite = Grafito
# A workspace nobody has named, in the switcher and expose. `number` counts
# from 1. Follow the platform's own word for a virtual desktop.
workspace-numbered = Escritorio { $number }


## Launcher

# What the search field says when empty. It names the mode, because the
# launcher has three and the field is the only thing that says which is up.
launcher-search-everything = Buscar aplicaciones y ventanas…
launcher-search-apps = Buscar aplicaciones…
launcher-search-windows = Buscar ventanas…
# What is typed matched nothing.
launcher-no-results = Sin resultados
# Ask mode: what is typed is a request for an AI agent, not a search.
launcher-search-ask = Preguntar a un agente…
# Ask mode, with an agent picked from the list: the empty field says whose
# request it is. { $agent } is the agent's name.
launcher-search-ask-agent = Preguntar a @{ $agent }…
# Ask mode, once a request has been sent: the empty field takes the next one.
launcher-search-ask-more = Hacer otra pregunta…
# Agents mode: what is typed narrows the list of agent sessions to pick one
# to open.
launcher-search-agents = Buscar sesiones de agente…
# Agents mode: a session in the list. Its title, when it has none yet.
launcher-agents-untitled = Sesión sin título
# Agents mode: what a session in the list is doing, before its folder.
launcher-agents-idle = Inactiva
launcher-agents-done = Terminada
launcher-agents-working = Trabajando
launcher-agents-needs-input = Esperando una respuesta
launcher-agents-error = Error
launcher-agents-none = Aún no hay sesiones de agente
canvas-sessions-heading = Agentes
stash-drop-invite = Suelta aquí archivos para la recopilación
# Ask mode: the files that go with a request, under it in the log, or above
# the field before it is sent. { $files } is their names, comma-separated.
# Ask mode, while an existing session is being opened to continue it.
launcher-ask-opening = Abriendo la sesión…
launcher-ask-loading = Cargando la conversación…
# The session is going to its terminal window.
launcher-ask-handing-over = Continuando en el terminal…
launcher-ask-handing-over-busy = Terminando lo que está en curso y continuando en el terminal…
# The terminal window's title, as the dock shows it.
launcher-ask-window-title = Ask: @{ $agent }: { $title }
launcher-ask-window-title-agent = Ask: @{ $agent }
launcher-ask-window-title-plain = Ask: { $title }
launcher-ask-window-title-bare = Ask
# Ask mode: the last line of the log above the field, saying what the agent is
# doing now.
launcher-ask-starting = Iniciando { $agent }…
launcher-ask-starting-agent = Iniciando el agente…
launcher-ask-thinking = Pensando…
launcher-ask-writing = Escribiendo…
launcher-ask-running = Ejecutando { $tool }…
launcher-ask-working = Trabajando…
launcher-ask-sending = Enviando el siguiente mensaje…
# The agent asked for permission; its answers are the rows under the field.
launcher-ask-waiting = Esperando una respuesta abajo
# Ask mode: the line under the status naming the agent and the mode it is in.
# The agent is shown as a handle, like "@Claude"; the mode's name follows in a
# pill of its own, and the hint after it, only when the agent has more than one
# mode. Keep the hint's brackets: they hold it apart from the mode.
launcher-ask-agent = @{ $agent }
launcher-ask-mode-hint = (Shift+Tab para cambiar)
# Ask mode: a tool call the agent made, in the log. { $tool } is the command or
# file, as the agent names it.
launcher-ask-step-running = ▸ { $tool }
launcher-ask-step-done = ✓ { $tool }
launcher-ask-step-failed = ✗ { $tool }
launcher-ask-step-denied = Denegado: { $tool }
# Ask mode: under a request in the log, what became of it.
launcher-ask-queued = En cola
launcher-ask-cancelled = Cancelada
launcher-ask-failed = Error: { $error }
# Ask mode, when the agent service is not running to take a request.
launcher-ask-unreachable = El servicio de agentes no está en ejecución
# Ask mode: the agent asked the person something (a choice, a value, a link to
# open). The rows under the field are the answers; these are their labels.
launcher-input-yes = Sí
launcher-input-no = No
launcher-input-continue = Continuar
launcher-input-skip = Omitir esta
launcher-input-decline = No responder
launcher-input-open-link = Abrir el enlace
# Sends a request that only asked to open a link.
launcher-input-done = Listo
launcher-input-send = Enviar respuestas
# Beside an option the agent suggests.
launcher-input-suggested = Sugerida
# What the empty field says while it takes the answer.
launcher-input-type-answer = Tu respuesta…
launcher-input-type-number = Un número…
launcher-input-type-other = O una respuesta propia…
# In the log, above a question when the agent asked several.
launcher-input-progress = Pregunta { $current } de { $total }
# In the log, a question already answered, and its answer.
launcher-input-answer = { $question }: { $answer }
launcher-input-skipped = Omitida
# In the log, under a request nobody answered the usual way.
launcher-input-declined = Rechazada
launcher-input-dismissed = Descartada
launcher-input-unanswered = Sin responder
# In the log, under a question, when the answer typed can’t be taken.
launcher-input-error-empty = Esta necesita una respuesta
launcher-input-error-number = Tiene que ser un número
launcher-input-error-integer = Tiene que ser un número entero
launcher-input-error-min = Como mínimo { $min }
launcher-input-error-max = Como máximo { $max }
launcher-input-error-short = Caracteres: como mínimo { $min }
launcher-input-error-long = Caracteres: como máximo { $max }
launcher-input-error-pick-min = Opciones: como mínimo { $min }
launcher-input-error-pick-max = Opciones: como máximo { $max }

# The badge on a result row, saying what kind of thing it is. Very short —
# it sits in a small pill beside the result.
launcher-badge-app = App
launcher-badge-window = Ventana
launcher-badge-calc = Calc


## Agent service

## The dialog otto-agents puts up when an agent asks to use a tool. The
## sentence is composed by the service and drawn by the islands.

# { $agent } is the agent's name; { $action } one of the phrases below.
agents-permission-title = { $agent } quiere { $action }
# What the tool does, by kind. Each completes "{ $agent } wants to …".
agents-permission-read = leer un archivo
agents-permission-edit = editar un archivo
agents-permission-delete = eliminar un archivo
agents-permission-move = mover un archivo
agents-permission-search = buscar
agents-permission-execute = ejecutar un comando
agents-permission-fetch = obtener contenido de la web
agents-permission-switch-mode = cambiar su funcionamiento
agents-permission-tool = usar una herramienta
# The dialog's body: the session's folder, as ~/… when it is under home.
agents-permission-in-folder = en { $folder }
# The dialog's own words for the answer buttons, chosen by the option's kind
# rather than the agent's label, which the agent could word misleadingly.
agents-permission-allow = Permitir
agents-permission-allow-always = Permitir siempre
agents-permission-reject = Rechazar
agents-permission-reject-always = No permitir nunca
# The button that hands the question to the Ask window instead.
agents-permission-open-in-ask = Abrir en Ask
# The same button for a session started in Preview about a file: the
# question opens there, beside the file. Use the app's name as in its menu entry.
agents-permission-open-in-preview = Abrir en Studio


## Emoji picker

# What the search field says when empty.
emoji-search = Buscar emojis…
# Shown in the grid when nothing matches what was typed.
emoji-no-results = No se han encontrado emojis
# The section and tab titles. These are Unicode's own category names, and
# the CLDR translations of them are the reference where one exists.
emoji-group-recent = Recientes
emoji-group-smileys = Emoticonos y emociones
emoji-group-people = Personas y cuerpo
emoji-group-nature = Animales y naturaleza
emoji-group-food = Comida y bebida
emoji-group-travel = Viajes y lugares
emoji-group-activities = Actividades
emoji-group-objects = Objetos
emoji-group-symbols = Símbolos
emoji-group-flags = Banderas


## Login, lock and authentication
##
## The greeter, the lock screen, and the panel both of them draw. Text that
## arrives from PAM or greetd at runtime is not here: those localise
## themselves, and restating them would be guessing at another program's words.
# Button under the login/lock card, offered only while the fingerprint reader
# is being waited on: it abandons the finger and asks for a password instead.
# The button sizes itself to the text, but it sits on a card 380pt wide — keep
# it to roughly 20 characters so it does not overhang.
auth-enter-password = Introducir contraseña

# Stands in for the person's name above the field when nobody has been
# identified yet — the greeter before a username is typed. Drawn 22pt bold and
# centred on a 380pt card; two or three words at most.
auth-sign-in = Iniciar sesión

# strftime pattern for the time in the large clock above the login/lock card,
# not prose: only the %-codes and the separators between them are yours.
# Change it where the local convention differs — %-I:%M %p for a 12-hour
# locale. The digits render at 46pt, so keep the result short.
auth-clock-time-format = %H:%M

# strftime pattern for the date under that clock, again not prose. Reorder the
# parts and change the punctuation to suit the locale (German would be
# "%A, %-d. %B"); the weekday and month names are translated by the system, so
# do not spell them out here. Renders at 15pt in a 360pt box.
auth-clock-date-format = %A %-d de %B

### otto-greeter — the login screen shown before any session exists.
### Everything here is drawn on the login card, centred on the wallpaper.
### The card is narrow: prompts sit above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field while the login screen is asking who is logging
# in. One line, above a text field roughly 20 characters wide — keep it to one
# or two words.
greeter-prompt-username = Nombre de usuario

# Label above the input field once a password is what is being asked for.
# Replaces the username label in the same place, same width.
greeter-prompt-password = Contraseña

# Label above the field during the pause between the username being submitted
# and the login service asking its first question. It replaces the prompt, so
# it must fit the same one-line slot. Ends in an ellipsis: work is in progress.
greeter-prompt-authenticating = Autenticando…

# Status line under the field: the login service (greetd) could not be reached
# or stopped responding mid-login. { $error } is the operating system's own
# error text and arrives in English. The line is clipped, not wrapped, so keep
# the part before the error short.
greeter-error-service-unavailable = Servicio de inicio de sesión no disponible: { $error }

# Status line under the field: the login service closed the connection while a
# login was in progress. The screen has returned to the username field.
greeter-error-service-gone = Servicio de inicio de sesión interrumpido

# Status line under the field: the session was asked to start and the login
# screen is still here several seconds later, so the session did not launch.
# { $session } is the session's own name from its .desktop file ("Otto",
# "GNOME") and is never translated.
greeter-error-session-did-not-start = { $session } no se ha iniciado

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the session starts. One short line.
greeter-status-authenticated = Autenticado

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
greeter-status-place-finger = Coloque el dedo en el lector

# As above, for a swipe reader rather than one you rest a finger on.
greeter-status-swipe-finger = Deslice el dedo por el lector

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names, in the middle of the sentence
# — reorder the line freely, but keep it to the same one clipped line. The
# lock screen says the same thing in lock-status-*-named-finger; the two are
# separate keys because the two screens are separate places.
greeter-status-place-named-finger = Coloque { $finger } en el lector
greeter-status-swipe-named-finger = Deslice { $finger } por el lector

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
greeter-status-no-match = Huella no reconocida

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
greeter-status-waiting-for-reader = Esperando al lector de huellas…

# Replaces the input field entirely once the login has succeeded and the
# session is being launched. Centred on the card, one short line.
greeter-status-starting-session = Iniciando la sesión…

# Status line under the field: the system refused the suspend request from the
# login screen (a policy decision, not a failure). One short line.
greeter-power-suspend-denied = Suspensión no permitida

# As above, for the restart request.
greeter-power-restart-denied = Reinicio no permitido

# As above, for the shut down request.
greeter-power-shutdown-denied = Apagado no permitido

# Status line under the field: the suspend request could not be run at all —
# the system tool behind it is missing or failed to launch. One short line.
greeter-power-suspend-failed = No se ha podido suspender

# As above, for the restart request.
greeter-power-restart-failed = No se ha podido reiniciar

# As above, for the shut down request.
greeter-power-shutdown-failed = No se ha podido apagar

### otto-lock — the lock screen shown over a running session.
### Everything here is drawn on the unlock card, centred on each screen.
### The card is narrow: the prompt sits above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field on the lock screen. Also the fallback when the
# authentication stack asks a question with no readable text of its own.
# One line, above a field roughly 20 characters wide — one or two words.
lock-prompt-password = Contraseña

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the screen unlocks. One short line.
lock-status-authenticated = Autenticado

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
lock-status-place-finger = Coloque el dedo en el lector

# As above, for a swipe reader rather than one you rest a finger on.
lock-status-swipe-finger = Deslice el dedo por el lector

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names below, in the middle of the
# sentence — reorder the line freely, but keep it to the same one clipped line.
lock-status-place-named-finger = Coloque { $finger } en el lector
lock-status-swipe-named-finger = Deslice { $finger } por el lector

# The ten fingers a fingerprint reader can ask for by name, as they appear
# inside the two lines above and nowhere else. Lower case, no article: the
# sentence supplies it. If the local grammar needs an article or a possessive
# glued to the name, move it out of the sentence and into these instead.
auth-finger-left-thumb = el pulgar izquierdo
auth-finger-left-index = el índice izquierdo
auth-finger-left-middle = el dedo medio izquierdo
auth-finger-left-ring = el anular izquierdo
auth-finger-left-little = el meñique izquierdo
auth-finger-right-thumb = el pulgar derecho
auth-finger-right-index = el índice derecho
auth-finger-right-middle = el dedo medio derecho
auth-finger-right-ring = el anular derecho
auth-finger-right-little = el meñique derecho

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
lock-status-no-match = Huella no reconocida

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
lock-status-waiting-for-reader = Esperando al lector de huellas…

# Status line under the field: the lock screen could not work out whose
# session it is locking, so there is no account to authenticate against.
# Rare, and not recoverable from the lock screen. One line.
lock-error-no-user = No hay ningún usuario que autenticar

# Status line under the field: the authentication stack stopped answering
# part-way through an attempt. The card offers another try afterwards.
lock-error-service-failed = Servicio de autenticación interrumpido

# Status line under the field: the account name of the locked session cannot
# be used for authentication (it contains something the stack rejects).
lock-error-invalid-user = Nombre de usuario no válido

# Status line under the field: the authentication stack could not be started
# at all, so no password can be checked.
lock-error-unavailable = Autenticación no disponible

# Status line under the field: an attempt failed and the authentication stack
# gave no reason. { $status } is its numeric result code, shown so a support
# request has something to quote; do not translate it.
lock-error-auth-failed = Error de autenticación ({ $status })

# Status line under the field: the system refused the suspend request from the
# lock screen (a policy decision, not a failure). One short line.
lock-power-suspend-denied = Suspensión no permitida

# As above, for the restart request.
lock-power-restart-denied = Reinicio no permitido

# As above, for the shut down request.
lock-power-shutdown-denied = Apagado no permitido

# Status line under the field: the suspend request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
# The line is clipped, not wrapped, so keep the part before the error short.
lock-power-suspend-failed = No se ha podido suspender: { $error }

# As above, for the restart request.
lock-power-restart-failed = No se ha podido reiniciar: { $error }

# As above, for the shut down request.
lock-power-shutdown-failed = No se ha podido apagar: { $error }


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
peek-fact-size = Tamaño
# Column heading for an image's or a video's pixel dimensions. Max ~12 characters.
peek-fact-dimensions = Dimensiones
# Column heading for a video's or an audio track's running time. Max ~12 characters.
peek-fact-duration = Duración
# Column heading for an image's total pixel count, in megapixels. Max ~12 characters.
peek-fact-pixels = Píxeles
# Column heading for a PDF's page count. Max ~12 characters.
peek-fact-pages = Páginas
# Column heading for a PDF's document title, taken from the document itself.
# Max ~12 characters.
peek-fact-title = Título
# Column heading for a song's performer, from its ID3 tags. Max ~12 characters.
peek-fact-artist = Artista
# Column heading for a song's album, from its ID3 tags. Max ~12 characters.
peek-fact-album = Álbum
# Column heading for a song's year of release, from its ID3 tags. Max ~12 characters.
peek-fact-year = Año

# Subtitle of the card for a file that is zero bytes long. Shown under the
# file's name in place of its type.
peek-empty-file = Archivo vacío
# Subtitle for an image with too many pixels to decode safely. Its real
# dimensions are still listed below it.
peek-image-too-large = Demasiado grande para previsualizar
# The value beside "Pixels" on that card. $count is a whole number of
# megapixels.
peek-megapixels = { $count } megapíxeles
# Subtitle for a PDF when no page rasteriser is installed. $packages is a
# comma-separated list of package names — pdftoppm's package and so on — and
# is not translated. Wraps to two lines if it has to.
peek-pdf-install-rasteriser = Instalar uno de estos: { $packages } — para ver las páginas
# Which page of a PDF the panel is showing, in the corner of its title strip.
# $page and $pages are whole numbers. Very little room — keep it to a few
# characters, and drop the word for "page" if the language can.
peek-page-of = { $page } / { $pages }


## Preview — chat

# The chat field beside a file in Preview, before anything is typed.
# $name is the file's name.
preview-chat-placeholder = Pregunta sobre { $name }
# Shown in the empty chat beside a file, until something is asked.
preview-chat-empty = Pregunta a un agente sobre este archivo o pídele que lo cambie.
# Over the chat field in Preview, when marks drawn on the file will go with
# the next message. $marks lists their numbers ("1, 2"); $count is how many.
preview-chat-marks = { $count ->
    [one] La marca { $marks } va con tu mensaje
   *[other] Las marcas { $marks } van con tu mensaje
}


## Peek — listings
##
## A folder or an archive is previewed as a list of what is inside, with one
## summary line under it.

# Summary line for a folder with nothing in it.
peek-empty-folder = Carpeta vacía
# Summary line for a folder or archive: how many entries it holds. Hidden
# entries are counted.
peek-item-count =
    { $count ->
        [one] { $count } elemento
        [many] { $count } elementos
       *[other] { $count } elementos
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
peek-error-not-previewable = no es un archivo del que se pueda ver una previsualización
# The file's metadata could not be read.
peek-error-stat-file = no se puede leer la información del archivo: { $error }
# The file's bytes could not be read. Also used by the text previewer.
peek-error-read-file = no se puede leer el archivo: { $error }
# The file cannot be rewound, so it cannot be identified and then read.
peek-error-not-seekable = el archivo no permite reposicionarse
# The worker refused to parse the file because it could not confine itself
# first. Parsing an untrusted file uncontained is not something Otto does.
peek-error-sandbox = no se puede aislar el visualizador: { $error }

# Image previewer.
peek-error-read-image = no se puede leer la imagen: { $error }
# The bytes are an image format this build has no decoder for.
peek-error-image-unsupported = no es una imagen que esta versión sepa descodificar
peek-error-image-no-size = la imagen no indica ningún tamaño
peek-error-image-decode = la imagen no se ha descodificado: { $error }
peek-error-image-readback = no se puede releer la imagen descodificada

# SVG previewer. "the drawing" means the SVG, as distinct from a photograph.
peek-error-read-drawing = no se puede leer el dibujo: { $error }
peek-error-drawing-parse = no se ha podido analizar el dibujo
peek-error-drawing-surface = no hay ninguna superficie donde representarlo
peek-error-drawing-readback = no se puede releer el dibujo

# Text previewer: the bytes are not text in UTF-8 or in Latin-1.
peek-error-not-text = este archivo no es texto en ninguna codificación que se lea

# PDF previewer.
peek-error-read-document = no se puede leer el documento: { $error }
peek-error-page-readback = no se puede leer la página generada

# Folder listing.
peek-error-read-folder = no se puede leer la carpeta

## The worker process itself failed. "the previewer" is the separate program
## that parses the file; a person never sees it by name anywhere else, so
## describing it as "the previewer" rather than naming it is deliberate.

peek-error-previewer-missing = no se encuentra el visualizador: { $error }
peek-error-previewer-start = no se puede iniciar el visualizador: { $error }
peek-error-previewer-no-output = el visualizador no ha producido nada
peek-error-previewer-unreadable = el visualizador ha producido algo ilegible
peek-error-previewer-failed = el visualizador se ha interrumpido: { $error }
# The worker was still going after the deadline and was killed.
peek-error-timeout = este archivo ha tardado demasiado en previsualizarse

## Islands
##
## The dynamic island: the small dark bubble at the top of the screen that
## grows into a notification card, and the permission dialogs the portal
## raises through it. Space is very tight — a card is about 320 px wide and
## 64 px tall, drawn at 9–13 px.


## Islands — notification card

islands-music-elsewhere = Sonando en otro dispositivo
islands-dictation = Escuchando…
islands-dictation-sending = Enviando…
islands-dictation-needs-model = El dictado necesita un modelo
islands-dictation-needs-model-body = Haz clic para descargar uno en Ajustes

# The button that dismisses a notification card. Drawn inside a fixed 40 px
# column at 9 px, so it must fit in roughly 7 characters — a shorter word is
# better than a truer one here.
islands-close = Cerrar

# Age of a notification, shown at the bottom right of its card. Under a
# minute old.
islands-elapsed-just-now = ahora
# Age of a notification between one minute and an hour old. $count is whole
# minutes. English abbreviates hard ("5m ago") because there is no room for
# more; keep it to about 7 characters.
islands-elapsed-minutes = hace { $count } min
# Age of a notification an hour or more old. $count is whole hours. Same
# width constraint as above.
islands-elapsed-hours = hace { $count } h


## Islands — permission dialogs
##
## Default button labels for a dialog raised by the desktop portal — screen
## sharing, file access. An application may supply its own labels instead, in
## which case these are not used. Buttons are side by side and narrow: one
## word each.

# Grants the request outright, when the dialog asks nothing else.
islands-dialog-allow = Permitir
# Grants the request when the dialog also asks the person to choose something
# — which screen to share, for instance — so it carries them onward rather
# than simply consenting.
islands-dialog-continue = Continuar
# Refuses the request.
islands-dialog-deny = Denegar


## Islands — agents' questions
##
## An agent (Claude, say) asking the person something: one question a page,
## with the options as rows beneath it. The dialog owns these words, not the
## agent — only the question and its options come from the agent itself.
## Buttons sit side by side and narrow: one word each.

# Sends the answers back to the agent, on the last (or only) question.
islands-dialog-answer = Responder
# Leaves every question unanswered and lets the agent carry on without them.
islands-dialog-skip = Omitir
# Goes on to the next question, keeping what has been picked so far. Shown in
# the place of "Answer" until the last question.
islands-dialog-next = Siguiente
# Goes back to the question before. A small button at the top-left corner; the
# chevron pointing back is drawn, so the word alone belongs here.
islands-dialog-back = Atrás
# Which question of how many this is: a caption on its own line between the
# options and the buttons, shown whenever there is more than one question.
islands-dialog-page = { $current } de { $total }
# Under a question that takes any number of answers, where the rows are
# toggles rather than a single choice. No full stop: it is a hint, not a
# sentence of instructions.
islands-dialog-multi-hint = Selecciona las que correspondan


## Accessibility
##
## Spoken by a screen reader, never drawn on screen, so these are the only
## strings in the catalogue with no width limit — say the whole thing rather
## than abbreviating. They name parts of the desktop a sighted person
## recognises by shape: read them as answers to "what is this?".

a11y-dock = Dock
a11y-app-running = En ejecución
a11y-app-not-running = No está en ejecución
a11y-app-switcher = Selector de aplicaciones
a11y-windows = Ventanas
a11y-workspaces = Escritorios
a11y-untitled-window = Ventana sin título
a11y-menu-bar = Barra de menús
a11y-status = Estado
a11y-tray-item = Elemento { $number }
a11y-notifications = Notificaciones
a11y-categories = Categorías
a11y-search-settings = Buscar ajustes
a11y-results = Resultados
a11y-settings = Ajustes
a11y-preview = Vista previa
a11y-preview-page = Vista previa, página { $page } de { $pages }
a11y-preview-pages = Vista previa, { $pages } páginas
a11y-preview-shortened = Vista previa, abreviada

## The Photos view

files-view-photos = Fotos
files-photos-day = { $weekday }, { $day } de { $month }
files-photos-day-year = { $weekday }, { $day } de { $month } de { $year }
files-photos-undated = Sin fecha
files-photos-other = Otros archivos
files-photos-summary = { $images }, { $folders }
files-photos-images =
    { $count ->
        [one] 1 imagen
       *[other] { $count } imágenes
    }
files-photos-folders =
    { $count ->
        [one] 1 carpeta
       *[other] { $count } carpetas
    }

files-weekday-sun = Domingo
files-weekday-mon = Lunes
files-weekday-tue = Martes
files-weekday-wed = Miércoles
files-weekday-thu = Jueves
files-weekday-fri = Viernes
files-weekday-sat = Sábado

files-month-long-jan = enero
files-month-long-feb = febrero
files-month-long-mar = marzo
files-month-long-apr = abril
files-month-long-may = mayo
files-month-long-jun = junio
files-month-long-jul = julio
files-month-long-aug = agosto
files-month-long-sep = septiembre
files-month-long-oct = octubre
files-month-long-nov = noviembre
files-month-long-dec = diciembre
files-photos-month = { $month } de { $year }
files-photos-folders-title = Carpetas
files-photos-group-day = Agrupar por día
files-photos-group-month = Agrupar por mes
files-photos-group-none = Sin agrupar
files-photos-info-kind = Imagen { $format }
files-photos-info-copied = Copiado
files-photos-info-dimensions = Dimensiones
files-photos-info-modified = Modificado
files-photos-info-taken = Tomada
files-photos-info-where = Ubicación
files-photos-info-camera = Cámara
files-photos-info-lens = Objetivo
files-photos-info-exposure = Exposición
files-photos-info-location = Ubicación
files-photos-info-many =
    { $count ->
        [one] 1 elemento
       *[other] { $count } elementos
    }


## otto-authorize — the panel that asks for the password before a sensitive setting changes.
## The reason line is composed by Otto from the setting and the value asked for; { $value } is the program or options, quoted.

authorize-cancel = Cancelar
authorize-error-failed = La autenticación ha fallado
authorize-path-in = { $name } (en { $dir })
polkit-unknown-program = Un programa desconocido

## Settings › Privacy: what apps were allowed, read from xdg-permission-store.

settings-pane-notifications = Notificaciones
notifications-do-not-disturb = No molestar
notifications-do-not-disturb-detail = Las notificaciones nuevas van directas a su pila sin abrirse, salvo las urgentes
notifications-show-in-top-bar = Mostrar en la barra superior
notifications-show-in-top-bar-detail = Una campana con un menú para activar y desactivar No molestar
notifications-group-apps = Apps
notifications-apps-none = Ninguna app ha enviado notificaciones todavía
notifications-delivery-banners = Avisos
notifications-delivery-stack-only = Solo pila
notifications-delivery-off = Desactivadas

privacy-applies-to-unsandboxed = se aplica a todas las apps fuera de un entorno aislado
privacy-app-unsandboxed = Apps fuera de un entorno aislado
privacy-decision-allow = Permitir
privacy-decision-ask = Preguntar
privacy-decision-deny = No permitir
privacy-forget = Olvidar
privacy-group-screen = Compartir pantalla
privacy-reading = Leyendo…
privacy-remembered-by = recordado por { $desktop }
privacy-remote-desktop = Controla el ratón y el teclado y ve tu pantalla
privacy-reset = Restablecer
privacy-screencast = Graba tu pantalla
privacy-screencast-monitor = Graba la pantalla { $screen }
privacy-screencast-window = Graba una ventana
privacy-screen-none = Ninguna app tiene permiso guardado para compartir tu pantalla
privacy-screenshot = Hace capturas de pantalla
privacy-screenshot-allowed = Hace capturas de pantalla sin preguntar
privacy-screenshot-denied = No puede hacer capturas de pantalla
privacy-store-unavailable = No se puede leer qué se permitió a las apps
privacy-store-unavailable-detail = El almacén de permisos (xdg-permission-store, parte de xdg-desktop-portal) no está disponible
settings-pane-privacy = Privacidad

screencast-picker-remember = Recordar para { $app }

## Users pane

settings-pane-account = Usuarios
settings-account-picture = Imagen
settings-account-picture-detail = Se muestra en las pantallas de inicio de sesión y de bloqueo
settings-account-choose-picture = Elegir una imagen
settings-account-picture-unreadable = Ese archivo no es una imagen que Otto pueda leer
settings-account-full-name = Nombre completo
settings-account-name = Nombre de la cuenta
settings-account-type = Tipo de cuenta
settings-account-type-administrator = Administrador
settings-account-type-standard = Estándar
settings-account-no-accountsservice = No se puede cambiar aquí: AccountsService no está en ejecución
settings-account-not-permitted = El sistema no ha permitido este cambio
settings-group-password = Contraseña
settings-account-current-password = Contraseña actual
settings-account-new-password = Nueva contraseña
settings-account-confirm-password = Confirmar la nueva contraseña
settings-account-change-password = Cambiar contraseña
settings-account-change-password-ellipsis = Cambiar contraseña…
settings-account-password-detail = Se usa para iniciar sesión, desbloquear la pantalla y aprobar cambios
settings-account-password-changing = Cambiando la contraseña…
settings-account-password-changed = Contraseña cambiada
settings-account-password-missing = Escribe tu contraseña actual y una nueva
settings-account-password-mismatch = Las contraseñas nuevas no coinciden
settings-account-password-same = La contraseña nueva es igual a la actual
settings-account-password-wrong-current = La contraseña actual no es correcta
settings-account-password-failed = No se ha podido cambiar la contraseña
settings-account-reset-password-ellipsis = Restablecer contraseña…
settings-account-reset-detail = Establecer una contraseña nueva para esta cuenta
settings-account-working = Esperando al sistema…
settings-users-you = { $kind } · Tú
settings-users-reset-title = Restablecer la contraseña de { $name }
settings-users-reset-action = Restablecer contraseña
settings-users-add-title = Añadir usuario
settings-users-add-action = Añadir usuario
settings-users-delete-title = ¿Eliminar a { $name }?
settings-users-delete-body = Ya no podrá iniciar sesión. Su carpeta personal se conserva.
settings-users-delete-action = Eliminar usuario
settings-users-invalid-name = Los nombres de cuenta empiezan por una letra minúscula y solo usan a–z, 0–9, - y _
settings-users-name-taken = Ya existe una cuenta con ese nombre
settings-users-password-missing = Escribe una contraseña para la cuenta

## Ajustes › Dictado

settings-pane-dictation = Dictado
settings-dictation-intro = La voz se escribe en un campo de texto y se reconoce en este ordenador. Ctrl+D dicta en el lanzador, y Ctrl+Alt+M en otras apps. Sin un campo de texto activo, las palabras van a Ask.
settings-dictation-model = Modelo
settings-dictation-model-missing = { $name } aún no se ha descargado ({ $size }). Descárgalo para empezar a dictar.
settings-dictation-models = Modelos
settings-dictation-models-checking = Comprobando…
settings-dictation-models-unavailable = El servicio de voz, otto-stt, no está instalado o no se ha iniciado.
settings-dictation-download = Descargar
settings-dictation-cancel = Cancelar
settings-dictation-use = Usar
settings-dictation-remove = Quitar
settings-dictation-show = Mostrar
settings-dictation-hide = Ocultar
settings-dictation-more-models = { $count } modelos más
settings-dictation-fewer-models = Menos modelos
settings-dictation-more-models-detail = Para otros idiomas, o más grandes y precisos.
settings-dictation-in-use = En uso
settings-dictation-downloading = Descargando… { $done } de { $total }
settings-dictation-download-failed = La descarga no terminó: { $error }
settings-dictation-language = Idioma
settings-dictation-language-auto = Automático
settings-dictation-language-detail = El idioma hablado. Los modelos que entienden varios idiomas lo detectan en Automático.
settings-dictation-sounds = Sonidos
settings-dictation-sounds-detail = Un sonido cuando se abre el micrófono y otro cuando se cierra
settings-dictation-caps-lock = Dictar con Bloq Mayús
settings-dictation-caps-lock-detail = Bloq Mayús inicia y detiene el dictado en lugar de fijar las mayúsculas. Su luz se enciende mientras el dictado escucha
settings-dictation-caps-lock-remapped = Tus opciones de teclado ya le dan otro uso a Bloq Mayús, así que sigue con ese
settings-dictation-autostart = Iniciar el dictado al entrar
settings-dictation-autostart-detail = Inicia otto-dictate con la sesión, como la barra superior. Se aplica en el próximo inicio de sesión

## Studio — menus and the keyboard shortcuts sheet

studio-menu-file = Archivo
studio-menu-edit = Edición
studio-menu-marks = Marcas
studio-menu-view = Visualización
studio-menu-help = Ayuda
studio-close = Cerrar ventana
studio-undo = Deshacer
studio-redo = Rehacer
studio-copy = Copiar
studio-select-all = Seleccionar todo
studio-pen = Señalar al agente
studio-show-marks = Mostrar marcas
studio-delete-mark = Eliminar la última marca
studio-zoom-in = Ampliar
studio-zoom-out = Reducir
studio-zoom-fit = Ajustar a la ventana
studio-previous-page = Página anterior
studio-next-page = Página siguiente
studio-sidebar = Mostrar páginas
studio-chat = Mostrar chat
studio-shortcuts = Atajos de teclado
studio-sheet-document = Documento
studio-sheet-chat = Chat
studio-sheet-scroll = Desplazar
studio-sheet-page = Pantalla siguiente
studio-sheet-ends = Principio y final
studio-sheet-zoom-pointer = Zoom en el puntero
studio-sheet-stop = Soltar el lápiz
studio-sheet-send = Enviar
studio-sheet-dictate = Dictar
studio-sheet-stop-agent = Detener el agente
studio-sheet-to-document = Volver al documento
studio-sheet-cmd = Cmd funciona donde funciona Ctrl
# Toggle: the strip of tools that fill in and mark up a PDF, written into
# the file itself.
studio-markup = Herramientas de marcación
# Writes a PDF's form and markup changes over the file.
studio-save = Guardar
# Saves the PDF under another name or in another folder, and carries on with that file.
studio-save-as = Guardar como…
# The save dialog's title.
studio-save-as-title = Guardar una copia
studio-open-title = Abrir en Studio
studio-open-filter-all = Imágenes y documentos
studio-open-filter-pictures = Imágenes
studio-pick-hint = Elige un archivo para abrir
# The line under the file's name in the header: how many pages it has.
studio-subtitle-pages =
    { $count ->
        [one] { $count } página
       *[other] { $count } páginas
    }
# The same line, while the file holds changes not yet saved.
studio-subtitle-edited = Editado
# Asked when a window with unsaved changes is closed. $name is the file's name.
studio-close-title = ¿Guardar los cambios en «{ $name }»?
studio-close-body = Si no los guardas, los cambios se pierden.
studio-close-discard = No guardar
studio-close-cancel = Cancelar
# Asked when saving would replace changes made to the file by another app
# since it was opened. $name is the file's name.
studio-changed-title = «{ $name }» ha cambiado en el disco
studio-changed-body = Al guardar se reemplazan los cambios hechos en otro lugar.
# Saves over the file anyway, replacing the changes made elsewhere.
studio-changed-overwrite = Guardar igualmente
# Shown when a PDF's changes couldn't be written; the reason follows on its
# own line. $name is the file's name.
studio-save-failed-title = No se ha podido guardar «{ $name }»
studio-save-failed-body = Guarda una copia en otro lugar para conservar los cambios.
# Deletes the highlight, drawing, text or signature selected on the page.
studio-delete-selection = Eliminar selección
studio-sheet-next-field = Siguiente campo del formulario
# The card a signature is drawn on, once, before it is placed on a PDF.
studio-signature-title = Dibujar la firma
studio-signature-hint = Firma sobre la línea
studio-signature-clear = Borrar
studio-signature-cancel = Cancelar
studio-signature-done = Listo
studio-menu-markup = Marcación
studio-markup-select = Seleccionar
studio-markup-highlight = Resaltar
studio-markup-underline = Subrayar
studio-markup-strike-out = Tachar
studio-markup-draw = Dibujar
studio-markup-text = Texto
studio-markup-signature = Firma
studio-new-signature = Dibujar firma nueva…
studio-signature-from-photo = Hacer una foto…
studio-manage-signatures = Gestionar firmas…
studio-signature-row = Firma { $number }
studio-photo-title = Firma desde una foto
studio-photo-hint = Firma en papel blanco y ponlo delante de la cámara.
studio-photo-asking = Pidiendo acceso a la cámara…
studio-photo-starting = Iniciando la cámara…
studio-photo-no-camera = No se encontró ninguna cámara
studio-photo-refused = Studio no tiene permiso para usar la cámara
studio-photo-failed = La cámara ha dejado de funcionar
studio-photo-picture-failed = No se pudo abrir esa imagen
studio-photo-result-empty = Aquí aparece tu firma
studio-photo-contrast = Contraste
studio-photo-choose = Elegir una imagen…
studio-photo-use = Usar
studio-photo-open-title = Elige una imagen de tu firma
studio-manage-title = Tus firmas
studio-manage-empty = Aún no hay firmas
studio-manage-delete = Eliminar

## Network: the top bar's indicator, its password dialog, and the Settings pane

settings-pane-network = Red
settings-network-reading = Leyendo la red…
settings-network-unavailable = NetworkManager no está en ejecución
settings-network-unavailable-detail = Otto muestra y cambia la red a través de NetworkManager. Inícialo o usa las herramientas de tu servicio de red.
settings-network-wifi = Wi-Fi
settings-network-wifi-hard-blocked = Desactivada con el interruptor inalámbrico del ordenador
settings-network-wifi-soft-blocked = Desactivada por el modo avión. Al activar la Wi-Fi, se desactiva.
settings-network-current = Red
settings-network-not-connected = Sin conexión
settings-show-network = Mostrar el estado de la red en la barra superior
settings-show-sound = Mostrar el sonido en la barra superior
settings-group-network-status = Estado
settings-group-network-known = Redes conocidas
settings-network-kind-wifi = Wi-Fi
settings-network-kind-ethernet = Ethernet
settings-network-kind-vpn = VPN
settings-network-state-connected = Conectado
settings-network-state-connecting = Conectando…
settings-network-state-disconnecting = Desconectando…
settings-network-state-disconnected = Sin conexión
settings-network-state-unplugged = Cable desconectado
settings-network-state-off = Desactivado
settings-network-state-failed = No se pudo conectar
settings-network-ipv4 = Dirección IPv4
settings-network-router = Router
settings-network-dns = Servidores DNS
settings-network-ipv6 = Dirección IPv6
settings-network-hardware-address = Dirección física
settings-network-limited = Conectado, pero no se llega a internet. Puede que una página de inicio de sesión espere en el navegador.
settings-network-known-none = No hay redes guardadas
settings-network-known-detail = Conectarse automáticamente
settings-network-known-in-use = En uso · Conectarse automáticamente
settings-network-forget = Olvidar
settings-group-network-connection = Conexión
settings-network-signal = Señal
settings-network-signal-weak = Débil
settings-network-signal-fair = Regular
settings-network-signal-good = Buena
settings-network-signal-excellent = Excelente
settings-network-band = Banda
settings-network-band-value = { $band }, canal { $channel }
settings-network-link-rate = Velocidad del enlace
settings-network-security = Seguridad
settings-network-security-open = Ninguna
settings-network-security-wpa2 = WPA2 Personal
settings-network-security-wpa3 = WPA3 Personal
settings-network-security-enterprise = WPA Empresa
settings-network-bssid = Punto de acceso
settings-group-network-tcpip = TCP/IP — { $name }
settings-group-network-options = Opciones — { $name }
settings-network-mac-wifi = Dirección Wi-Fi privada
settings-network-mac-wired = Dirección privada
settings-network-mac-off = No
settings-network-mac-stable = Fija para esta red
settings-network-mac-random = Cambia con el tiempo
settings-network-mac-unset = Predeterminada
settings-network-mac-preserve = La que tenga el dispositivo
settings-network-mac-detail = Se aplica la próxima vez que se conecte
settings-network-metered = Conexión medida
settings-network-metered-detail = Las apps que lo tienen en cuenta frenan las descargas grandes
settings-network-metered-auto = Automática
settings-network-metered-on = Sí
settings-network-metered-off = No
settings-network-metered-now = Medida
settings-network-metered-yes = Sí
settings-network-metered-guessed = Sí (supuesto)
settings-network-password = Contraseña
settings-network-password-show = Mostrar…
settings-network-password-detail = Verla o compartirla con un código QR
settings-network-password-reading = Leyendo la contraseña…
settings-network-password-not-stored = La contraseña no está guardada con esta red, así que no se puede mostrar
settings-network-password-enterprise = Esta red inicia sesión con una cuenta, así que no hay contraseña que compartir
settings-network-password-denied = No tienes permiso para leer la contraseña de esta red
settings-network-share-body = Apunta la cámara de un móvil al código para unirte a esta red.
settings-network-share-open = Esta red no tiene contraseña. Apunta la cámara de un móvil al código para unirte.
settings-network-share-too-long = El nombre y la contraseña son demasiado largos para un código.
settings-network-share-done = Listo
settings-network-settings-for = Configuración de
settings-network-configure-ipv4 = Configurar IPv4
settings-network-configure-ipv6 = Configurar IPv6
settings-network-method-dhcp = Automático (DHCP)
settings-network-method-auto = Automático
settings-network-method-dhcp-only = Automático, solo DHCP
settings-network-method-manual = Manualmente
settings-network-method-link-local = Solo enlace local
settings-network-method-shared = Compartir esta conexión
settings-network-method-off = Desactivado
settings-network-router-v6 = Router IPv6
settings-network-address-detail-v4 = Con su prefijo, como 192.168.1.20/24
settings-network-address-detail-v6 = Con su prefijo, como fd00::20/64
settings-group-network-dns = DNS
settings-network-dns-auto = DNS automático
settings-network-dns-auto-detail = Consultar también los servidores que ofrece la red
settings-network-dns-detail = Se consultan primero. Separa varios con comas.
settings-network-dns-search = Dominios de búsqueda
settings-network-dns-search-detail = Se añaden a nombres sin punto. ~dominio solo enruta.
settings-network-dns-in-use = Servidores en uso
settings-network-changes = Cambios
settings-network-revert = Revertir
settings-network-apply = Aplicar
settings-network-unsaved = Sin aplicar todavía
settings-network-applying = Aplicando…
settings-network-apply-failed = NetworkManager rechazó el cambio: { $reason }
settings-network-error-no-address = { $family } está en Manualmente pero no tiene dirección.
settings-network-error-bad-address = { $family }: «{ $value }» no es una dirección con prefijo.
settings-network-error-bad-router = { $family }: «{ $value }» no es una dirección de router.
settings-network-error-address-v4 = Una dirección IPv4 todavía está incompleta.
settings-network-error-address-v6 = Una dirección IPv6 todavía está incompleta.
settings-network-error-bad-dns = «{ $value }» no es una dirección de servidor DNS.
settings-network-error-bad-domain = «{ $value }» no es un nombre de dominio.
settings-network-ethernet-no-profile = Todavía no hay ninguna conexión por cable guardada. Al conectar un cable, NetworkManager crea una.
settings-group-network-vpn = VPN
settings-network-vpn-none = No hay conexiones VPN
settings-network-vpn-add = Añadir una VPN
settings-network-vpn-add-detail = Un archivo .conf de WireGuard o .ovpn de OpenVPN
settings-network-vpn-import = Importar…
settings-network-vpn-import-title = Importar una VPN
settings-network-vpn-import-filter = Configuraciones de VPN
settings-network-vpn-import-unknown = Solo se pueden importar archivos .conf de WireGuard y .ovpn de OpenVPN
settings-network-vpn-import-failed = No se importó: { $reason }
settings-network-vpn-import-no-nmcli = No se importó: nmcli no está instalado
bar-network-wifi = Wi-Fi
bar-network-wifi-hard-blocked = Wi-Fi — desactivada con el interruptor inalámbrico
bar-network-wifi-soft-blocked = Desactivada por el modo avión
bar-network-connecting = { $name } — conectando…
bar-network-secured = Protegida
bar-network-joining = Conectando…
bar-network-join-failed = No se pudo conectar
bar-network-none-found = No se encontraron redes
bar-network-other = Otras redes
bar-network-ethernet-connected = Ethernet — conectado
bar-network-ethernet-connecting = Ethernet — conectando…
bar-network-ethernet-unplugged = Ethernet — cable desconectado
bar-network-ethernet-disconnected = Ethernet — sin conexión
bar-network-disconnect = Desconectarse de «{ $name }»
bar-network-settings = Configuración de red…
bar-network-join-other = Conectarse a otra red…
bar-network-ethernet-connected-speed = Ethernet — conectado, { $speed }
bar-network-channel = canal { $channel }

## Top bar — sound
##
## The speaker in the top bar and the menu under it.

# Captions over the menu's groups: where sound plays, where it is recorded
# from, and the apps playing.
bar-sound-output = Salida
bar-sound-input = Entrada
bar-sound-apps = Apps
# Screen-reader names of the sliders. $app is an app's name, e.g. Firefox.
bar-sound-output-volume = Volumen de salida
bar-sound-input-volume = Volumen de entrada
bar-sound-app-volume = Volumen de { $app }
# Screen-reader names of the round mute buttons beside the sliders.
bar-sound-mute-output = Silenciar la salida
bar-sound-mute-input = Silenciar la entrada
bar-sound-mute-app = Silenciar { $app }
bar-sound-app-output-default = Predeterminada
bar-sound-app-follow-default = Seguir la predeterminada
bar-sound-app-output = Salida de { $app }
# Beside each output and input, in the shortcut column: what kind of device
# it is. Virtual is one made in software, such as a mix or an effect.
bar-sound-kind-bluetooth = Bluetooth
bar-sound-kind-usb = USB
bar-sound-kind-hdmi = HDMI
bar-sound-kind-virtual = Virtual
bar-sound-kind-built-in = Integrado
bar-sound-kind-airplay = AirPlay
# The menu's last row, which opens the Mixer app.
bar-sound-open-mixer = Abrir el mezclador…
bar-sound-recording = Grabando
bar-sound-recording-stop-dictation = Detener el dictado
bar-sound-recording-dictation-settings = Ajustes de dictado…
# What a screen reader calls the indicator. $percent is a whole number and
# $device the output's name.
bar-sound-label = Sonido, { $percent } %, { $device }
bar-sound-label-muted = Sonido silenciado, { $device }
bar-sound-label-none = Sonido, sin salida
bar-sound-label-recording = Micrófono en uso por { $apps }
bar-join-title = Conectarse a «{ $name }»
bar-join-body = Introduce la contraseña de esta red Wi-Fi.
bar-join-body-wep = Introduce la clave WEP de esta red Wi-Fi.
bar-join-body-retry = La contraseña no se aceptó. Introdúcela de nuevo.
bar-join-hidden-title = Conectarse a una red oculta
bar-join-hidden-body = Introduce el nombre de la red y cómo está protegida.
bar-join-name = Nombre de la red
bar-join-password = Contraseña
bar-join-show-password = Mostrar contraseña
bar-join-security-none = Ninguna
bar-join-cancel = Cancelar
bar-join-join = Conectarse
bar-network-label-disconnected = Red: sin conexión
bar-network-label-off = Red: Wi-Fi desactivada
bar-network-label-hard-blocked = Red: Wi-Fi desactivada con el interruptor inalámbrico
bar-network-label-connecting = Red: conectando
bar-network-label-wired = Red: por cable, conectada
bar-network-label-wifi = Wi-Fi: conectada a { $name }, señal { $signal }
bar-network-label-limited = { $state }, sin internet
bar-network-signal-weak = débil
bar-network-signal-fair = regular
bar-network-signal-good = buena
bar-network-signal-excellent = excelente
schema-topbar-show-network-label = Mostrar el estado de la red
schema-topbar-show-network-description = El indicador de Wi-Fi y cable de la barra superior, con un menú para conectarse a una red. Aparece donde se ejecuta NetworkManager.
schema-topbar-show-sound-label = Mostrar el sonido
schema-topbar-show-sound-description = El altavoz de la barra superior, con un menú para el volumen, la salida y la entrada, y las apps que reproducen sonido. Aparece donde se ejecuta PipeWire.
schema-topbar-show-notifications-label = Mostrar notificaciones
schema-topbar-show-notifications-description = Una campana en la barra superior, con un menú para No molestar y los ajustes de notificaciones.
schema-notifications-do-not-disturb-label = No molestar
schema-notifications-do-not-disturb-description = Las notificaciones nuevas van a su pila sin abrirse, salvo las urgentes.

## otto-mixer: the PipeWire graph as a patchbay (Graph), and the sound
## server's rate and buffer size (Engine). A card is about 220 px wide; the
## toolbar and the banner share one line with their buttons.

audio-title = Mezclador
audio-window-title = Mezclador de Otto — { $pane }
audio-pane-graph = Grafo
audio-pane-engine = Motor
audio-no-server-title = El servidor de sonido no está en ejecución
audio-no-server-body = El mezclador se conectará en cuanto se inicie PipeWire.
audio-no-server-start = Iniciar PipeWire
audio-graph-empty = Nada que mostrar con estos filtros
audio-filter-audio = Audio
audio-filter-midi = MIDI
audio-filter-video = Vídeo
# Zooms the canvas so every card is in view.
audio-fit = Ajustar
# The toolbar's key to the wires: solid ones are kept by the audio service.
audio-legend-saved = Guardados
audio-legend-unsaved = Sin guardar
# Headings over the canvas's default columns.
audio-column-sources = Orígenes
audio-column-between = Efectos y dispositivos virtuales
audio-column-destinations = Destinos
audio-column-midi-video = MIDI y vídeo
# The title bar's readout of the engine, e.g. "48 kHz · 256 · 5.3 ms".
audio-readout = { $rate } · { $frames } · { $ms } ms
# Saves every link on the canvas so the audio service puts them back.
audio-save-routing = Guardar rutas
# On the selected wire.
audio-save-link = Guardar enlace
audio-forget-link = Olvidar
audio-remove-link = Eliminar
audio-service-down = Los enlaces guardados no se conservan mientras el servicio de audio está desactivado.
audio-service-start = Iniciar servicio
# The sidebar's foot: whether the audio service is keeping saved links.
audio-service-on = El servicio de audio está activo
audio-service-off = El servicio de audio está desactivado
# What a card stands for, under its name.
audio-role-playing = Reproduce sonido
audio-role-recording = Graba
audio-role-output-device = Dispositivo de salida
audio-role-input-device = Dispositivo de entrada
audio-role-virtual-output = Salida virtual
audio-role-virtual-input = Entrada virtual
audio-role-airplay = Altavoz AirPlay
audio-role-duplex = Entrada y salida
audio-role-midi = MIDI
audio-role-video = Vídeo
audio-role-other = Otro
# A folded row with more channels than fit, e.g. "8 channels".
audio-channels = { $count } canales
# A sink's monitor ports folded into one row, e.g. "Monitor FL FR".
audio-monitor = Monitor { $channels }
audio-state-running = En ejecución
audio-state-idle = Inactivo
audio-state-suspended = Suspendido
audio-state-error = Error
audio-state-creating = Iniciando
audio-detail-app = App
audio-detail-class = Clase de medio
audio-detail-state = Estado
# How saved links name this node across plugs and restarts.
audio-detail-identity = Guardado como
# Over the details panel's name.
audio-detail-selected = Selección
audio-detail-format = Formato
audio-detail-latency = Latencia
audio-detail-delay = Retraso
# A channel count in the format, e.g. "F32 · 48 kHz · 2 ch".
audio-detail-channels = { $count ->
    [one] { $count } canal
    [many] { $count } canales
   *[other] { $count } canales
}
audio-detail-links = Enlaces
audio-detail-no-links = Sin enlaces
# A connection the audio service keeps.
audio-detail-saved = Guardado
# Saves one connection, from the details panel.
audio-save = Guardar
# Connections past the ones listed, e.g. "3 more".
audio-detail-more-links = { $count } más
# The node's raw PipeWire properties, folded away, e.g. "Properties (42)".
audio-detail-properties-count = Propiedades ({ $count })
audio-engine-title = Motor
audio-engine-rate = Frecuencia de muestreo
audio-engine-rate-auto = { $rate }, elegida por el motor
audio-engine-rate-forced = { $rate }, fijada aquí
# Lets the engine pick the value itself.
audio-engine-auto = Auto
# A sample rate, e.g. "48 kHz" or "44.1 kHz".
audio-khz = { $value } kHz
audio-engine-quantum = Tamaño del búfer
# Under the buffer tiles, e.g. "Default 1024, from 32 to 2048 frames".
audio-engine-quantum-range-short = Predeterminado { $default }, de { $min } a { $max } frames
audio-engine-intro = Con qué frecuencia se ejecuta el servidor de sonido y cuánto sonido procesa cada vez.
audio-engine-latency-now = Latencia actual
# e.g. "256 frames at 48000 Hz"
audio-engine-frames-at = { $frames } frames a { $rate } Hz
# A value forced in this app rather than left to the engine.
audio-engine-set-here = Fijado aquí
audio-engine-rate-note = Los flujos con otras frecuencias se remuestrean.
# Milliseconds, alone after a large number, and with one.
audio-ms = ms
audio-ms-value = { $ms } ms
# A rate in a tight control, e.g. "48k" or "44.1k".
audio-khz-short = { $value }k
audio-engine-reset = Restablecer
audio-engine-note = Los cambios se aplican al instante. El servicio de audio los restaura cuando se reinicia el servidor de sonido.
audio-pane-devices = Dispositivos
audio-devices-title = Dispositivos
audio-devices-intro = Los cambios se aplican al instante y el servidor de sonido los recuerda.
audio-devices-empty = No hay dispositivos de sonido
# Row labels on a device's card.
audio-devices-profile = Perfil
audio-devices-codec = Códec
audio-devices-output-port = Puerto de salida
audio-devices-input-port = Puerto de entrada
# Where the device's volume is set: on its own hardware mixer, or in software.
audio-devices-volume = Control de volumen
audio-devices-volume-hardware = Hardware
audio-devices-volume-software = Software
# When output and input differ, e.g. "Output: Hardware · Input: Software".
audio-devices-volume-output = Salida: { $control }
audio-devices-volume-input = Entrada: { $control }
# A port with nothing plugged in, e.g. "Headphones (unplugged)".
audio-devices-unplugged = { $port } (desconectado)
# Under a Bluetooth device's codecs.
audio-devices-codec-note = Cambiar de códec interrumpe el sonido un momento.
# Beside a device's name: the channels it records and plays now, e.g. "2 in · 2 out".
audio-devices-inputs = { $count ->
    [one] { $count } entrada
    [many] { $count } entradas
   *[other] { $count } entradas
}
audio-devices-outputs = { $count ->
    [one] { $count } salida
    [many] { $count } salidas
   *[other] { $count } salidas
}
# Beside a device's name when its profile is Off.
audio-devices-off = Desactivado
# What a device is, under its name.
audio-devices-kind-bluetooth = Dispositivo Bluetooth
audio-devices-kind-bluetooth-headphones = Auriculares Bluetooth
audio-devices-kind-bluetooth-headset = Auriculares con micrófono Bluetooth
audio-devices-kind-bluetooth-speaker = Altavoz Bluetooth
audio-devices-kind-usb = Audio USB
audio-devices-kind-built-in = Audio integrado
audio-devices-kind-other = Tarjeta de sonido

# The AirPlay speakers card under the device cards: a switch that has the
# audio service look for AirPlay speakers on the network.
audio-airplay-title = Altavoces AirPlay
audio-airplay-intro = Reproducir en altavoces y receptores AirPlay de la red.
audio-airplay-service-down = Los altavoces AirPlay solo aparecen mientras el servicio de audio está en ejecución.
# { $package } is a package name, such as pipewire-zeroconf.
audio-airplay-missing-module = AirPlay necesita { $package }, que no está instalado.
# The command is typed as is; keep it untranslated.
audio-airplay-missing-avahi = AirPlay necesita Avahi para encontrar altavoces. Para activarlo: systemctl enable --now avahi-daemon
audio-airplay-searching = Buscando altavoces en la red…
# Beside a speaker that's playing now; the others say audio-airplay-tag.
audio-airplay-playing = Reproduciendo
audio-airplay-tag = AirPlay
audio-airplay-delay = Los altavoces AirPlay suenan con unos 2 segundos de retraso, así que no se mantienen sincronizados con el vídeo.
# The value of the Delay fact in the Graph's details panel.
audio-airplay-delay-short = Unos 2 s, por la red

## otto-mixer — Virtual devices: outputs, inputs and loopbacks the audio
## service makes. The cards are about 260 px wide; the form's labels sit in a
## column of about 78 px.

audio-pane-virtual = Dispositivos virtuales
audio-virtual-title = Dispositivos virtuales
audio-virtual-intro = Salidas, entradas y loopbacks que crea el servicio de audio. Las apps los ven como cualquier otro dispositivo.
audio-virtual-service-down = Los dispositivos virtuales solo existen mientras el servicio de audio está en ejecución.
audio-virtual-new-heading = Nuevo dispositivo virtual
audio-virtual-name = Nombre
# Greyed out in the empty name field.
audio-virtual-name-placeholder = Mezcla para stream, Entrada de llamadas…
audio-virtual-kind = Tipo
audio-virtual-channels = Canales
audio-virtual-add = Añadir
audio-virtual-kind-output = Salida
audio-virtual-kind-input = Entrada
# Plays what reaches its input straight out of its output.
audio-virtual-kind-loopback = Loopback
audio-virtual-about-output = Las apps reproducen en él como en un altavoz. Lo que reproducen sale por su monitor, para que otra app lo grabe.
audio-virtual-about-input = Las apps graban de él como de un micrófono. En Grafo se le puede enlazar cualquier cosa.
audio-virtual-about-loopback = Pasa su entrada directamente a su salida. Empieza sin enlaces: sus dos lados se enlazan en Grafo.
# Channel layouts. 5.1 and 7.1 are surround layouts; keep the numbers.
audio-virtual-mono = Mono
audio-virtual-stereo = Estéreo
audio-virtual-quad = Quad
audio-virtual-surround-51 = 5.1
audio-virtual-surround-71 = 7.1
audio-virtual-made-heading = Dispositivos
audio-virtual-none = Aún no hay dispositivos virtuales
# Under a device's name, e.g. "Output · Stereo".
audio-virtual-card-kind = { $kind } · { $channels }
# The service runs but the device has not appeared yet.
audio-virtual-state-waiting = Creándose
audio-virtual-state-no-service = Se crea cuando se inicia el servicio de audio
audio-virtual-rename = Renombrar
audio-virtual-remove = Eliminar
audio-virtual-save-name = Guardar
audio-virtual-cancel = Cancelar
# Example devices the offscreen preview shows when none are saved.
audio-virtual-sample-output = Mezcla para stream
audio-virtual-sample-input = Entrada de llamadas
audio-virtual-sample-loopback = Monitor del micro

# The Graph section's view switch, in its toolbar: cards and wires, a grid
# of sources against destinations, or one row per path the sound takes.
audio-view-patchbay = Patchbay
audio-view-matrix = Matriz
audio-view-lanes = Carriles
# The matrix's top-left corner: rows are where sound comes from, columns
# where it goes.
audio-matrix-corner = De ↓ · A →
# Over the Lanes view, which shows links but does not make them.
audio-lanes-note = Cada carril sigue el sonido desde donde empieza hasta donde termina. Los enlaces se hacen en Patchbay o en Matriz.
audio-lanes-empty = No hay nada enlazado con estos filtros
## otto-mixer — Effects: equalisers, limiters, compressors and noise
## suppression the audio service hosts, each sitting on a device. The list
## beside the editor is about 230 px wide; band cards are about 130 px wide.

audio-pane-effects = Efectos
audio-effects-service-down = Los efectos solo existen mientras el servicio de audio está en ejecución.
# List headings, shown in small capitals.
audio-effects-outputs = Efectos de salida
audio-effects-inputs = Efectos de entrada
audio-effects-none = Aún no hay ninguno
audio-effects-new = Nuevo efecto
# Under an effect's name in the list, e.g. "Equaliser · Headphones".
audio-effects-caption = { $kind } · { $place }
# The list caption of an effect that is switched off.
audio-effects-caption-off = { $caption } · Desactivado
# Where an effect that sits on another effect is, e.g. "after Headphone EQ".
audio-effects-after = después de { $name }
audio-effects-kind-equaliser = Ecualizador
audio-effects-kind-limiter = Limitador
audio-effects-kind-compressor = Compresor
audio-effects-kind-noise = Supresión de ruido
audio-effects-about-equaliser = Moldea el sonido con hasta diez bandas o con un perfil de auriculares de AutoEQ.
audio-effects-about-limiter = Mantiene los picos bajo un techo, para que nada suene más fuerte de lo que hayas fijado.
audio-effects-about-compressor = Iguala los pasajes fuertes y suaves, para una escucha estable.
audio-effects-about-noise = Quita el ruido de fondo de una voz. Para micrófonos.
audio-effects-kind-voice = Limpieza de voz
audio-effects-about-voice = Quita lo que suena por tus altavoces, para que los demás no se oigan a sí mismos, y si quieres, el ruido constante, los clics del teclado, el retumbe y los cambios de volumen. Para micrófonos.
audio-effects-kind-speaker = Corrección de altavoces
audio-effects-about-speaker = Ajusta los altavoces con un archivo de respuesta al impulso, como el ajuste que trae de fábrica un portátil. Puede recortar antes los graves.
# A kind whose plugin is missing, in the new effect form. $package is a
# distribution package name; keep it as it is.
audio-effects-missing = Necesita { $package }, que no está instalado
# Over an effect whose plugin is missing.
audio-effects-missing-made = Este efecto necesita { $package }, que no está instalado, así que el servicio de audio no puede crearlo.
audio-effects-new-heading = Nuevo efecto
# Whether the effect is for what plays (output) or what is recorded (input).
audio-effects-side = Para
audio-effects-side-output = Salida
audio-effects-side-input = Entrada
# The device the new effect sits on.
audio-effects-device = Dispositivo
audio-effects-no-device = Ningún dispositivo
audio-effects-add = Añadir efecto
audio-effects-cancel = Cancelar
# Beside the switch that turns the effect on and off.
audio-effects-on = Activado
audio-effects-remove = Eliminar
audio-effects-import = Importar
# The equaliser's preset pop-up, showing the preset last applied.
audio-effects-preset-custom = Personalizado
audio-effects-preset-flat = Plano
audio-effects-preset-import = Importar archivo AutoEQ…
# A preset imported from an AutoEQ file named after the headphones.
audio-effects-preset-autoeq = { $name } (AutoEQ)
audio-effects-import-title = Importar un perfil AutoEQ
# File dialog filters.
audio-effects-import-filter = Perfiles AutoEQ (ParametricEQ.txt)
audio-effects-import-all = Todos los archivos
audio-effects-imported =
    { $count ->
        [one] Se importó una banda.
        [many] Se importaron { $count } bandas.
       *[other] Se importaron { $count } bandas.
    }
audio-effects-imported-skipped =
    { $count ->
        [one] Se importó una banda
        [many] Se importaron { $count } bandas
       *[other] Se importaron { $count } bandas
    }; { $skipped ->
        [one] se omitió un filtro.
        [many] se omitieron { $skipped } filtros.
       *[other] se omitieron { $skipped } filtros.
    }
audio-effects-import-failed = Ese archivo no es un perfil ParametricEQ de AutoEQ.
audio-effects-import-unreadable = No se pudo leer ese archivo.
# The first step of the chain line when nothing plays through the effect.
audio-effects-chain-no-apps = Ninguna app
# Heading of the frequency response curve, in small capitals.
audio-effects-response = Respuesta
# The gain applied before the bands.
audio-effects-preamp = Preamplificador
audio-effects-band = Banda { $number }
audio-effects-band-low-shelf = Low shelf
audio-effects-band-peak = Pico
audio-effects-band-high-shelf = High shelf
audio-effects-band-low-pass = Paso bajo
audio-effects-band-high-pass = Paso alto
# Band card rows: frequency, gain and Q (the band's width). Keep them short.
audio-effects-freq = Frec.
audio-effects-gain = Ganancia
audio-effects-q = Q
audio-effects-add-band = Añadir banda
audio-effects-hint = Arrastra un punto de la curva para mover una banda; desplázate sobre él para cambiar su anchura. Arrastra un valor hacia un lado para cambiarlo. Cada cambio se oye al instante.
# Units. $value is already formatted, with its sign.
audio-effects-db = { $value } dB
audio-effects-hz = { $value } Hz
audio-effects-khz = { $value } kHz
audio-effects-seconds = { $value } s
# A compression ratio, e.g. "4.0:1".
audio-effects-ratio = { $value }:1
audio-effects-percent = { $value } %
audio-effects-param-input-gain = Ganancia de entrada
audio-effects-param-limit = Techo
audio-effects-param-release = Liberación
audio-effects-param-threshold = Umbral
audio-effects-param-ratio = Ratio
audio-effects-param-attack = Ataque
audio-effects-param-knee = Rodilla
audio-effects-param-makeup = Ganancia de compensación
# How sure noise suppression must be that it hears a voice before it lets
# sound through.
audio-effects-param-voice-threshold = Umbral de voz
# How long sound keeps going through after the voice stops.
audio-effects-param-grace = Retención
audio-effects-param-strength = Intensidad
audio-effects-param-rumble = Quitar el retumbe
audio-effects-param-auto-gain = Igualar el volumen
audio-effects-param-clicks = Clics del teclado
audio-effects-level-in = Micrófono
audio-effects-level-out = Limpio
audio-effects-listen = Escuchar
audio-effects-listen-hint = Usa auriculares, o el micro se oye a sí mismo
audio-effects-gate-open = Micro abierto
audio-effects-gate-closed = Silenciado
audio-effects-hint-strength = Bájala para dejar volver algo del sonido de la sala si tu voz suena procesada.
audio-effects-hint-threshold = Cuánta seguridad necesita de que estás hablando antes de abrir el micro. Quédate en silencio y súbelo hasta que Limpio diga Silenciado; bájalo si se cortan tus primeras palabras.
audio-effects-hint-grace = Cuánto tiempo sigue abierto el micro después de que dejas de hablar. Súbelo si se cortan los finales de las palabras.
audio-effects-hint-cleaned = La parte gris es el sonido que se quita.
# Example effects the offscreen preview shows when none are saved.
audio-effects-sample-eq = EQ de auriculares
audio-effects-sample-mic = Limpieza del micro
audio-effects-sample-preset = WH-1000XM5 (AutoEQ)
# Speaker correction: the impulse response file it plays through, and
# Choose File… to pick one.
audio-effects-impulse = Respuesta al impulso
audio-effects-impulse-none = Ninguna aún, el sonido pasa tal cual
audio-effects-choose-file = Elegir archivo…
audio-effects-impulse-title = Elegir una respuesta al impulso
# File dialog filter.
audio-effects-impulse-filter = Respuestas al impulso (.irs, .wav, .flac)
audio-effects-impulse-failed = No se pudo copiar esa respuesta al impulso.
# $file is the impulse response's file name.
audio-effects-impulse-gone = Falta { $file } en la carpeta de datos de Otto, así que el servicio de audio no puede crear este efecto. Vuelve a elegir el archivo.
# A switch and a frequency slider: sound below the frequency is cut.
audio-effects-param-highpass = Cortar graves bajo
audio-effects-param-output-gain = Ganancia de salida
# Importing an EasyEffects output preset into a speaker correction.
audio-effects-import-easyeffects = Importar preajuste de EasyEffects…
audio-effects-easyeffects-title = Importar un preajuste de EasyEffects
# File dialog filter.
audio-effects-easyeffects-filter = Preajustes de EasyEffects (.json)
audio-effects-easyeffects-failed = Ese archivo no es un preajuste de salida de EasyEffects con convolucionador.
# $file is the impulse response the preset names.
audio-effects-easyeffects-find-kernel = La respuesta al impulso del preajuste, { $file }, no está junto a él. Elígela para terminar la importación.
audio-effects-easyeffects-stopped = Importación detenida: el preajuste necesita su respuesta al impulso.
audio-effects-easyeffects-imported = Se importó el preajuste con { $file }.
audio-effects-easyeffects-imported-limiter = Se importó el preajuste con { $file } y se añadió un limitador detrás.
# $imported is one of the two lines above; $skipped lists the preset's
# effects this one doesn't do, from the names below.
audio-effects-easyeffects-skipped = { $imported } Omitido: { $skipped }.
audio-effects-ee-bass-enhancer = potenciador de graves
audio-effects-ee-multiband-compressor = compresor multibanda
audio-effects-ee-stereo-tools = herramientas estéreo
audio-effects-ee-limiter = limitador
audio-effects-ee-filter = filtro

audio-pane-mixer = Mezclador
audio-pane-status = Estado
audio-sidebar-advanced = Avanzado
audio-status-line-on = Servicio de audio activo
audio-status-line-off = Servicio de audio apagado
audio-status-short-device-missing = { $device } no está conectado
audio-status-short-no-output = { $app } no tiene salida
audio-status-short-dropouts = Cortes en { $device }
audio-status-short-clipping = { $name } satura
audio-status-line-more = { $first } +{ $count }
audio-kind-hdmi = HDMI
audio-kind-virtual = Virtual
audio-mixer-title = Mezclador
audio-mixer-intro = Dónde suena el audio, a qué volumen y qué apps lo usan.
audio-mixer-service-down = Las reglas de apps y bajar el volumen en llamadas solo funcionan mientras el servicio de audio está en marcha.
audio-mixer-outputs = Salidas
audio-mixer-apps = Apps reproduciendo
audio-mixer-inputs = Entradas
audio-mixer-calls-heading = Durante las llamadas
audio-mixer-no-tuning = Sin ajuste
audio-mixer-tuning-off = { $name } (desactivado)
audio-mixer-used-by = Usada por { $apps }
audio-mixer-not-used = Ninguna app graba desde aquí
audio-mixer-no-outputs = No hay salidas
audio-mixer-no-inputs = No hay entradas
audio-mixer-nothing-playing = No suena nada ahora mismo.
audio-mixer-follow-default = Seguir la predeterminada
audio-mixer-default-output = Predeterminada ({ $name })
audio-mixer-always-here = Reproducir siempre { $app } aquí
audio-mixer-calls-lower = Cuando una app usa el micrófono, bajar las demás apps al
audio-status-title = Estado
audio-effects-not-in-use = Sin usar
audio-devices-details = Perfil, códec y puertos
audio-devices-sound = Sonido
audio-devices-sound-intro = Cómo suena esta salida, para cada app que reproduce en ella.
audio-devices-tuning = Ajuste
audio-devices-compare = Comparar
audio-devices-loudness = Sonoridad
audio-devices-protect = Evitar la saturación
audio-devices-tuning-none = Ninguno
audio-devices-tuning-edit = Editar…
audio-devices-tuning-new = Nuevo ecualizador
audio-devices-tuning-new-name = EQ de { $device }
audio-devices-compare-off = Sin ajuste
audio-devices-compare-on = Ajustado
audio-devices-bt-title = Mejor sonido o micrófono
audio-devices-bt-about = Por Bluetooth, los auriculares dan su mejor sonido solo con el micrófono apagado. El perfil de manos libres enciende el micrófono, pero el sonido baja a calidad de llamada.
audio-devices-bt-best = Mejor sonido
audio-devices-bt-headset = Manos libres con micrófono
audio-devices-bt-switch = Cambiar a manos libres cuando una llamada necesite el micrófono, y volver después
audio-status-intro = Lo que necesita tu atención, y adónde va el sonido ahora.
audio-status-worth-a-look = Merece un vistazo
audio-status-nothing = Nada necesita tu atención.
audio-status-playing = Sonando ahora
audio-status-facts = Datos
audio-status-service-off = El servicio de audio está apagado, así que las reglas, los efectos y los enlaces guardados no se mantienen.
audio-status-rule-missing = { $app } debe sonar en { $device }, que no está conectado.
audio-status-stream-missing = { $app } se envió a un dispositivo que no está conectado.
audio-status-dropouts =
    { $count ->
        [one] 1 corte en { $device } en los últimos 10 minutos.
       *[other] { $count } cortes en { $device } en los últimos 10 minutos.
    }
audio-status-raise-buffer = Usar { $frames } muestras
audio-status-boost = { $name } sube hasta { $db } dB, así que las partes fuertes pueden saturar.
audio-status-lower-preamp = Bajar el preamplificador { $db } dB
audio-status-not-playing-anywhere = Aún sin enlazar
audio-status-fact-dropouts = Cortes, últimos 10 minutos
audio-status-dropouts-count = { $count }
audio-status-fact-delay = Retardo
audio-status-delay = { $ms } ms ({ $frames } muestras a { $rate })
audio-status-fact-service = Servicio de audio
audio-status-service-is-on = En marcha
audio-status-service-is-off = Apagado
audio-status-fact-airplay = AirPlay
audio-status-airplay-off = Desactivado
audio-status-airplay-no-module = Activado, pero el módulo AirPlay de PipeWire no está instalado
audio-status-airplay-no-avahi = Activado, pero Avahi no está en marcha
audio-status-airplay-found =
    { $count ->
        [0] Activado, buscando altavoces
        [one] Activado, 1 altavoz encontrado
       *[other] Activado, { $count } altavoces encontrados
    }
audio-virtual-recording-mix = Mezcla para grabar
audio-virtual-recording-mix-add = Mezcla para grabar
audio-virtual-hears-none = Aún no oye nada. Las apps aparecen aquí mientras suenan.
audio-engine-low-latency = Baja latencia


## Sleep, hibernate, restart and shut down

settings-sleep = Modo de reposo
settings-sleep-detail = Para la inactividad, la tapa, el botón de encendido y la opción Reposo de los menús
settings-sleep-detail-hibernate = Para la inactividad, la tapa, el botón de encendido y la opción Reposo de los menús. Hiberna tras { $duration } en reposo
settings-sleep-detail-hibernate-unknown = Para la inactividad, la tapa, el botón de encendido y la opción Reposo de los menús. Hiberna tras un rato en reposo, según el sistema
settings-sleep-detail-no-hibernate = Este ordenador no puede hibernar, así que se suspende
settings-group-plugged-in = Enchufado
settings-group-on-battery = Con batería
settings-group-sleep = Reposo
settings-screen-off-after = Apagar la pantalla tras
settings-sleep-after = Reposo tras
settings-hibernate-after = Hibernar tras
settings-choice-sleep-suspend = Suspender
settings-choice-sleep-suspend-then-hibernate = Suspender y luego hibernar
settings-choice-sleep-hibernate = Hibernar
bar-otto-sleep = Reposo
bar-otto-hibernate = Hibernar
bar-otto-restart = Reiniciar…
bar-otto-shut-down = Apagar…
bar-restart-title = ¿Reiniciar ahora?
bar-restart-body = Lo que no hayas guardado en tus apps se perderá.
bar-restart-grant = Reiniciar
bar-shutdown-title = ¿Apagar ahora?
bar-shutdown-body = Lo que no hayas guardado en tus apps se perderá.
bar-shutdown-grant = Apagar
schema-power-management-sleep-label = Modo de reposo
schema-power-management-sleep-description = Cómo entra en reposo el ordenador: en inactividad, al cerrar la tapa, con el botón de encendido y con los botones de reposo. Con Cmd pulsado en un botón de reposo, hiberna, o suspende si aquí está Hibernar.
schema-power-management-hibernate-delay-label = Hibernar tras
schema-power-management-hibernate-delay-description = Cuánto tiempo pasa el equipo en reposo antes de hibernar, cuando el Modo de reposo es Suspender y luego hibernar.
schema-power-management-ac-lock-label = Bloquear tras
schema-power-management-ac-lock-description = Segundos sin actividad antes de bloquear la sesión, conectado a la corriente. 0 no bloquea nunca.
schema-power-management-ac-screen-off-label = Apagar las pantallas tras
schema-power-management-ac-screen-off-description = Segundos sin actividad antes de apagar las pantallas, conectado a la corriente. 0 nunca.
schema-power-management-ac-sleep-label = Reposo tras
schema-power-management-ac-sleep-description = Segundos sin actividad antes de que el equipo entre en reposo, conectado a la corriente, según el Modo de reposo. 0 nunca.
schema-power-management-battery-lock-label = Bloquear tras
schema-power-management-battery-lock-description = Segundos sin actividad antes de bloquear la sesión, con batería. 0 no bloquea nunca.
schema-power-management-battery-screen-off-label = Apagar las pantallas tras
schema-power-management-battery-screen-off-description = Segundos sin actividad antes de apagar las pantallas, con batería. 0 nunca.
schema-power-management-battery-sleep-label = Reposo tras
schema-power-management-battery-sleep-description = Segundos sin actividad antes de que el equipo entre en reposo, con batería, según el Modo de reposo. 0 nunca.
greeter-power-hibernate-denied = No se permite hibernar
greeter-power-hibernate-failed = No se pudo hibernar
lock-power-hibernate-denied = No se permite hibernar
lock-power-hibernate-failed = No se pudo hibernar: { $error }
