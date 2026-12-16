# Otto — Polish
#
# Mirrors en-GB.ftl, the source catalogue: every key from en-GB must appear
# here, in the same order.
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

common-open = Otwórz
common-save = Zapisz
common-cancel = Anuluj
common-add = Dodaj
common-remove = Usuń
common-quit = Zakończ
common-cut = Wytnij
common-copy = Kopiuj
common-paste = Wklej
common-rename = Zmień nazwę
common-delete = Usuń
common-replace = Zastąp
common-move = Przenieś


## Dock
##
## The dock's context menus. "Dock" is a product noun and stays untranslated.
## A tick prefixes the label when the setting is on; it is part of the string
## so the tick and the text can be reordered together if a language needs it.

dock-auto-hide = Autoukrywanie
dock-auto-hide-on = ✓ Autoukrywanie
dock-magnification = Powiększenie
dock-magnification-on = ✓ Powiększenie
dock-position-bottom = Na dole
dock-position-bottom-on = ✓ Na dole
dock-position-left = Po lewej
dock-position-left-on = ✓ Po lewej
dock-position-right = Po prawej
dock-position-right-on = ✓ Po prawej

# Shown on an app's icon when the app is not running.
dock-open = Otwórz
# Pins an application to the dock so it stays after it quits.
dock-keep-in-dock = Zachowaj w Docku
dock-keep-in-dock-on = ✓ Zachowaj w Docku
dock-quit = Zakończ


## Settings — pane names
##
## The sidebar of the settings application. These are short by necessity: the
## sidebar does not grow to fit them.

settings-pane-general = Ogólne
settings-pane-appearance = Wygląd
settings-pane-displays = Ekrany
settings-pane-dock = Dock
settings-pane-top-bar = Górny pasek
settings-pane-tiling = Kafelki
settings-pane-keyboard = Klawiatura
settings-pane-pointing = Gładzik i mysz
settings-pane-sound = Dźwięk
settings-pane-power = Zasilanie
settings-pane-lock-and-login = Blokada i logowanie
settings-pane-search = Wyszukiwanie
settings-pane-agents = Agenci
settings-pane-about = Informacje
settings-sidebar-search = Szukaj
settings-sidebar-search-none = Żadne ustawienie nie pasuje do „{ $query }”
settings-group-about-machine = Ten komputer
settings-about-version-line = Wersja { $version }
settings-about-computer-name = Nazwa komputera
settings-about-os = System operacyjny
settings-about-kernel = Jądro
settings-about-processor = Procesor
settings-about-memory = Pamięć
settings-about-memory-gb = { $size } GB


## Settings — General

settings-group-appearance = Wygląd
settings-colour-scheme = Schemat kolorów
settings-accent-colour = Kolor akcentu
settings-rounded-corners = Zaokrąglone rogi
settings-frosting = Efekt szronu
settings-frosting-detail = Półprzezroczysty, rozmyty materiał za dokiem, paskiem i panelami pulpitu
settings-window-controls = Przyciski okna
settings-maximize-button = Przycisk maksymalizacji
settings-maximize-button-detail = Pokazuje kropkę powiększania; dwukrotne kliknięcie paska tytułu i tak maksymalizuje
settings-font = Czcionka systemowa
settings-gtk-theme = Motyw GTK

settings-group-desktop = Pulpit
settings-background-colour = Kolor tła
settings-background-image = Obraz tła
settings-background-image-detail = Wybierany w oknie wyboru plików portalu pulpitu
settings-background-layout = Dopasowanie
settings-background-zoom = Powiększenie
settings-background-position-x = Pozycja w poziomie
settings-background-position-y = Pozycja w pionie
settings-background-position-detail = Albo kliknij część obrazu, która ma pozostać widoczna
settings-desktop-widget = Widżet tła
settings-desktop-widget-needs-ewwii = Wymaga ewwii, który nie jest zainstalowany
# { $folder } is a path such as ~/.config/otto/widgets/ewwii.
settings-desktop-widget-detail = Rysowane przez ewwii. Własne widżety dodasz w { $folder }
# Stands in for the wallpaper thumbnail when the file cannot be decoded.
settings-background-image-unavailable = Nie można wyświetlić
settings-show-desk = Pokazuj pliki na pulpicie
settings-show-desk-detail = Pliki z folderu Pulpit, za oknami

settings-group-desk = Pulpit
settings-group-side-canvas = Boczne płótno
settings-canvas-show-in-expose = Pokaż w Exposé
settings-canvas-show-in-expose-detail = Boczne płótno zostaje po prawej stronie Exposé. Gdy wyłączone, znika, dopóki Exposé jest otwarte
settings-desk-folder = Folder
settings-desk-folder-default = Twój folder Pulpit
settings-desk-choose-folder-title = Wybierz folder dla pulpitu
settings-desk-layout = Rozmiar i położenie
settings-desk-layout-edit = Edytuj…
settings-desk-layout-reset = Resetuj
settings-desk-layout-fill = Wypełnia ekran. Edytuj pokazuje uchwyty na pulpicie do przeciągania
settings-desk-layout-placed = Ustawiony ręcznie. Resetuj przywraca wypełnienie ekranu
settings-desk-icon-size = Rozmiar ikon
settings-desk-arrange = Układ
settings-desk-arrange-grid = Siatka posortowana
# Icons stay where they are dragged, snapped to the grid.
settings-desk-arrange-free = Swobodny
settings-desk-arrange-detail = Siatka posortowana trzyma ikony w kolejności. Swobodny zostawia każdą tam, gdzie ją upuścisz, przyciągniętą do siatki
settings-desk-overflow = Gdy ikony się nie mieszczą
settings-desk-overflow-scroll = Przewijaj
settings-desk-overflow-stack = Pokaż w nakładce
settings-desk-overflow-detail = Przewijaj przesuwa siatkę. Pokaż w nakładce zostawia resztę w ostatnim polu i otwiera ją nad oknami

settings-group-pointer-and-icons = Wskaźnik i ikony
settings-cursor-theme = Motyw kursora
settings-cursor-size = Rozmiar kursora
settings-icon-theme = Motyw ikon

settings-group-app-menu = Menu aplikacji
settings-show-app-menu = Pokazuj menu aplikacji
settings-show-app-menu-detail = Obok nazwy aktywnej aplikacji. Aplikacje otwarte, gdy to jest wyłączone, zachowują menu we własnym oknie

settings-group-clock = Zegar
settings-show-clock = Pokazuj datę i godzinę
settings-show-clock-detail = Na prawym końcu górnego paska
settings-clock-format = Format
settings-clock-format-detail = Działa też dowolny format strftime, jako clock_format w sekcji [topbar] pliku konfiguracji
settings-clock-format-automatic = { $preview } (domyślny dla języka)

settings-group-window-switcher = Przełącznik okien
settings-follow-cursor = Pokazuj na ekranie ze wskaźnikiem

settings-group-language = Język
settings-display-language = Język interfejsu

settings-group-configuration = Konfiguracja
settings-configuration-file = Plik konfiguracyjny
# Shown in place of the file's path when the compositor does not answer.
settings-configuration-file-unknown = nieznana — kompozytor nie odpowiada


## Settings — Displays

settings-display-active = Aktywny
settings-display-active-detail = Nieaktywny ekran zachowuje swoje miejsce w układzie
settings-display-primary = Ustaw jako główny
settings-display-primary-detail = Dock i pasek znajdują się na głównym ekranie
settings-display-x-position = Pozycja X
settings-display-y-position = Pozycja Y
settings-display-x-position-detail = Lewy górny róg w układzie współrzędnych pulpitu
settings-display-width = Szerokość
settings-display-width-detail = Piksele. Wyjście bez ekranu może mieć dowolny rozmiar
settings-display-height = Wysokość
settings-display-refresh = Częstotliwość odświeżania
settings-display-refresh-detail = Herce — jak często strumień otrzymuje klatkę
settings-display-resolution = Rozdzielczość
settings-display-scale = Skalowanie ekranu
settings-display-scale-detail = Zacznie obowiązywać po następnym zalogowaniu. Pulpit nie dostosowuje się na bieżąco
settings-display-subpixel = Tekst subpikselowy
settings-display-subpixel-detail = Wyostrza tekst na ekranach LCD. Jeśli litery mają kolorowe krawędzie, spróbuj BGR. Zacznie obowiązywać po następnym zalogowaniu
settings-display-subpixel-vrgb = RGB pionowo
settings-display-subpixel-vbgr = BGR pionowo
settings-display-subpixel-off = Wyłączone
settings-renderer = Silnik renderowania
settings-renderer-detail = Dotyczy sesji uruchamianej z ekranu logowania. Sesje w oknie zawsze używają OpenGL. Zacznie obowiązywać po następnym zalogowaniu.
settings-renderer-no-vulkan-detail = Vulkan nie jest tu dostępny, więc Otto rysuje przy użyciu OpenGL.
settings-renderer-windowed-detail = Sesje w oknie zawsze używają OpenGL. Można to zmienić w sesji uruchomionej z ekranu logowania.

# Shown when the compositor reports no outputs at all.
settings-display-none = Brak ekranów
settings-display-none-detail = Kompozytor nie obsługuje żadnego wyjścia
# Under the display arrangement canvas, explaining what clicking one does.
settings-arrangement-hint = Kliknij ekran, aby zmienić jego ustawienia poniżej

settings-virtual-displays = Ekrany wirtualne
# $count is how many headless outputs exist. These are streamed to other
# machines rather than shown on a panel.
settings-virtual-displays-detail =
    { $count ->
        [one] { $count } wyjście bez ekranu, przesyłane przez PipeWire. Usuń usuwa zaznaczone
        [few] { $count } wyjścia bez ekranu, przesyłane przez PipeWire. Usuń usuwa zaznaczone
        [many] { $count } wyjść bez ekranu, przesyłanych przez PipeWire. Usuń usuwa zaznaczone
       *[other] { $count } wyjścia bez ekranu, przesyłane przez PipeWire. Usuń usuwa zaznaczone
    }
# Pill on a row whose setting the compositor cannot apply until it restarts.
# Kept short: it is drawn inside a badge beside the row's label.
settings-restart-required = Wymaga restartu


## Settings — Dock

settings-dock-size = Rozmiar
settings-dock-position = Pozycja na ekranie
settings-dock-autohide = Ukrywaj automatycznie
settings-dock-magnification = Powiększenie
settings-group-magnification-and-icons = Powiększenie i ikony
settings-dock-magnification-amount = Stopień powiększenia
settings-dock-tint-icons = Zabarwiaj ikony
settings-switcher-colorize-icons = Zabarwiaj przełącznik
settings-dock-icon-tint = Zabarwienie ikon
settings-dock-icon-tint-strength = Siła zabarwienia ikon


## Settings — Tiling

settings-tiling-intro = Kafelkowe biurko wypełnia ekran swoimi oknami, jedno obok drugiego. To są wartości domyślne; każde biurko może zmienić własne odstępy.
settings-tiling-decoration = Dekoracja okien kafelkowych
settings-group-tiling-gaps = Odstępy
settings-tiling-inner-gap = Między oknami
settings-tiling-outer-gap = Wokół okien
settings-tiling-smart-gaps = Bez odstępów przy jednym oknie
settings-group-tiling-keyboard = Klawiatura
settings-tiling-resize-step = Krok zmiany rozmiaru
settings-group-tiling-animation = Animacja
settings-tiling-layout-duration = Zmiana układu
settings-tiling-layout-bounce = Odbicie układu
settings-tiling-mode-duration = Włączanie kafelkowania
settings-tiling-mode-bounce = Odbicie kafelkowania


## Settings — Keyboard

settings-key-repeat-delay = Opóźnienie powtarzania klawiszy
settings-key-repeat-rate = Szybkość powtarzania klawiszy
settings-press-and-hold-accents = Akcenty po przytrzymaniu
settings-group-input-source = Źródło wprowadzania
settings-xkb-layout-nth = Układ { $n }
settings-xkb-layout-default = Domyślny systemowy
settings-xkb-layout-remove = Usuń ten układ
settings-xkb-layouts = Układy
settings-xkb-layouts-detail = Maksymalnie cztery, w kolejności. Sesja zaczyna się od pierwszego.
settings-xkb-variant = Wariant
settings-xkb-variant-standard = Standardowy
settings-xkb-switch = Przełączanie układów klawiszami
settings-xkb-switch-detail = Klawisze, które przełączają na następny układ.
settings-xkb-switch-none = Brak
settings-xkb-show-in-bar = Pokaż na pasku
settings-xkb-options = Opcje
settings-group-shortcuts = Skróty
# Names of keys in a shortcut, shown after the modifier symbols.
key-name-ctrl = Ctrl
key-name-alt = Alt
key-name-shift = Shift
key-name-super = Super
key-name-return = Enter
key-name-tab = Tab
key-name-page-up = Page Up
key-name-page-down = Page Down
key-name-backspace = Backspace
key-name-delete = Delete
key-name-home = Home
key-name-end = End
key-name-space = Spacja
key-name-escape = Esc
key-name-brightness-up = Jaśniej
key-name-brightness-down = Ciemniej
key-name-volume-up = Głośniej
key-name-volume-down = Ciszej
key-name-mute = Wycisz
key-name-mic-mute = Wycisz mikrofon
key-name-play = Odtwórz
key-name-pause = Pauza
key-name-next-track = Następny utwór
key-name-previous-track = Poprzedni utwór
key-name-stop = Stop
# The shortcuts table in the Keyboard pane and its New Shortcut sheet.
settings-shortcuts-title = Skróty klawiszowe
settings-shortcuts-done = Gotowe
settings-shortcuts-row = Skróty klawiszowe
settings-shortcuts-row-detail = Klawisze, które uruchamiają aplikacje, przesuwają okna i nie tylko.
settings-shortcuts-customise = Dostosuj…
settings-shortcuts-search = Szukaj skrótów
# Above the shortcuts table: how a shortcut is changed.
# Where a shortcut has no keys. Lower case: it reads as a value.
settings-shortcuts-unset = brak
settings-shortcuts-listening = Naciśnij klawisze…
settings-shortcuts-none = Nie ma jeszcze skrótów
settings-shortcuts-no-match = Nic nie pasuje do wyszukiwania
settings-shortcuts-restore = Przywróć domyślne
# $keys is a combination drawn as symbols, $action the label of the
# shortcut that has it now.
settings-shortcuts-conflict = { $keys } ma już „{ $action }”.
settings-shortcuts-replace = Zastąp
settings-shortcuts-name = Nazwa
settings-shortcuts-kind-run = Uruchom polecenie
settings-shortcuts-kind-open = Otwórz aplikację
settings-shortcuts-kind-action = Akcja Otto
settings-shortcuts-command = Polecenie
settings-shortcuts-app = Aplikacja
settings-shortcuts-record = Nagraj
settings-shortcuts-add-line = Dodaj
settings-shortcuts-edit = Edytuj…
settings-shortcuts-choose-action = Wybierz akcję…
settings-shortcuts-draft-conflict = { $keys } jest używany przez „{ $action }”. Ten skrót go przejmie.
# browser, terminal, files and firefox.desktop are literal values: keep them.
# The groups the shortcuts table lists actions under.
settings-shortcuts-group-launch = Uruchamianie
settings-shortcuts-group-windows = Okna
settings-shortcuts-group-tiling = Kafelkowanie
settings-shortcuts-group-apps = Aplikacje
settings-shortcuts-group-workspaces = Obszary robocze i Exposé
settings-shortcuts-group-capture = Przechwytywanie i głos
settings-shortcuts-group-media = Multimedia i jasność
settings-shortcuts-group-system = System
settings-shortcuts-group-custom = Własne
# What each shortcut does, as the shortcuts table lists it.
settings-shortcut-canvas-toggle = Pokaż lub ukryj panel boczny
settings-shortcut-close-window = Zamknij okno
settings-shortcut-maximize-window = Zmaksymalizuj okno
settings-shortcut-tile-left = Przyciągnij okno do lewej
settings-shortcut-tile-right = Przyciągnij okno do prawej
settings-shortcut-tiling-toggle = Włącz lub wyłącz kafelki
settings-shortcut-focus-left = Przejdź do kafelka po lewej
settings-shortcut-focus-right = Przejdź do kafelka po prawej
settings-shortcut-focus-up = Przejdź do kafelka powyżej
settings-shortcut-focus-down = Przejdź do kafelka poniżej
settings-shortcut-move-left = Przesuń okno w lewo
settings-shortcut-move-right = Przesuń okno w prawo
settings-shortcut-move-up = Przesuń okno w górę
settings-shortcut-move-down = Przesuń okno w dół
settings-shortcut-split-horizontal = Podziel następne okno obok siebie
settings-shortcut-split-vertical = Podziel następne okno jedno nad drugim
settings-shortcut-grow-width = Poszerz kafelek
settings-shortcut-shrink-width = Zwęź kafelek
settings-shortcut-grow-height = Wydłuż kafelek
settings-shortcut-shrink-height = Skróć kafelek
settings-shortcut-equalize = Wyrównaj rozmiar kafelków
settings-shortcut-floating-toggle = Unieś okno lub ułóż w kafelkach
settings-shortcut-focus-mode-toggle = Przełącz między oknami pływającymi a kafelkami
settings-shortcut-focus-mode-toggle-detail = Przenosi klawiaturę między oknami pływającymi a ułożonymi w kafelki
settings-shortcut-next-app = Następna aplikacja
settings-shortcut-previous-app = Poprzednia aplikacja
settings-shortcut-next-window = Następne okno tej aplikacji
settings-shortcut-quit-app = Zamknij aplikację w przełączniku
settings-shortcut-quit-app-detail = Zamyka aplikację podświetloną w przełączniku aplikacji
settings-shortcut-show-all = Pokaż wszystkie okna
settings-shortcut-show-desktop = Pokaż pulpit
settings-shortcut-brightness-up = Jaśniej
settings-shortcut-brightness-down = Ciemniej
settings-shortcut-volume-up = Głośniej
settings-shortcut-volume-down = Ciszej
settings-shortcut-mute = Wycisz
settings-shortcut-play-pause = Odtwórz lub wstrzymaj
settings-shortcut-next-track = Następny utwór
settings-shortcut-previous-track = Poprzedni utwór
settings-shortcut-stop = Zatrzymaj odtwarzanie
settings-shortcut-quit = Zakończ Otto
settings-shortcut-lock = Zablokuj ekran
settings-shortcut-scale-up = Powiększ wszystko
settings-shortcut-scale-down = Pomniejsz wszystko
settings-shortcut-rotate = Obróć ekran
settings-shortcut-decorations = Zmień, kto rysuje paski tytułu
settings-shortcut-decorations-detail = Przełącza każde okno między własnym paskiem tytułu a paskiem rysowanym przez Otto
settings-shortcut-scene-snapshot = Zapisz migawkę sceny
settings-shortcut-skp-snapshot = Zapisz migawkę renderowania
settings-shortcut-launcher = Otwórz program startowy
settings-shortcut-find-window = Znajdź okno
settings-shortcut-emoji = Wybór emoji
settings-shortcut-stash-add = Dodaj zaznaczenie do Stash
settings-shortcut-stash-region = Dodaj obszar ekranu do Stash
settings-shortcut-stash-send = Wyślij Stash do Ask
settings-shortcut-stash-cancel = Wyczyść Stash
settings-shortcut-dictate = Dyktuj
settings-shortcut-dictate-ask = Zapytaj głosem
settings-shortcut-open-terminal = Otwórz terminal
settings-shortcut-open-browser = Otwórz przeglądarkę
settings-shortcut-open-files = Otwórz Pliki
# A command or app with no label of its own. $command and $app are
# literal, as the config writes them.
settings-shortcut-run = Uruchom { $command }
settings-shortcut-open = Otwórz { $app }
# $number counts from 1.
settings-shortcut-workspace = Przejdź do obszaru roboczego { $number }
settings-shortcut-screen = Wskaźnik na ekran { $number }


## Settings — Trackpad & Mouse

settings-group-trackpad = Gładzik
settings-tap-to-click = Stuknięcie jako kliknięcie
settings-tap-and-drag = Stuknięcie i przeciąganie
settings-drag-lock = Blokada przeciągania
settings-click-method = Metoda klikania
settings-ignore-while-typing = Ignoruj podczas pisania
settings-natural-scrolling = Naturalne przewijanie
settings-left-handed = Dla leworęcznych
settings-middle-click-emulation = Emulacja środkowego przycisku
settings-group-pointer = Wskaźnik
settings-tracking-speed = Szybkość śledzenia
settings-pointer-acceleration = Przyspieszenie
settings-scrolling-speed = Szybkość przewijania


## Settings — Sound

settings-interface-sounds = Dźwięki interfejsu
settings-sound-theme = Motyw dźwiękowy
settings-group-sound-output = Urządzenia wyjściowe
settings-group-sound-input = Urządzenia wejściowe
settings-sound-output-device = Urządzenie wyjściowe
settings-sound-input-device = Urządzenie wejściowe
settings-sound-volume = Głośność
settings-sound-mute = Wycisz
settings-sound-no-outputs = Brak urządzeń wyjściowych
settings-sound-no-inputs = Brak urządzeń wejściowych
settings-sound-unavailable = Żaden serwer dźwięku nie odpowiada. Dźwięk wymaga PipeWire z pipewire-pulse lub PulseAudio oraz pactl.
settings-sound-show = Pokaż
settings-sound-view-playback = Odtwarzanie
settings-sound-view-recording = Nagrywanie
settings-sound-view-configuration = Konfiguracja
settings-sound-port = Port
settings-sound-unplugged = odłączony
settings-sound-default = Użyj jako domyślnego
settings-sound-profile = Profil
settings-sound-no-playback = Żadna aplikacja nie odtwarza dźwięku
settings-sound-no-recording = Żadna aplikacja nie nagrywa dźwięku
settings-sound-no-cards = Brak kart dźwiękowych


## Settings — Power

settings-manage-lid-switch = Obsługuj przełącznik pokrywy
settings-manage-lid-switch-detail = Otto usypia komputer po zamknięciu pokrywy zamiast logind
settings-on-lid-close = Po zamknięciu pokrywy
settings-on-lid-close-detail = Usypia zgodnie z Trybem uśpienia. Nie zasypia przy ekranie zewnętrznym lub połączeniu zdalnym
settings-on-power-button = Przycisk zasilania


## Settings — Lock & Login

settings-group-lock = Blokada
settings-lock-after = Blokuj po
settings-lock-screen = Ekran blokady
settings-lock-screen-detail = Zacznie obowiązywać przy następnym zablokowaniu ekranu
settings-lock-screen-arguments = Parametry ekranu blokady
settings-lock-on-suspend = Blokuj przy uśpieniu
settings-group-login = Logowanie
settings-greeter = Ekran logowania
settings-greeter-detail = Zacznie obowiązywać po następnym zalogowaniu
settings-greeter-arguments = Parametry ekranu logowania
settings-group-start-at-login = Uruchamiaj po zalogowaniu
settings-startup-bar = Górny pasek
settings-startup-bar-detail = Pasek u góry ekranu
settings-startup-islands = Dynamiczna wyspa
settings-startup-islands-detail = Powiadomienia, aktywności i okna systemowe
settings-startup-dictate = Dyktowanie
settings-startup-dictate-detail = Mowa na tekst w dowolnym polu tekstowym
settings-startup-stash = Schowek
settings-startup-stash-detail = Karta zbierająca to, o co chcesz zapytać w Zapytaj
settings-startup-canvas = Panel agentów
settings-startup-canvas-detail = Boczne płótno wysuwane przesunięciem od prawej krawędzi
settings-startup-add = Dodaj polecenie
settings-startup-add-detail = Wpisz polecenie i naciśnij Enter. Działa od następnego logowania
settings-startup-choose-title = Wybierz aplikację lub program
settings-startup-filter-apps = Aplikacje
settings-startup-filter-all = Wszystkie pliki
settings-startup-xdg-detail = Wpisy w ~/.config/autostart i /etc/xdg/autostart. Działa od następnego logowania
settings-startup-apps = Aplikacje startowe
settings-startup-apps-otto = Tylko Otto
settings-startup-apps-xdg = Otto + XDG
settings-startup-list = Aplikacje uruchamiane po zalogowaniu
settings-startup-menu-app = Aplikacja lub program…
settings-startup-menu-command = Polecenie…
settings-startup-open-config = Otwórz plik konfiguracji
settings-lock-never = Nigdy
settings-value-on = Włączone
settings-value-off = Wyłączone
settings-value-empty = Brak
settings-locked-by-admin = Ustawione przez administratora
settings-saved-for-everyone = Zapisywane dla wszystkich na tym komputerze, po podaniu hasła administratora
settings-overrides-system = Zastępuje ustawienie systemowe: { $value }
settings-use-system-setting = Przywróć
settings-system-wide-row = Dla wszystkich na tym komputerze
settings-system-wide-detail = Ustaw je jako początkowe dla każdego użytkownika
settings-system-wide-button = Zapisz dla całego systemu…
settings-system-wide-title = Zapisz ustawienia { $pane } dla wszystkich
settings-system-wide-body = Wszyscy na tym komputerze zaczynają od tych ustawień. Mogą je zmienić dla siebie, chyba że je zablokujesz.
settings-system-wide-lock = Nie pozwalaj innym użytkownikom ich zmieniać
settings-system-wide-save = Zapisz dla wszystkich
settings-system-wide-waiting = Oczekiwanie na hasło administratora…
settings-system-wide-cancelled = Nic nie zostało zapisane.
settings-login-background-failed = Nie udało się zmienić tła ekranu logowania
settings-login-background-not-image = To nie jest obraz PNG, JPEG ani WebP
settings-login-background-too-large = Większy niż 20 MB
settings-images-filter = Obrazy
# The auto-lock interval pop-up.
settings-interval-minutes =
    { $count ->
        [one] { $count } minuta
        [few] { $count } minuty
        [many] { $count } minut
       *[other] { $count } minuty
    }
settings-interval-hours =
    { $count ->
        [one] { $count } godzina
        [few] { $count } godziny
        [many] { $count } godzin
       *[other] { $count } godziny
    }
settings-interval-seconds =
    { $count ->
        [one] { $count } sekunda
        [few] { $count } sekundy
        [many] { $count } sekund
       *[other] { $count } sekundy
    }


## Settings — Search
##
## The file index Files searches, which LocalSearch keeps. These rows show
## what it is doing and change what it looks at, through the [search] section
## of Otto's configuration.

settings-search-intro = Pliki przeszukują indeks twoich plików, który LocalSearch aktualizuje w tle.
# The row showing what the indexer is doing.
settings-search-index = Indeks plików
settings-search-checking = Sprawdzanie…
# $files is already written with its digits grouped, such as 48,210.
settings-search-idle = Aktualny · plików: { $files }
settings-search-idle-uncounted = Aktualny
# $percent is how far through the indexer is, 0 to 99.
settings-search-indexing = Indeksowanie… { $percent }%
# $minutes is the indexer's own estimate, rounded up.
settings-search-indexing-minutes = Indeksowanie… { $percent }% · zostało około { $minutes } min
settings-search-indexing-hours = Indeksowanie… { $percent }% · zostało około { $hours } godz.
settings-search-paused = Wstrzymany
settings-search-paused-detail = Indeksator wstrzymuje się przy słabej baterii lub małej ilości miejsca na dysku, a także gdy poprosi o to aplikacja. Potem wznawia pracę sam.
# Under a Start button. A search starts the indexer by itself too.
settings-search-stopped = Nie działa. Uruchomi go wyszukiwanie albo możesz uruchomić go teraz.
settings-search-start = Uruchom
settings-search-missing = Nie zainstalowano
# localsearch is the package name; keep it as is.
settings-search-missing-detail = Wyszukiwanie plików wymaga pakietu localsearch. Zainstaluj go i otwórz tę stronę ponownie.
# What goes between groups of three digits in a count: 48,210. Written as
# a string so a space survives.
settings-search-digit-separator = { "\u00A0" }
# The heading over the folders, switches and Re-index.
settings-search-looks-in = Co jest indeksowane
settings-search-folders = Foldery
# The home folder, in the list of folders the index looks in.
settings-search-folder-home = Katalog domowy
settings-search-folders-none = Brak
# The row under the folders, whose button opens a folder picker.
settings-search-add-folder = Dodaj folder
settings-search-choose = Wybierz…
settings-search-add-folder-detail = Wyszukiwanie przegląda każdy folder i wszystko, co w nim jest
# $folder is the folder just chosen, named as the list names it.
settings-search-folder-duplicate = { $folder } jest już na liście
# $folder is the folder just chosen; $parent is the listed folder it is in,
# such as Home.
settings-search-folder-covered = { $folder } jest już przeszukiwany jako część { $parent }
# Under Folders when the list is empty.
settings-search-folders-empty = Nic nie jest indeksowane, więc wyszukiwanie nie znajdzie żadnych plików
# The title of the folder picker.
settings-search-choose-folder-title = Wybierz folder do przeszukiwania
settings-search-picker-failed = Nie udało się otworzyć wyboru folderu
# Leaves out folders that hold a .git folder, which is to say code.
settings-search-skip-repos = Pomijaj repozytoria kodu
settings-search-skip-repos-detail = Pomija każdy folder, w którym jest folder .git
settings-search-removable = Przeszukuj dyski wymienne
settings-search-removable-detail = Indeksuje pendrive’y i inne dyski, gdy są podłączone
settings-search-reindex = Zaindeksuj ponownie katalog domowy
# The button on the Re-index Home row.
settings-search-reindex-button = Zaindeksuj ponownie
settings-search-reindex-detail = Gdy wyniki wyglądają na nieaktualne. Wszystko w katalogu domowym zostanie sprawdzone jeszcze raz.
settings-search-reindex-asked = Indeksator sprawdzi ponownie twój katalog domowy. To może chwilę potrwać.
settings-search-reindex-failed = Nie można połączyć się z indeksatorem. Czy działa?


## Settings — Agents
##
## The agents Ask sends requests to, read from agents.toml. Changes wait for
## Apply, which saves the file and restarts the agent service.

settings-agents-intro = Agenci, którym Ask może przekazać prośbę. Uprawnienia decydują, co się dzieje, gdy któryś chce coś zrobić, a jego folder to wszystko, co może odczytać.
settings-agents-default = Domyślny agent
settings-agents-default-detail = Do kogo trafia prośba, gdy nie wybierzesz agenta
settings-agents-backend = Sesje działają w
settings-agents-backend-auto-herdr = W herdr, bo jest zainstalowany
settings-agents-backend-auto-acp = W Otto, bo herdr nie jest zainstalowany
settings-agents-backend-herdr-detail = Każdy agent we własnym terminalu. Tylko Claude Code, pi i opencode
settings-agents-backend-acp-detail = Otto sam uruchamia każdego agenta
settings-agents-backend-auto = Automatycznie
settings-agents-backend-herdr = herdr
settings-agents-backend-acp = Otto
# The row holding the Revert and Apply buttons.
settings-agents-changes = Zmiany
settings-agents-revert = Przywróć
settings-agents-apply = Zastosuj
settings-agents-saved = Wszystko jest zapisane
settings-agents-unsaved = Jeszcze nie zapisano. Zastosuj zapisuje agents.toml i ponownie uruchamia usługę agentów.
# $error is the reason, as the system gives it.
settings-agents-failed = Nie udało się zapisać: { $error }
# The otto-agents service, which runs the agents; the row shows whether it is
# up, with Start or Restart.
settings-agents-service = Usługa agentów
settings-agents-service-checking = Sprawdzanie…
settings-agents-service-running = Działa
settings-agents-service-stopped = Zatrzymana. Ask nie dotrze do żadnego agenta, dopóki się nie uruchomi.
settings-agents-service-failed = Zatrzymana po błędzie. Przyczynę podaje journalctl --user -u otto-agents.
settings-agents-service-missing = Nie zainstalowano
# The system has no systemctl, so the app can't tell whether the service runs.
settings-agents-service-unmanaged = Nie wiadomo: w tym systemie nie ma systemctl
settings-agents-start = Uruchom
settings-agents-restart = Uruchom ponownie
# The row that opens agents.toml. Its path is shown under it.
settings-agents-file = Plik konfiguracji
settings-agents-none = Brak skonfigurowanych agentów
settings-agents-none-detail = Dodaj ich w { $path }. Przewodnik po Ask i agentach pokazuje, jak to zrobić.
# Titles an agent's section. $id is how agents.toml and the agent's sessions
# know it, such as claude.
settings-agent-id = id: { $id }
# The field that replaces that row while the agent is being renamed.
settings-agent-name = Nazwa
settings-agents-rename = Zmień nazwę
# The row under the list of agents, holding its Add button.
settings-agents-add = Nowy agent
# What an agent is called until it is renamed.
settings-agents-new-name = Nowy agent
# The program an agent runs on: Claude Code, Codex, OpenCode and so on.
settings-agent-harness = Program
# A harness Settings doesn't recognise, set up by its command alone.
settings-agent-harness-custom = Własny
settings-agent-command = Polecenie
# Which agent file the agent runs as: who it is and how it answers.
settings-agent-instructions = Instrukcje
# No instructions from Otto: the harness runs as itself, Claude Code as
# Claude Code and so on.
settings-agent-instructions-default = Domyślne
settings-agent-instructions-detail = Pliki agentów są w ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file the agent names, which wasn't found.
settings-agent-instructions-missing = Brak pliku agenta o nazwie { $name }. Umieść go w ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file; Hermes runs it in a profile of that name, which
# Hermes has to make.
settings-agent-instructions-hermes = Hermes potrzebuje do tego profilu: uruchom hermes profile create { $name }
# The row that opens the agent file. Its path is shown under it.
settings-agent-instructions-file = Plik instrukcji
settings-agent-permissions = Uprawnienia
settings-agent-permissions-deny = Zawsze odmawiaj
settings-agent-permissions-ask = Pytaj mnie
settings-agent-permissions-allow = Zawsze zezwalaj
settings-agent-model = Model
settings-agent-folder = Folder
# Under an agent's Folder when none is set. $path is Ask's scratch folder,
# such as ~/.local/state/otto/ask.
settings-agent-folder-unset = Nie ustawiono: sesje zaczynają się w { $path }, folderze tymczasowym
settings-agent-folder-detail = Agent może odczytać wszystko, co w nim jest
# The tint of an agent's cards in Ask. None keeps the plain material.
settings-agent-colour = Kolor
settings-agent-colour-none = Brak
settings-agent-colour-red = Czerwony
settings-agent-colour-orange = Pomarańczowy
settings-agent-colour-amber = Bursztynowy
settings-agent-colour-yellow = Żółty
settings-agent-colour-lime = Limonkowy
settings-agent-colour-green = Zielony
settings-agent-colour-teal = Morski
settings-agent-colour-cyan = Cyjan
settings-agent-colour-blue = Niebieski
settings-agent-colour-indigo = Indygo
settings-agent-colour-violet = Fioletowy
settings-agent-colour-magenta = Magenta


## Settings — choices
##
## The options inside pop-up menus. Each belongs to the setting named in its
## key, so the same English word may need different translations in different
## languages depending on what it modifies.

settings-choice-light = Jasny
settings-choice-dark = Ciemny
settings-choice-controls-left = Po lewej
settings-choice-controls-right = Po prawej
settings-choice-position-bottom = Na dole
settings-choice-position-left = Po lewej
settings-choice-position-right = Po prawej
settings-choice-clickfinger = Klikanie palcami
settings-choice-buttonareas = Klikanie w rogach
settings-choice-accel-flat = Stała prędkość
settings-choice-accel-adaptive = Prędkość zależna od ruchu
settings-choice-lid-auto = Uśpij
settings-choice-lid-disable-internal = Nie usypiaj
settings-choice-power-ignore = Nic nie rób
settings-choice-power-lock = Zablokuj ekran
settings-choice-power-suspend = Uśpij
settings-choice-power-shutdown = Wyłącz komputer
settings-choice-widget-none = Brak
settings-choice-widget-calendar = Kalendarz
# The next two name pages whose text is in English, so they stay as written.
settings-choice-widget-cross-pad = Cross pad
settings-choice-widget-grid-pad = Grid pad
# How a background image fills the screen.
settings-choice-background-fill = Wypełnij ekran
settings-choice-background-fit = Dopasuj do ekranu
settings-choice-background-stretch = Rozciągnij
settings-choice-background-center = Wyśrodkuj
settings-choice-background-tile = Sąsiadująco
settings-choice-background-span = Na wszystkie ekrany
# The automatic option for a theme that follows the system.
settings-choice-auto = Automatycznie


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

files-window-title = Pliki
# The Get Info panel's own window.
files-info-window-title = Informacje


## Files — commands

files-get-info = Zobacz informacje
files-open-with = Otwórz za pomocą…
files-open-with-window-title = Otwórz za pomocą
files-open-with-count =
    { $count ->
        [one] { $count } plik
        [few] { $count } pliki
        [many] { $count } plików
       *[other] { $count } pliku
    }
files-open-with-mixed = Różne rodzaje plików
files-open-with-search = Szukaj aplikacji
files-open-with-default = Domyślna
files-open-with-other-apps = Inne aplikacje
files-open-with-no-match = Brak pasujących aplikacji
files-open-with-always = Zawsze używaj tej aplikacji dla typu „{ $kind }”
files-open-with-not-remembered = Otwarto, ale nie zapisano wyboru: { $error }
files-new-folder = Nowy folder
files-desk-open-in-files = Otwórz w Plikach
# The desk's background menu: how the icons are laid out. Grid keeps them
# sorted; Free leaves each where it was dropped.
files-desk-arrange = Układ
files-desk-arrange-grid = Siatka posortowana
files-desk-arrange-free = Swobodny
# Puts every icon on the desk back in sorted order.
files-desk-clean-up = Uporządkuj
files-desk-edit-done = Gotowe
# The desk's overflow tile: the caption under it, and what a screen reader
# says for it. $count is how many items it holds.
files-desk-overflow-caption = Więcej
files-desk-overflow =
    { $count ->
        [one] Jeszcze 1 element
        [few] Jeszcze { $count } elementy
        [many] Jeszcze { $count } elementów
       *[other] Jeszcze { $count } elementu
    }
files-move-to-trash = Przenieś do kosza
# $count is always two or more; the single-item case uses files-move-to-trash.
files-move-count-to-trash =
    { $count ->
        [one] Przenieś { $count } element do kosza
        [few] Przenieś { $count } elementy do kosza
        [many] Przenieś { $count } elementów do kosza
       *[other] Przenieś { $count } elementu do kosza
    }
files-put-back = Przywróć
files-empty-trash = Opróżnij kosz
files-delete-immediately = Usuń natychmiast
# $count to zawsze dwa lub więcej; pojedynczy element używa files-delete-immediately.
files-delete-count-immediately =
    { $count ->
        [one] Usuń natychmiast { $count } element
        [few] Usuń natychmiast { $count } elementy
        [many] Usuń natychmiast { $count } elementów
       *[other] Usuń natychmiast { $count } elementu
    }


## Files — sidebar and columns

files-places = Miejsca
files-recent = Ostatnio używane
files-home = Dom
files-desktop = Pulpit
files-documents = Dokumenty
files-downloads = Pobrane
files-music = Muzyka
files-pictures = Obrazy
files-videos = Filmy
files-trash = Kosz

# Nagłówki dni listy „Ostatnio używane”, nad plikami zapisanymi w każdym z
# nich.
files-recent-today = Dzisiaj
files-recent-yesterday = Wczoraj
files-recent-this-week = Wcześniej w tym tygodniu
files-recent-this-month = Wcześniej w tym miesiącu
files-recent-earlier = Wcześniej
# Pokazywane, gdy polecenie wymagające folderu — zmiana nazwy, otwarcie,
# przeniesienie do kosza, podgląd — zostanie użyte na liście, za którą nie stoi
# żaden folder: „Ostatnio używane” lub wyniki wyszukiwania.
files-synthetic-no-action = Ta lista nie odpowiada żadnemu folderowi.
files-recent-grid-only = „Ostatnio używane” jest pokazywane jako siatka.
files-recent-not-a-folder = „Ostatnio używane” to lista, nie folder.
files-recent-no-location = „Ostatnio używane” nie ma położenia, do którego można przejść.

# Pasek filtrowania między nagłówkiem a listą i to, co zgłasza.
files-search-placeholder = Filtruj: { $folder }
files-search-scope-folder = Ten folder
files-search-scope-everywhere = Wszędzie
files-search-found =
    { $count ->
        [one] { $count } wynik
        [few] { $count } wyniki
        [many] { $count } wyników
       *[other] { $count } wyniku
    }
files-search-none = Nic nie znaleziono
files-search-no-columns = Wyniki nie mają kolumn do pokazania.
# Pokazywane zamiast liczby wyników, gdy indeksowanie plików w systemie nie
# działa. Wyszukiwanie i „Ostatnio używane” korzystają z niego, więc bez niego
# żadne z nich nie odpowie — a pusta lista czytałaby się jako „nie ma takiego
# pliku”, a nie jako „nic nie mogło poszukać”.
files-search-unavailable = Indeksowanie plików jest wyłączone
files-search-indexing = Indeksowanie wciąż trwa ({ $percent }%), wyniki mogą być niepełne
files-search-indexing-paused = Indeksowanie wstrzymane, wyniki mogą być niepełne

files-preview-dimensions = { $width } × { $height }
files-preview-animation = { $width } × { $height } · { $duration }

files-column-name = Nazwa
files-column-size = Rozmiar
files-column-kind = Rodzaj
files-column-date-modified = Data modyfikacji
# Nagłówek kolumny „Rodzaj” w oknie kosza, gdzie ważniejsze jest, skąd plik
# pochodzi, niż jakiego jest rodzaju.
files-column-original-location = Pierwotne położenie


## Files — kinds
##
## The Kind column. These name what a file is, as a user would say it.

files-kind-folder = Folder
attachments-screen-region = Obszar ekranu
files-add-to-stash = Dodaj do zbioru
files-add-to-sidebar = Dodaj do paska bocznego
files-remove-from-sidebar = Usuń z paska bocznego
files-sidebar-show = Pokaż „{ $place }”
files-sidebar-save-failed = Nie udało się zaktualizować paska bocznego: { $error }
files-kind-image = Obraz
files-kind-movie = Film
files-kind-audio = Dźwięk
files-kind-text = Tekst
files-kind-document = Dokument
files-kind-archive = Archiwum
files-kind-application = Aplikacja


## Files — status
##
## The line under the listing. It reports what just happened; it never
## apologises and never blames.

files-loading = Wczytywanie…
files-empty = Puste
# The idle line: what the folder holds.
files-status-no-items = Brak elementów
files-status-items =
    { $count ->
        [one] { $count } element
        [few] { $count } elementy
        [many] { $count } elementów
       *[other] { $count } elementu
    }
# $items is an already-formatted count from files-status-items.
files-status-items-hidden = { $items }, ukryte: { $hidden }
files-status-selected = Zaznaczono { $count } z { $total }
files-status-opening-preview = Otwieranie podglądu…
files-task-copying = Kopiowanie { $done } z { $total }
files-task-moving = Przenoszenie { $done } z { $total }
# The status bar's fuller line: $name is the file being handled right now.
files-task-progress = { $name } — { $done } z { $total }
files-task-already-running = Jedna operacja naraz — ta jeszcze trwa
files-nothing-to-undo = Nie ma nic do cofnięcia
# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undid = Cofnięto { $label }
files-undo-move = Przeniesienie
files-undo-copy = Kopiowanie
files-undo-link = Utworzenie dowiązania
files-undo-delete = Usunięcie
files-undo-rename = Zmianę nazwy
files-undo-rotate = Obrót
files-undo-flip = Odbicie
files-turn-failed = Nie udało się obrócić „{ $name }”: { $error }
# $name is a file or folder name, already wrapped in quotation marks.
files-renamed-to = Zmieniono nazwę na „{ $name }”
files-new-folder-created = Nowy folder „{ $name }”
files-gone = „{ $name }” już tam nie ma
files-no-such-folder = Nie ma „{ $path }”
files-rename-failed = Nie można zmienić nazwy: { $error }
files-new-folder-failed = Nie można utworzyć folderu: { $error }
files-open-failed = Nie można otworzyć tego pliku: { $error }
files-open-app-broken = polecenie uruchamiające aplikację jest błędne
files-open-no-app = żadna zainstalowana aplikacja nie otwiera tego typu pliku
files-new-window-failed = Nie można otworzyć nowego okna: { $error }
files-settings-open-failed = Nie można otworzyć Ustawień: { $error }


## Files — the listing

files-folder-empty = Ten folder jest pusty.
files-trash-empty = Kosz jest pusty.
# Otwarcie pliku z kosza uruchomiłoby program na czymś, co zostało wyrzucone;
# zamiast tego proponujemy najpierw to przywrócić.
files-trash-cant-open = Elementów w koszu nie można otwierać. Najpierw je przywróć.
files-trash-cant-rename = Elementów w koszu nie można zmieniać nazw.
files-folder-denied = Brak uprawnień do wyświetlenia zawartości tego folderu.
files-folder-gone = Ten folder już nie istnieje.
files-folder-open-failed = Nie można otworzyć tego folderu: { $error }


## Files — Get Info
##
## The panel behind Get Info. The left column is a set of field names; keep
## them short, they share a narrow column with the values beside them.

files-info-where = Położenie
files-info-kind = Rodzaj
files-info-text = Tekst
files-info-text-reading = Odczytywanie…
files-info-text-words =
    { $count ->
        [one] { $count } słowo
        [few] { $count } słowa
       *[many] { $count } słów
    }
files-info-text-none = Brak tekstu
files-info-text-unread = Jeszcze nieodczytany
files-info-modified = Zmodyfikowano
files-info-created = Utworzono
files-info-accessed = Ostatni dostęp
files-info-owner = Właściciel
files-info-links-to = Dowiązanie do
files-info-permissions = Uprawnienia
# Column headers over the permission checkboxes — narrower still.
files-perm-read = Odczyt
files-perm-write = Zapis
files-perm-exec = Wykonanie
# Row labels: who each set of permissions applies to.
files-perm-owner = Właściciel
files-perm-group = Grupa
files-perm-everyone = Wszyscy

## Files — the file picker
##
## Shown to other applications through the desktop portal, so these are the
## first Otto strings many users see.

files-picker-open = Otwórz
files-picker-save-as = Zapisz jako
files-picker-save-files = Zapisz pliki
files-picker-all-files = Wszystkie pliki
# The label beside the name field, so it carries its colon.
files-picker-save-as-field = Zapisz jako:

# Why the Save button is refusing. Each states the situation, not the mistake.
files-save-enter-a-name = Wpisz nazwę
files-save-name-has-slash = Nazwa nie może zawierać znaku „/”
files-save-name-reserved = Ta nazwa jest zastrzeżona
files-save-nowhere = Brak miejsca do zapisu
files-save-permission-denied = Brak uprawnień do zapisu w tym miejscu

# Confirming an overwrite. $name is a file name, already in quotation marks;
# $count is always two or more.
files-replace-one = „{ $name }” już istnieje. Zastąpić?
files-replace-one-detail = Zastąpienie nadpisuje obecną zawartość.
files-replace-many =
    { $count ->
        [one] { $count } z tych plików już istnieje. Zastąpić?
        [few] { $count } z tych plików już istnieją. Zastąpić?
        [many] { $count } z tych plików już istnieje. Zastąpić?
       *[other] { $count } z tych plików już istnieje. Zastąpić?
    }
files-replace-many-detail = Zastąpienie nadpisuje ich obecną zawartość.
files-delete-forever-one = Trwale usunąć „{ $name }”?
files-delete-forever-many = Trwale usunąć { $count } elementów?
files-delete-forever-detail = Tego nie można cofnąć.
files-empty-trash-confirm = Opróżnić kosz?
files-empty-trash-detail =
    { $count ->
        [one] { $count } element zostanie trwale usunięty. Tego nie można cofnąć.
        [few] { $count } elementy zostaną trwale usunięte. Tego nie można cofnąć.
        [many] { $count } elementów zostanie trwale usuniętych. Tego nie można cofnąć.
       *[other] { $count } elementu zostanie trwale usuniętych. Tego nie można cofnąć.
    }


## Files — sizes
##
## Byte units. Otto counts in powers of 1000, so these are the SI units — KB,
## not KiB. Most languages keep the symbols as they are; translate only the
## spelled-out "bytes".

size-bytes =
    { $count ->
        [one] { $count } bajt
        [few] { $count } bajty
        [many] { $count } bajtów
       *[other] { $count } bajta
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

files-date-modified = { $day } { $month } { $year } o { $time }

files-month-jan = sty
files-month-feb = lut
files-month-mar = mar
files-month-apr = kwi
files-month-may = maj
files-month-jun = cze
files-month-jul = lip
files-month-aug = sie
files-month-sep = wrz
files-month-oct = paź
files-month-nov = lis
files-month-dec = gru

## Files — commands

files-new-folder-with-selection = Nowy folder z zaznaczeniem
# $count is always two or more; the single-item case uses
# files-new-folder-with-selection.
files-new-folder-with-count =
    { $count ->
        [one] Nowy folder z { $count } elementem
        [few] Nowy folder z { $count } elementami
        [many] Nowy folder z { $count } elementami
       *[other] Nowy folder z { $count } elementami
    }


## Files — command palette

# The panel opened with Ctrl+P: type a few letters of a command's name to run it.
files-palette-placeholder = Uruchom polecenie
files-palette-no-matches = Brak pasujących poleceń
files-palette-menu-item = Paleta poleceń…
# $count is how many commands the palette is offering; announced when it opens.
files-palette-opened =
    { $count ->
        [one] Paleta poleceń, { $count } polecenie
        [few] Paleta poleceń, { $count } polecenia
        [many] Paleta poleceń, { $count } poleceń
       *[other] Paleta poleceń, { $count } polecenia
    }

files-command-group-go = Idź
files-command-group-file = Plik
files-command-group-edit = Edycja
files-command-group-view = Widok

files-command-back = Wstecz
files-command-forward = Naprzód
files-command-up = W górę
files-command-go-to-path = Przejdź do ścieżki
files-command-go-to-place = Przejdź do miejsca
files-command-undo = Cofnij
files-command-select-all = Zaznacz wszystko
files-command-select-matching = Zaznacz pasujące
files-command-move-to = Przenieś do folderu
files-command-change-view = Zmień widok
files-command-sort-by = Sortuj według
files-command-show-hidden = Pokaż ukryte pliki
files-command-hide-hidden = Ukryj ukryte pliki
files-command-quick-look = Szybki podgląd
files-command-search = Szukaj
files-command-recognise-text = Uruchom rozpoznawanie tekstu
files-recognise-no-pictures = Nie ma tu tekstu do odczytania

# The non-editable prefix the palette's field wears while an argument is being
# typed. A colon and a space are added after it.
files-command-go-to-path-prompt = Przejdź do ścieżki
files-command-go-to-place-prompt = Przejdź do miejsca
files-command-rename-prompt = Zmień nazwę na
files-command-new-folder-prompt = Nowy folder o nazwie
files-command-change-view-prompt = Widok
files-command-sort-by-prompt = Sortuj według
files-command-search-prompt = Szukaj
files-command-select-matching-prompt = Zaznacz pasujące
files-command-move-to-prompt = Przenieś do
files-command-rename-many-prompt = Zmień nazwę na

# The one-word name of what a command is asking for, shown dimmed after its
# title in the list.
files-command-arg-path = ścieżka
files-command-arg-place = miejsce
files-command-arg-name = nazwa
files-command-arg-view = widok
files-command-arg-sort = klucz
files-command-arg-query = tekst
files-command-arg-pattern = wzorzec

files-view-list = Lista
files-view-grid = Siatka
files-view-columns = Kolumny
# Refused when a name could not belong to a file — empty, or with a slash in it.
files-name-invalid = To nie jest nazwa, którą może mieć plik
files-no-pattern = Wpisz wzorzec, na przykład *.png
files-nothing-matches = Nic nie pasuje do „{ $pattern }”

# Renaming a selection from one pattern — see `rename.rs` for the pattern.
files-rename-many =
    { $count ->
        [one] Zmień nazwę { $count } elementu
        [few] Zmień nazwy { $count } elementów
        [many] Zmień nazwy { $count } elementów
       *[other] Zmień nazwy { $count } elementów
    }
# The dry run's summary line under the palette's rows.
files-rename-preview = Zmienia nazwy { $count } z { $total }
files-rename-preview-unchanged = Nic by się nie zmieniło
files-rename-conflicts = { $count ->
    [one] Jedna nazwa jest już zajęta
    [few] { $count } nazwy są już zajęte
    [many] { $count } nazw jest już zajętych
   *[other] { $count } nazwy jest już zajętych
}
files-rename-invalid = { $count ->
    [one] Jedna nazwa byłaby pusta
    [few] { $count } nazwy byłyby puste
    [many] { $count } nazw byłoby pustych
   *[other] { $count } nazwy byłoby pustych
}
files-renamed-count =
    { $count ->
        [one] Zmieniono nazwę { $count } elementu
        [few] Zmieniono nazwy { $count } elementów
        [many] Zmieniono nazwy { $count } elementów
       *[other] Zmieniono nazwy { $count } elementów
    }

# Scripts in ~/.config/otto/files-scripts/; see components/otto-files/src/scripts.rs.
files-script-running = Uruchamianie { $title }…
files-script-failed-quietly = Skrypt zakończył się błędem bez podania powodu
files-script-timed-out = Skrypt trwał za długo
files-nothing-selected = Nic nie jest zaznaczone
files-cant-move-into-itself = Folderu nie można przenieść do niego samego
# $count is how many entries a pattern selected.
files-selected-count =
    { $count ->
        [one] Zaznaczono { $count } element
        [few] Zaznaczono { $count } elementy
        [many] Zaznaczono { $count } elementów
       *[other] Zaznaczono { $count } elementu
    }
files-name-taken = „{ $name }” już tam jest


## Files — status

# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undo-new-folder-with-selection = Utworzenie folderu z zaznaczeniem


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

bar-battery-percent = Bateria { $percent }%
bar-battery-remaining = Bateria { $percent }% — pozostało { $time }
bar-battery-charging-time = Bateria { $percent }% — pełne naładowanie za { $time }
bar-battery-full = Bateria { $percent }% — w pełni naładowana
bar-battery-charging = Bateria { $percent }% — ładowanie
bar-battery-plugged = Bateria { $percent }% — podłączona, nie ładuje się
bar-cpu-frequency = Procesor: średnio { $avg } GHz, szczytowo { $max } GHz
bar-cpu-governor = Regulator: { $governor }
bar-power-saver = Oszczędzanie energii
bar-power-balanced = Zrównoważony
bar-power-performance = Wydajność
bar-power-settings = Ustawienia zasilania…
bar-keyboard-settings = Ustawienia klawiatury…
bar-notifications-do-not-disturb = Nie przeszkadzać
bar-notifications-settings = Ustawienia powiadomień…
bar-notifications-label = Powiadomienia
bar-notifications-label-dnd = Powiadomienia, Nie przeszkadzać włączone
bar-keyboard-layout-label = Układ klawiatury: { $layout }
bar-otto-menu = Otto
bar-otto-update-available = Dostępna nowa wersja…
bar-otto-about = O Otto
bar-otto-settings = Ustawienia…
bar-otto-lock = Zablokuj ekran
bar-otto-lock-shortcut = Ctrl+Alt+Esc
bar-otto-log-out = Wyloguj
# The menu under the focused application's name in the top bar.
bar-app-minimize = Minimalizuj
bar-app-quit = Zakończ { $app }
bar-logout-title = Wylogować się teraz?
bar-logout-body = Aplikacje zostaną najpierw poproszone o zamknięcie, więc niezapisane zmiany można jeszcze zapisać.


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
settings-not-set = Nie ustawiono
# The button that opens the file picker, and the field beside it before a file
# has been chosen.
settings-choose = Wybierz…
settings-no-file-chosen = Nie wybrano pliku
settings-choose-background-image = Wybór obrazu tła

# The settings window's title bar. $pane is the selected pane's name.
settings-window-title = Ustawienia Otto — { $pane }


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
schema-screen-scale-label = Skalowanie ekranu
schema-screen-scale-description = Globalny współczynnik skalowania stosowany do pulpitu.
schema-theme-scheme-label = Schemat kolorów
schema-theme-scheme-description = Jasny lub ciemny schemat kolorów.
schema-accent-color-label = Kolor akcentu
schema-accent-color-description = Nazwa z palety, która podąża za jasnym i ciemnym schematem, albo kolor #RRGGBB.
schema-rounded-corners-label = Zaokrąglone rogi
schema-rounded-corners-description = Dock, górny pasek, dekoracje okien i panele środowiska.
schema-frosting-label = Efekt szronu
schema-frosting-description = Półprzezroczysty, rozmyty materiał za dokiem, górnym paskiem, launcherem i panelami pulpitu.
schema-window-controls-side-label = Przyciski okna
schema-window-controls-side-description = Przy którym końcu paska tytułu znajdują się przyciski zamykania, minimalizowania i powiększania.
schema-show-maximize-button-label = Przycisk maksymalizacji
schema-show-maximize-button-description = Pokazuje przycisk powiększania na pasku tytułu okna. Domyślnie wyłączone: dwukrotne kliknięcie paska tytułu i tak maksymalizuje okno.
schema-font-family-label = Czcionka interfejsu
schema-font-family-description = Rodzina czcionek używana przez własny interfejs Otto.
schema-desk-enabled-label = Pokazuj pliki na pulpicie
schema-desk-enabled-description = Pliki z folderu Pulpit, za oknami.
schema-canvas-width-label = Szerokość bocznego płótna
schema-canvas-width-description = Szerokość bocznego płótna w punktach logicznych. Wszystko, co się na nim znajduje, jest rysowane w tej szerokości.
schema-canvas-show-in-expose-label = Pokaż boczne płótno w Exposé
schema-canvas-show-in-expose-description = Pokazuje boczne płótno po prawej stronie Exposé. Gdy wyłączone, znika, dopóki Exposé jest otwarte.
schema-desktop-widget-label = Widżet tła
schema-desktop-widget-description = Strona na cały ekran, rysowana na tapecie, za oknami. Wymaga ewwii.
schema-topbar-show-clock-label = Pokazuj datę i godzinę
schema-topbar-show-clock-description = Zegar na prawym końcu górnego paska.
schema-topbar-clock-format-label = Format zegara
schema-topbar-clock-format-description = Jak górny pasek zapisuje datę i godzinę, w formacie strftime. Puste — według języka.
schema-topbar-show-app-menu-label = Pokazuj menu aplikacji
schema-topbar-show-app-menu-description = Menu aktywnej aplikacji obok jej nazwy na górnym pasku.
schema-background-color-label = Kolor tła
schema-background-color-description = Kolor tła pulpitu, jako ciąg szesnastkowy: gradient widoczny bez obrazu i to, co widać wokół obrazu dopasowanego lub wyśrodkowanego.
schema-background-image-label = Obraz tła
schema-background-image-description = Ścieżka do obrazu tła pulpitu. Puste oznacza brak.
schema-background-mode-label = Dopasowanie tła
schema-background-mode-description = Jak obraz tła wypełnia ekran.
schema-background-position-x-label = Pozycja tła w poziomie
schema-background-position-x-description = Która część przyciętego obrazu tła jest widoczna i gdzie leży mniejszy obraz, od 0 (z lewej) do 1 (z prawej).
schema-background-position-y-label = Pozycja tła w pionie
schema-background-position-y-description = Która część przyciętego obrazu tła jest widoczna i gdzie leży mniejszy obraz, od 0 (u góry) do 1 (u dołu).
schema-background-zoom-label = Powiększenie tła
schema-background-zoom-description = Powiększenie obrazu tła wypełniającego ekran lub rozciągniętego na wszystkie ekrany, od 1 (dokładnie pokrywa ekran).
schema-cursor-theme-label = Motyw kursora
schema-cursor-theme-description = Nazwa motywu XCursor.
schema-cursor-size-label = Rozmiar kursora
schema-cursor-size-description = Rozmiar kursora w pikselach logicznych.
schema-icon-theme-label = Motyw ikon
schema-icon-theme-description = Nazwa motywu ikon. Puste wykrywa automatycznie.
schema-gtk-theme-label = Motyw GTK
schema-gtk-theme-description = Nazwa motywu GTK przekazywana klientom. Puste wykrywa automatycznie.
schema-locales-label = Ustawienia regionalne
schema-locales-description = Preferowane ustawienia regionalne, w kolejności preferencji.

# --- tiling ---
schema-tiling-decoration-label = Dekoracja okien kafelkowych
schema-tiling-decoration-description = Ile dekoracji zachowuje okno w układzie kafelkowym: pasek o wysokości jednego wiersza tekstu, z tytułem i przyciskiem zamykania, albo żaden pasek, a aktywne okno oznaczone cienką ramką.
schema-tiling-inner-gap-label = Odstęp między oknami
schema-tiling-inner-gap-description = Piksele logiczne pozostawione między dwoma sąsiednimi oknami.
schema-tiling-outer-gap-label = Odstęp wokół okien
schema-tiling-outer-gap-description = Piksele logiczne pozostawione między oknami a krawędzią ekranu.
schema-tiling-smart-gaps-label = Bez odstępów przy jednym oknie
schema-tiling-smart-gaps-description = Biurko z jednym oknem nie zostawia żadnych odstępów, aby pojedyncze okno nie wyglądało na bez powodu wsunięte.
schema-tiling-resize-step-label = Krok zmiany rozmiaru
schema-tiling-resize-step-description = O ile zmienia się kontener przy jednym kroku zmiany rozmiaru z klawiatury, jako ułamek jego szerokości lub wysokości.
schema-tiling-layout-duration-label = Animacja układu
schema-tiling-layout-duration-description = Sekundy trwania zmiany układu: okno dołącza do drzewa lub je opuszcza, przeniesienie, zamiana, wyrównanie. Zero przełącza natychmiast.
schema-tiling-layout-bounce-label = Odbicie układu
schema-tiling-layout-bounce-description = Jak daleko zmiana układu wychodzi poza cel, zanim się ustali. Zero ustala się bez wychylenia.
schema-tiling-mode-duration-label = Animacja kafelkowania
schema-tiling-mode-duration-description = Sekundy, jakich potrzebuje biurko na przebudowę, gdy kafelkowanie zostaje włączone lub wyłączone i każde okno leci na swoje miejsce. Zero przełącza natychmiast.
schema-tiling-mode-bounce-label = Odbicie kafelkowania
schema-tiling-mode-bounce-description = Jak daleko ta przebudowa wychodzi poza cel, zanim się ustali.

# --- dock ---
schema-dock-size-label = Rozmiar
schema-dock-size-description = Mnożnik rozmiaru Docka.
schema-dock-position-label = Pozycja na ekranie
schema-dock-position-description = Krawędź ekranu, na której znajduje się Dock.
schema-dock-autohide-label = Ukrywaj automatycznie
schema-dock-autohide-description = Ukrywaj Dock, dopóki wskaźnik nie dotrze do jego krawędzi ekranu.
schema-dock-magnification-label = Powiększenie
schema-dock-magnification-description = Powiększaj ikony pod wskaźnikiem.
schema-dock-genie-scale-label = Stopień powiększenia
schema-dock-genie-scale-description = Jak bardzo powiększają się ikony pod wskaźnikiem.
schema-dock-genie-span-label = Zasięg powiększenia
schema-dock-genie-span-description = Ile sąsiednich ikon obejmuje powiększenie.
schema-dock-colorize-icons-label = Zabarwiaj ikony
schema-dock-colorize-icons-description = Zabarwiaj ikony Docka jednym kolorem.
schema-dock-colorize-color-label = Zabarwienie ikon
schema-dock-colorize-color-description = Kolor używany do zabarwiania ikon Docka, jako ciąg szesnastkowy.
schema-dock-colorize-intensity-label = Siła zabarwienia ikon
schema-dock-colorize-intensity-description = Jak mocno stosowane jest zabarwienie.

# --- general ---
schema-keyboard-repeat-delay-label = Opóźnienie powtarzania klawiszy
schema-keyboard-repeat-delay-description = Milisekundy przytrzymania klawisza przed rozpoczęciem powtarzania.
schema-keyboard-repeat-rate-label = Szybkość powtarzania klawiszy
schema-keyboard-repeat-rate-description = Liczba powtórzeń na sekundę przy przytrzymanym klawiszu.

# --- input ---
schema-input-xkb-layout-label = Układ klawiatury
schema-input-xkb-layout-description = Nazwy układów XKB, oddzielone przecinkami, pierwsza jest aktywna po starcie. Puste używa domyślnego ustawienia systemu.
schema-input-xkb-variant-label = Wariant klawiatury
schema-input-xkb-variant-description = Nazwy wariantów XKB, oddzielone przecinkami, jedna na układ. Puste używa standardowego wariantu każdego układu.
schema-input-xkb-options-label = Opcje klawiatury
schema-input-xkb-options-description = Ciągi opcji XKB.
schema-input-show-layout-in-bar-label = Pokaż układ na pasku
schema-input-show-layout-in-bar-description = Pokazuje aktywny układ klawiatury w otto-bar, gdy jest ich więcej niż jeden.
schema-input-press-and-hold-accents-label = Akcenty po przytrzymaniu
schema-input-press-and-hold-accents-description = Przytrzymanie litery, takiej jak e lub n, pokazuje przy kursorze tekstu jej odmiany ze znakami diakrytycznymi zamiast ją powtarzać.
schema-input-caps-lock-dictation-label = Dyktuj klawiszem Caps Lock
schema-input-caps-lock-dictation-description = Caps Lock włącza i wyłącza dyktowanie zamiast blokować wielkie litery, a jego lampka świeci, gdy dyktowanie słucha.
schema-input-tap-enabled-label = Stuknięcie jako kliknięcie
schema-input-tap-enabled-description = Traktuj stuknięcie w gładzik jako kliknięcie.
schema-input-tap-drag-enabled-label = Stuknięcie i przeciąganie
schema-input-tap-drag-enabled-description = Rozpoczynaj przeciąganie stuknięciem, po którym następuje przytrzymane dotknięcie.
schema-input-tap-drag-lock-enabled-label = Blokada przeciągania
schema-input-tap-drag-lock-enabled-description = Kontynuuj przeciąganie po stuknięciu mimo krótkiego oderwania palca.
schema-input-touchpad-click-method-label = Metoda klikania
schema-input-touchpad-click-method-description = Czy kliknięcie zależy od liczby palców, czy od obszarów przycisków.
schema-input-touchpad-dwt-enabled-label = Ignoruj podczas pisania
schema-input-touchpad-dwt-enabled-description = Ignoruj gładzik podczas korzystania z klawiatury.
schema-input-touchpad-natural-scroll-enabled-label = Naturalne przewijanie
schema-input-touchpad-natural-scroll-enabled-description = Treść podąża za palcami.
schema-input-touchpad-left-handed-label = Dla leworęcznych
schema-input-touchpad-left-handed-description = Zamień przycisk główny i pomocniczy.
schema-input-touchpad-middle-emulation-enabled-label = Emulacja środkowego przycisku
schema-input-touchpad-middle-emulation-enabled-description = Jednoczesne naciśnięcie obu przycisków to kliknięcie środkowe.
schema-input-scroll-speed-label = Szybkość przewijania
schema-input-scroll-speed-description = Programowy mnożnik zastosowany do zdarzeń przewijania.
schema-input-pointer-accel-speed-label = Szybkość śledzenia
schema-input-pointer-accel-speed-description = Przyspieszenie wskaźnika, od -1 (najwolniej) do 1 (najszybciej).
schema-input-pointer-accel-profile-label = Przyspieszenie
schema-input-pointer-accel-profile-description = „Stała prędkość” to surowa szybkość, „prędkość zależna od ruchu” podąża za krzywą libinput.

# --- audio ---
schema-audio-sound-enabled-label = Dźwięki interfejsu
schema-audio-sound-enabled-description = Odtwarzaj dźwiękową informację zwrotną dla zdarzeń interfejsu.
schema-audio-sound-theme-label = Motyw dźwiękowy
schema-audio-sound-theme-description = Nazwa motywu dźwiękowego XDG. Puste wykrywa automatycznie.

# --- power_management ---
schema-power-management-manage-lid-switch-label = Obsługuj przełącznik pokrywy
schema-power-management-manage-lid-switch-description = Otto reaguje na pokrywę zamiast pozostawiać to logind.
schema-power-management-on-lid-close-label = Po zamknięciu pokrywy
schema-power-management-on-lid-close-description = Co się dzieje po zamknięciu pokrywy laptopa. Usypia zgodnie z Trybem uśpienia.
schema-power-management-on-power-button-label = Po naciśnięciu przycisku zasilania
schema-power-management-on-power-button-description = Co się dzieje po naciśnięciu sprzętowego przycisku zasilania. Uśpij działa według Trybu uśpienia.

# --- lock ---
schema-lock-locker-command-label = Polecenie ekranu blokady
schema-lock-locker-command-description = Program blokujący uruchamiany do zablokowania sesji.
schema-lock-locker-args-label = Parametry ekranu blokady
schema-lock-locker-args-description = Parametry przekazywane programowi blokującemu.
schema-lock-on-suspend-label = Blokuj, gdy komputer usypia
schema-lock-on-suspend-description = Blokuj ekran przed uśpieniem komputera, aby wybudził się na ekranie blokady.

# --- login ---
schema-login-greeter-command-label = Polecenie ekranu logowania
schema-login-greeter-command-description = Ekran logowania uruchamiany w trybie logowania.
schema-login-greeter-args-label = Parametry ekranu logowania
schema-login-greeter-args-description = Parametry przekazywane ekranowi logowania.

# --- search ---
schema-search-folders-label = Indeksowane foldery
schema-search-folders-description = Foldery, które przegląda indeks plików, razem z zawartością. ~ to twój katalog domowy.
schema-search-skip-code-repositories-label = Pomijaj repozytoria kodu
schema-search-skip-code-repositories-description = Pomija każdy folder, w którym jest folder .git.
schema-search-index-removable-drives-label = Przeszukuj dyski wymienne
schema-search-index-removable-drives-description = Indeksuje pendrive’y i inne dyski, gdy są podłączone.

# --- rendering ---
schema-rendering-renderer-label = Silnik renderowania
schema-rendering-renderer-description = API GPU, którego Otto używa do rysowania w sesji uruchomionej z ekranu logowania. Sesje w oknie zawsze używają OpenGL.

# --- appswitcher ---
schema-appswitcher-follow-cursor-label = Przełącznik podąża za wskaźnikiem
schema-appswitcher-follow-cursor-description = Pokazuj przełącznik aplikacji na ekranie, na którym znajduje się wskaźnik.
schema-appswitcher-colorize-icons-label = Zabarwiaj ikony przełącznika
schema-appswitcher-colorize-icons-description = Zastosuj zabarwienie ikon Docka także w przełączniku aplikacji. Nic nie robi, dopóki zabarwienie Docka jest wyłączone.


## Late additions

# The auto-detect entry in a theme pop-up, offered when no theme is set.
settings-choice-automatic = Automatyczny
settings-choice-system-language = Język systemu


## Accent colour names
##
## The named accents Otto offers. Colour names, translated the way the
## platform names colours — not invented.

settings-choice-accent-blue = Niebieski
settings-choice-accent-purple = Fioletowy
settings-choice-accent-pink = Różowy
settings-choice-accent-red = Czerwony
settings-choice-accent-orange = Pomarańczowy
settings-choice-accent-yellow = Żółty
settings-choice-accent-green = Zielony
settings-choice-accent-mint = Miętowy
settings-choice-accent-teal = Morski
settings-choice-accent-cyan = Błękitny
settings-choice-accent-indigo = Indygo
settings-choice-accent-brown = Brązowy
settings-choice-accent-graphite = Grafitowy
# A workspace nobody has named, in the switcher and expose. `number` counts
# from 1. Follow the platform's own word for a virtual desktop.
workspace-numbered = Biurko { $number }


## Launcher

# What the search field says when empty. It names the mode, because the
# launcher has three and the field is the only thing that says which is up.
launcher-search-everything = Szukaj aplikacji i okien…
launcher-search-apps = Szukaj aplikacji…
launcher-search-windows = Szukaj okien…
# What is typed matched nothing.
launcher-no-results = Brak wyników
# Ask mode: what is typed is a request for an AI agent, not a search.
launcher-search-ask = Zapytaj agenta…
# Ask mode, with an agent picked from the list: the empty field says whose
# request it is. { $agent } is the agent's name.
launcher-search-ask-agent = Zapytaj @{ $agent }…
# Ask mode, once a request has been sent: the empty field takes the next one.
launcher-search-ask-more = Zadaj kolejne pytanie…
# Agents mode: what is typed narrows the list of agent sessions to pick one
# to open.
launcher-search-agents = Szukaj sesji agentów…
# Agents mode: a session in the list. Its title, when it has none yet.
launcher-agents-untitled = Sesja bez tytułu
# Agents mode: what a session in the list is doing, before its folder.
launcher-agents-idle = Bezczynna
launcher-agents-done = Zakończona
launcher-agents-working = Pracuje
launcher-agents-needs-input = Czeka na odpowiedź
launcher-agents-error = Niepowodzenie
launcher-agents-none = Brak sesji agentów
canvas-sessions-heading = Agenci
stash-drop-invite = Upuść tutaj pliki, aby dodać je do zbioru
# Ask mode: the files that go with a request, under it in the log, or above
# the field before it is sent. { $files } is their names, comma-separated.
# Ask mode, while an existing session is being opened to continue it.
launcher-ask-opening = Otwieranie sesji…
launcher-ask-loading = Wczytywanie rozmowy…
# The session is going to its terminal window.
launcher-ask-handing-over = Kontynuacja w terminalu…
launcher-ask-handing-over-busy = Po zakończeniu bieżącego działania kontynuacja w terminalu…
# The terminal window's title, as the dock shows it.
launcher-ask-window-title = Ask: @{ $agent }: { $title }
launcher-ask-window-title-agent = Ask: @{ $agent }
launcher-ask-window-title-plain = Ask: { $title }
launcher-ask-window-title-bare = Ask
# Ask mode: the last line of the log above the field, saying what the agent is
# doing now.
launcher-ask-starting = Uruchamianie: { $agent }…
launcher-ask-starting-agent = Uruchamianie agenta…
launcher-ask-thinking = Myśli…
launcher-ask-writing = Pisze…
launcher-ask-running = Uruchamianie: { $tool }…
launcher-ask-working = Pracuje…
launcher-ask-sending = Wysyłanie następnej wiadomości…
# The agent asked for permission; its answers are the rows under the field.
launcher-ask-waiting = Czeka na odpowiedź poniżej
# Ask mode: the line under the status naming the agent and the mode it is in.
# The agent is shown as a handle, like "@Claude"; the mode's name follows in a
# pill of its own, and the hint after it, only when the agent has more than one
# mode. Keep the hint's brackets: they hold it apart from the mode.
launcher-ask-agent = @{ $agent }
launcher-ask-mode-hint = (Shift+Tab przełącza)
# Ask mode: a tool call the agent made, in the log. { $tool } is the command or
# file, as the agent names it.
launcher-ask-step-running = ▸ { $tool }
launcher-ask-step-done = ✓ { $tool }
launcher-ask-step-failed = ✗ { $tool }
launcher-ask-step-denied = Odmówiono: { $tool }
# Ask mode: under a request in the log, what became of it.
launcher-ask-queued = W kolejce
launcher-ask-cancelled = Anulowano
launcher-ask-failed = Niepowodzenie: { $error }
# Ask mode, when the agent service is not running to take a request.
launcher-ask-unreachable = Usługa agentów nie działa
# Ask mode: the agent asked the person something (a choice, a value, a link to
# open). The rows under the field are the answers; these are their labels.
launcher-input-yes = Tak
launcher-input-no = Nie
launcher-input-continue = Kontynuuj
launcher-input-skip = Pomiń to pytanie
launcher-input-decline = Nie odpowiadaj
launcher-input-open-link = Otwórz link
# Sends a request that only asked to open a link.
launcher-input-done = Gotowe
launcher-input-send = Wyślij odpowiedzi
# Beside an option the agent suggests.
launcher-input-suggested = Sugerowane
# What the empty field says while it takes the answer.
launcher-input-type-answer = Odpowiedź…
launcher-input-type-number = Liczba…
launcher-input-type-other = Lub własna odpowiedź…
# In the log, above a question when the agent asked several.
launcher-input-progress = Pytanie { $current } z { $total }
# In the log, a question already answered, and its answer.
launcher-input-answer = { $question }: { $answer }
launcher-input-skipped = Pominięto
# In the log, under a request nobody answered the usual way.
launcher-input-declined = Odmówiono odpowiedzi
launcher-input-dismissed = Zamknięto
launcher-input-unanswered = Bez odpowiedzi
# In the log, under a question, when the answer typed can’t be taken.
launcher-input-error-empty = To pytanie wymaga odpowiedzi
launcher-input-error-number = To musi być liczba
launcher-input-error-integer = To musi być liczba całkowita
launcher-input-error-min = Musi wynosić co najmniej { $min }
launcher-input-error-max = Musi wynosić najwyżej { $max }
launcher-input-error-short = { $min ->
        [one] Musi mieć co najmniej { $min } znak
        [few] Musi mieć co najmniej { $min } znaki
        [many] Musi mieć co najmniej { $min } znaków
       *[other] Musi mieć co najmniej { $min } znaku
    }
launcher-input-error-long = { $max ->
        [one] Może mieć najwyżej { $max } znak
        [few] Może mieć najwyżej { $max } znaki
        [many] Może mieć najwyżej { $max } znaków
       *[other] Może mieć najwyżej { $max } znaku
    }
launcher-input-error-pick-min = Trzeba wybrać co najmniej { $min }
launcher-input-error-pick-max = Można wybrać najwyżej { $max }

# The badge on a result row, saying what kind of thing it is. Very short —
# it sits in a small pill beside the result.
launcher-badge-app = App
launcher-badge-window = Okno
launcher-badge-calc = Kalkulator


## Agent service

## The dialog otto-agents puts up when an agent asks to use a tool. The
## sentence is composed by the service and drawn by the islands.

# { $agent } is the agent's name; { $action } one of the phrases below.
agents-permission-title = { $agent } chce { $action }
# What the tool does, by kind. Each completes "{ $agent } wants to …".
agents-permission-read = odczytać plik
agents-permission-edit = edytować plik
agents-permission-delete = usunąć plik
agents-permission-move = przenieść plik
agents-permission-search = wyszukiwać
agents-permission-execute = wykonać polecenie
agents-permission-fetch = pobrać treść z sieci
agents-permission-switch-mode = zmienić sposób działania
agents-permission-tool = użyć narzędzia
# The dialog's body: the session's folder, as ~/… when it is under home.
agents-permission-in-folder = w { $folder }
# The dialog's own words for the answer buttons, chosen by the option's kind
# rather than the agent's label, which the agent could word misleadingly.
agents-permission-allow = Zezwól
agents-permission-allow-always = Zawsze zezwalaj
agents-permission-reject = Odrzuć
agents-permission-reject-always = Nigdy nie zezwalaj
# The button that hands the question to the Ask window instead.
agents-permission-open-in-ask = Otwórz w Ask
# The same button for a session started in Preview about a file: the
# question opens there, beside the file. Use the app's name as in its menu entry.
agents-permission-open-in-preview = Otwórz w Studio


## Emoji picker

# What the search field says when empty.
emoji-search = Szukaj emoji…
# Shown in the grid when nothing matches what was typed.
emoji-no-results = Nie znaleziono emoji
# The section and tab titles. These are Unicode's own category names, and
# the CLDR translations of them are the reference where one exists.
emoji-group-recent = Ostatnio używane
emoji-group-smileys = Buźki i emocje
emoji-group-people = Ludzie i ciało
emoji-group-nature = Zwierzęta i natura
emoji-group-food = Jedzenie i napoje
emoji-group-travel = Podróże i miejsca
emoji-group-activities = Aktywności
emoji-group-objects = Obiekty
emoji-group-symbols = Symbole
emoji-group-flags = Flagi


## Login, lock and authentication
##
## The greeter, the lock screen, and the panel both of them draw. Text that
## arrives from PAM or greetd at runtime is not here: those localise
## themselves, and restating them would be guessing at another program's words.
# Button under the login/lock card, offered only while the fingerprint reader
# is being waited on: it abandons the finger and asks for a password instead.
# The button sizes itself to the text, but it sits on a card 380pt wide — keep
# it to roughly 20 characters so it does not overhang.
auth-enter-password = Wprowadź hasło

# Stands in for the person's name above the field when nobody has been
# identified yet — the greeter before a username is typed. Drawn 22pt bold and
# centred on a 380pt card; two or three words at most.
auth-sign-in = Zaloguj się

# strftime pattern for the time in the large clock above the login/lock card,
# not prose: only the %-codes and the separators between them are yours.
# Change it where the local convention differs — %-I:%M %p for a 12-hour
# locale. The digits render at 46pt, so keep the result short.
auth-clock-time-format = %H:%M

# strftime pattern for the date under that clock, again not prose. Reorder the
# parts and change the punctuation to suit the locale (German would be
# "%A, %-d. %B"); the weekday and month names are translated by the system, so
# do not spell them out here. Renders at 15pt in a 360pt box.
auth-clock-date-format = %A, %-d %B

### otto-greeter — the login screen shown before any session exists.
### Everything here is drawn on the login card, centred on the wallpaper.
### The card is narrow: prompts sit above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field while the login screen is asking who is logging
# in. One line, above a text field roughly 20 characters wide — keep it to one
# or two words.
greeter-prompt-username = Nazwa użytkownika

# Label above the input field once a password is what is being asked for.
# Replaces the username label in the same place, same width.
greeter-prompt-password = Hasło

# Label above the field during the pause between the username being submitted
# and the login service asking its first question. It replaces the prompt, so
# it must fit the same one-line slot. Ends in an ellipsis: work is in progress.
greeter-prompt-authenticating = Uwierzytelnianie…

# Status line under the field: the login service (greetd) could not be reached
# or stopped responding mid-login. { $error } is the operating system's own
# error text and arrives in English. The line is clipped, not wrapped, so keep
# the part before the error short.
greeter-error-service-unavailable = Usługa logowania niedostępna: { $error }

# Status line under the field: the login service closed the connection while a
# login was in progress. The screen has returned to the username field.
greeter-error-service-gone = Usługa logowania przerwała połączenie

# Status line under the field: the session was asked to start and the login
# screen is still here several seconds later, so the session did not launch.
# { $session } is the session's own name from its .desktop file ("Otto",
# "GNOME") and is never translated.
greeter-error-session-did-not-start = Sesja { $session } nie uruchomiła się

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the session starts. One short line.
greeter-status-authenticated = Uwierzytelniono

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
greeter-status-place-finger = Połóż palec na czytniku

# As above, for a swipe reader rather than one you rest a finger on.
greeter-status-swipe-finger = Przesuń palec po czytniku

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names, in the middle of the sentence
# — reorder the line freely, but keep it to the same one clipped line. The
# lock screen says the same thing in lock-status-*-named-finger; the two are
# separate keys because the two screens are separate places.
greeter-status-place-named-finger = Połóż { $finger } na czytniku
greeter-status-swipe-named-finger = Przesuń { $finger } po czytniku

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
greeter-status-no-match = Nie rozpoznano odcisku palca

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
greeter-status-waiting-for-reader = Oczekiwanie na czytnik linii papilarnych…

# Replaces the input field entirely once the login has succeeded and the
# session is being launched. Centred on the card, one short line.
greeter-status-starting-session = Uruchamianie sesji…

# Status line under the field: the system refused the suspend request from the
# login screen (a policy decision, not a failure). One short line.
greeter-power-suspend-denied = Brak uprawnień do uśpienia komputera

# As above, for the restart request.
greeter-power-restart-denied = Brak uprawnień do ponownego uruchomienia

# As above, for the shut down request.
greeter-power-shutdown-denied = Brak uprawnień do wyłączenia komputera

# Status line under the field: the suspend request could not be run at all —
# the system tool behind it is missing or failed to launch. One short line.
greeter-power-suspend-failed = Nie można uśpić komputera

# As above, for the restart request.
greeter-power-restart-failed = Nie można uruchomić ponownie

# As above, for the shut down request.
greeter-power-shutdown-failed = Nie można wyłączyć komputera

### otto-lock — the lock screen shown over a running session.
### Everything here is drawn on the unlock card, centred on each screen.
### The card is narrow: the prompt sits above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field on the lock screen. Also the fallback when the
# authentication stack asks a question with no readable text of its own.
# One line, above a field roughly 20 characters wide — one or two words.
lock-prompt-password = Hasło

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the screen unlocks. One short line.
lock-status-authenticated = Uwierzytelniono

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
lock-status-place-finger = Połóż palec na czytniku

# As above, for a swipe reader rather than one you rest a finger on.
lock-status-swipe-finger = Przesuń palec po czytniku

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names below, in the middle of the
# sentence — reorder the line freely, but keep it to the same one clipped line.
lock-status-place-named-finger = Połóż { $finger } na czytniku
lock-status-swipe-named-finger = Przesuń { $finger } po czytniku

# The ten fingers a fingerprint reader can ask for by name, as they appear
# inside the two lines above and nowhere else. Lower case, no article: the
# sentence supplies it. If the local grammar needs an article or a possessive
# glued to the name, move it out of the sentence and into these instead.
auth-finger-left-thumb = lewy kciuk
auth-finger-left-index = lewy palec wskazujący
auth-finger-left-middle = lewy palec środkowy
auth-finger-left-ring = lewy palec serdeczny
auth-finger-left-little = lewy mały palec
auth-finger-right-thumb = prawy kciuk
auth-finger-right-index = prawy palec wskazujący
auth-finger-right-middle = prawy palec środkowy
auth-finger-right-ring = prawy palec serdeczny
auth-finger-right-little = prawy mały palec

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
lock-status-no-match = Nie rozpoznano odcisku palca

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
lock-status-waiting-for-reader = Oczekiwanie na czytnik linii papilarnych…

# Status line under the field: the lock screen could not work out whose
# session it is locking, so there is no account to authenticate against.
# Rare, and not recoverable from the lock screen. One line.
lock-error-no-user = Brak użytkownika do uwierzytelnienia

# Status line under the field: the authentication stack stopped answering
# part-way through an attempt. The card offers another try afterwards.
lock-error-service-failed = Błąd usługi uwierzytelniania

# Status line under the field: the account name of the locked session cannot
# be used for authentication (it contains something the stack rejects).
lock-error-invalid-user = Nieprawidłowa nazwa użytkownika

# Status line under the field: the authentication stack could not be started
# at all, so no password can be checked.
lock-error-unavailable = Uwierzytelnianie jest niedostępne

# Status line under the field: an attempt failed and the authentication stack
# gave no reason. { $status } is its numeric result code, shown so a support
# request has something to quote; do not translate it.
lock-error-auth-failed = Uwierzytelnianie nie powiodło się ({ $status })

# Status line under the field: the system refused the suspend request from the
# lock screen (a policy decision, not a failure). One short line.
lock-power-suspend-denied = Brak uprawnień do uśpienia komputera

# As above, for the restart request.
lock-power-restart-denied = Brak uprawnień do ponownego uruchomienia

# As above, for the shut down request.
lock-power-shutdown-denied = Brak uprawnień do wyłączenia komputera

# Status line under the field: the suspend request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
# The line is clipped, not wrapped, so keep the part before the error short.
lock-power-suspend-failed = Nie można uśpić komputera: { $error }

# As above, for the restart request.
lock-power-restart-failed = Nie można uruchomić ponownie: { $error }

# As above, for the shut down request.
lock-power-shutdown-failed = Nie można wyłączyć komputera: { $error }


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
peek-fact-kind = Rodzaj
# Column heading for the file's size on disk. Max ~12 characters.
peek-fact-size = Rozmiar
# Column heading for an image's or a video's pixel dimensions. Max ~12 characters.
peek-fact-dimensions = Wymiary
# Column heading for a video's or an audio track's running time. Max ~12 characters.
peek-fact-duration = Czas trwania
# Column heading for an image's total pixel count, in megapixels. Max ~12 characters.
peek-fact-pixels = Piksele
# Column heading for a PDF's page count. Max ~12 characters.
peek-fact-pages = Strony
# Column heading for a PDF's document title, taken from the document itself.
# Max ~12 characters.
peek-fact-title = Tytuł
# Column heading for a song's performer, from its ID3 tags. Max ~12 characters.
peek-fact-artist = Wykonawca
# Column heading for a song's album, from its ID3 tags. Max ~12 characters.
peek-fact-album = Album
# Column heading for a song's year of release, from its ID3 tags. Max ~12 characters.
peek-fact-year = Rok

# Subtitle of the card for a file that is zero bytes long. Shown under the
# file's name in place of its type.
peek-empty-file = Pusty plik
# Subtitle for an image with too many pixels to decode safely. Its real
# dimensions are still listed below it.
peek-image-too-large = Zbyt duży do podglądu
# The value beside "Pixels" on that card. $count is a whole number of
# megapixels.
peek-megapixels =
    { $count ->
        [one] { $count } megapiksel
        [few] { $count } megapiksele
        [many] { $count } megapikseli
       *[other] { $count } megapiksela
    }
# Subtitle for a PDF when no page rasteriser is installed. $packages is a
# comma-separated list of package names — pdftoppm's package and so on — and
# is not translated. Wraps to two lines if it has to.
peek-pdf-install-rasteriser = Aby zobaczyć strony, zainstaluj jeden z pakietów: { $packages }
# Which page of a PDF the panel is showing, in the corner of its title strip.
# $page and $pages are whole numbers. Very little room — keep it to a few
# characters, and drop the word for "page" if the language can.
peek-page-of = { $page } / { $pages }


## Preview — chat

# The chat field beside a file in Preview, before anything is typed.
# $name is the file's name.
preview-chat-placeholder = Zapytaj o { $name }
# Shown in the empty chat beside a file, until something is asked.
preview-chat-empty = Zapytaj agenta o ten plik albo poproś o jego zmianę.
# Over the chat field in Preview, when marks drawn on the file will go with
# the next message. $marks lists their numbers ("1, 2"); $count is how many.
preview-chat-marks = { $count ->
    [one] Z wiadomością pójdzie oznaczenie { $marks }
   *[other] Z wiadomością pójdą oznaczenia: { $marks }
}


## Peek — listings
##
## A folder or an archive is previewed as a list of what is inside, with one
## summary line under it.

# Summary line for a folder with nothing in it.
peek-empty-folder = Pusty folder
# Summary line for a folder or archive: how many entries it holds. Hidden
# entries are counted.
peek-item-count =
    { $count ->
        [one] { $count } element
        [few] { $count } elementy
        [many] { $count } elementów
       *[other] { $count } elementu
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
peek-error-not-previewable = tego pliku nie można wyświetlić w podglądzie
# The file's metadata could not be read.
peek-error-stat-file = nie można odczytać danych pliku: { $error }
# The file's bytes could not be read. Also used by the text previewer.
peek-error-read-file = nie można odczytać pliku: { $error }
# The file cannot be rewound, so it cannot be identified and then read.
peek-error-not-seekable = w pliku nie można się przemieszczać
# The worker refused to parse the file because it could not confine itself
# first. Parsing an untrusted file uncontained is not something Otto does.
peek-error-sandbox = nie można uruchomić podglądu w piaskownicy: { $error }

# Image previewer.
peek-error-read-image = nie można odczytać obrazu: { $error }
# The bytes are an image format this build has no decoder for.
peek-error-image-unsupported = ta wersja nie obsługuje tego formatu obrazu
peek-error-image-no-size = obraz nie podaje swojego rozmiaru
peek-error-image-decode = nie udało się zdekodować obrazu: { $error }
peek-error-image-readback = nie można odczytać zdekodowanego obrazu

# SVG previewer. "the drawing" means the SVG, as distinct from a photograph.
peek-error-read-drawing = nie można odczytać rysunku: { $error }
peek-error-drawing-parse = nie udało się przetworzyć rysunku
peek-error-drawing-surface = brak powierzchni do jego wyświetlenia
peek-error-drawing-readback = nie można odczytać narysowanego rysunku

# Text previewer: the bytes are not text in UTF-8 or in Latin-1.
peek-error-not-text = ten plik nie jest tekstem w żadnym z odczytywanych kodowań

# PDF previewer.
peek-error-read-document = nie można odczytać dokumentu: { $error }
peek-error-page-readback = nie można odczytać wyrenderowanej strony

# Folder listing.
peek-error-read-folder = nie można odczytać folderu

## The worker process itself failed. "the previewer" is the separate program
## that parses the file; a person never sees it by name anywhere else, so
## describing it as "the previewer" rather than naming it is deliberate.

peek-error-previewer-missing = nie można znaleźć programu podglądu: { $error }
peek-error-previewer-start = nie można uruchomić programu podglądu: { $error }
peek-error-previewer-no-output = program podglądu nic nie zwrócił
peek-error-previewer-unreadable = program podglądu zwrócił coś nieczytelnego
peek-error-previewer-failed = program podglądu zakończył się błędem: { $error }
# The worker was still going after the deadline and was killed.
peek-error-timeout = podgląd tego pliku trwał zbyt długo

## Islands
##
## The dynamic island: the small dark bubble at the top of the screen that
## grows into a notification card, and the permission dialogs the portal
## raises through it. Space is very tight — a card is about 320 px wide and
## 64 px tall, drawn at 9–13 px.


## Islands — notification card

islands-music-elsewhere = Odtwarzanie na innym urządzeniu
islands-dictation = Słucha…
islands-dictation-sending = Wysyłanie…
islands-dictation-needs-model = Dyktowanie wymaga modelu
islands-dictation-needs-model-body = Kliknij, aby pobrać go w Ustawieniach

# The button that dismisses a notification card. Drawn inside a fixed 40 px
# column at 9 px, so it must fit in roughly 7 characters — a shorter word is
# better than a truer one here.
islands-close = Zamknij

# Age of a notification, shown at the bottom right of its card. Under a
# minute old.
islands-elapsed-just-now = przed chwilą
# Age of a notification between one minute and an hour old. $count is whole
# minutes. English abbreviates hard ("5m ago") because there is no room for
# more; keep it to about 7 characters.
islands-elapsed-minutes = { $count } min temu
# Age of a notification an hour or more old. $count is whole hours. Same
# width constraint as above.
islands-elapsed-hours = { $count } godz. temu


## Islands — permission dialogs
##
## Default button labels for a dialog raised by the desktop portal — screen
## sharing, file access. An application may supply its own labels instead, in
## which case these are not used. Buttons are side by side and narrow: one
## word each.

# Grants the request outright, when the dialog asks nothing else.
islands-dialog-allow = Zezwól
# Grants the request when the dialog also asks the person to choose something
# — which screen to share, for instance — so it carries them onward rather
# than simply consenting.
islands-dialog-continue = Kontynuuj
# Refuses the request.
islands-dialog-deny = Odmów


## Islands — agents' questions
##
## An agent (Claude, say) asking the person something: one question a page,
## with the options as rows beneath it. The dialog owns these words, not the
## agent — only the question and its options come from the agent itself.
## Buttons sit side by side and narrow: one word each.

# Sends the answers back to the agent, on the last (or only) question.
islands-dialog-answer = Odpowiedz
# Leaves every question unanswered and lets the agent carry on without them.
islands-dialog-skip = Pomiń
# Goes on to the next question, keeping what has been picked so far. Shown in
# the place of "Answer" until the last question.
islands-dialog-next = Dalej
# Goes back to the question before. A small button at the top-left corner; the
# chevron pointing back is drawn, so the word alone belongs here.
islands-dialog-back = Wstecz
# Which question of how many this is: a caption on its own line between the
# options and the buttons, shown whenever there is more than one question.
islands-dialog-page = { $current } z { $total }
# Under a question that takes any number of answers, where the rows are
# toggles rather than a single choice. No full stop: it is a hint, not a
# sentence of instructions.
islands-dialog-multi-hint = Wybierz wszystkie pasujące


## Accessibility
##
## Spoken by a screen reader, never drawn on screen, so these are the only
## strings in the catalogue with no width limit — say the whole thing rather
## than abbreviating. They name parts of the desktop a sighted person
## recognises by shape: read them as answers to "what is this?".

a11y-dock = Dok
a11y-app-running = Uruchomiony
a11y-app-not-running = Nieuruchomiony
a11y-app-switcher = Przełącznik programów
a11y-windows = Okna
a11y-workspaces = Biurka
a11y-untitled-window = Okno bez tytułu
a11y-menu-bar = Pasek menu
a11y-status = Stan
a11y-tray-item = Element { $number }
a11y-notifications = Powiadomienia
a11y-categories = Kategorie
a11y-search-settings = Szukaj w ustawieniach
a11y-results = Wyniki
a11y-settings = Ustawienia
a11y-preview = Podgląd
a11y-preview-page = Podgląd, strona { $page } z { $pages }
a11y-preview-pages = Podgląd, { $pages } stron
a11y-preview-shortened = Podgląd, skrócony

## The Photos view

files-view-photos = Zdjęcia
files-photos-day = { $weekday }, { $day } { $month }
files-photos-day-year = { $weekday }, { $day } { $month } { $year }
files-photos-undated = Bez daty
files-photos-other = Inne pliki
files-photos-summary = { $images }, { $folders }
files-photos-images =
    { $count ->
        [one] 1 obraz
        [few] { $count } obrazy
        [many] { $count } obrazów
       *[other] { $count } obrazu
    }
files-photos-folders =
    { $count ->
        [one] 1 folder
        [few] { $count } foldery
        [many] { $count } folderów
       *[other] { $count } folderu
    }

files-weekday-sun = Niedziela
files-weekday-mon = Poniedziałek
files-weekday-tue = Wtorek
files-weekday-wed = Środa
files-weekday-thu = Czwartek
files-weekday-fri = Piątek
files-weekday-sat = Sobota

files-month-long-jan = stycznia
files-month-long-feb = lutego
files-month-long-mar = marca
files-month-long-apr = kwietnia
files-month-long-may = maja
files-month-long-jun = czerwca
files-month-long-jul = lipca
files-month-long-aug = sierpnia
files-month-long-sep = września
files-month-long-oct = października
files-month-long-nov = listopada
files-month-long-dec = grudnia
files-photos-month =
    { $number ->
        [1] Styczeń { $year }
        [2] Luty { $year }
        [3] Marzec { $year }
        [4] Kwiecień { $year }
        [5] Maj { $year }
        [6] Czerwiec { $year }
        [7] Lipiec { $year }
        [8] Sierpień { $year }
        [9] Wrzesień { $year }
        [10] Październik { $year }
        [11] Listopad { $year }
        [12] Grudzień { $year }
       *[other] { $month } { $year }
    }
files-photos-folders-title = Foldery
files-photos-group-day = Według dnia
files-photos-group-month = Według miesiąca
files-photos-group-none = Bez grupowania
files-photos-info-kind = Obraz { $format }
files-photos-info-copied = Skopiowano
files-photos-info-dimensions = Wymiary
files-photos-info-modified = Zmodyfikowano
files-photos-info-taken = Zrobiono
files-photos-info-where = Miejsce
files-photos-info-camera = Aparat
files-photos-info-lens = Obiektyw
files-photos-info-exposure = Ekspozycja
files-photos-info-location = Miejsce
files-photos-info-many =
    { $count ->
        [one] 1 element
        [few] { $count } elementy
        [many] { $count } elementów
       *[other] { $count } elementu
    }


## otto-authorize — the panel that asks for the password before a sensitive setting changes.
## The reason line is composed by Otto from the setting and the value asked for; { $value } is the program or options, quoted.

authorize-cancel = Anuluj
authorize-error-failed = Uwierzytelnianie nie powiodło się
authorize-path-in = { $name } (w { $dir })
polkit-unknown-program = Nieznany program

## Settings › Privacy: what apps were allowed, read from xdg-permission-store.

settings-pane-notifications = Powiadomienia
notifications-do-not-disturb = Nie przeszkadzać
notifications-do-not-disturb-detail = Nowe powiadomienia trafiają od razu na stos, bez otwierania, chyba że są pilne
notifications-show-in-top-bar = Pokaż na górnym pasku
notifications-show-in-top-bar-detail = Dzwonek z menu do włączania i wyłączania trybu Nie przeszkadzać
notifications-group-apps = Aplikacje
notifications-apps-none = Żadna aplikacja nie wysłała jeszcze powiadomienia
notifications-delivery-banners = Banery
notifications-delivery-stack-only = Tylko stos
notifications-delivery-off = Wyłączone

privacy-applies-to-unsandboxed = dotyczy wszystkich aplikacji poza piaskownicą
privacy-app-unsandboxed = Aplikacje poza piaskownicą
privacy-decision-allow = Zezwalaj
privacy-decision-ask = Pytaj
privacy-decision-deny = Nie zezwalaj
privacy-forget = Zapomnij
privacy-group-screen = Udostępnianie ekranu
privacy-reading = Odczytywanie…
privacy-remembered-by = zapamiętane przez { $desktop }
privacy-remote-desktop = Steruje myszą i klawiaturą i widzi ekran
privacy-reset = Resetuj
privacy-screencast = Nagrywa ekran
privacy-screencast-monitor = Nagrywa ekran { $screen }
privacy-screencast-window = Nagrywa okno
privacy-screen-none = Żadna aplikacja nie ma zapamiętanej zgody na udostępnianie ekranu
privacy-screenshot = Robi zrzuty ekranu
privacy-screenshot-allowed = Robi zrzuty ekranu bez pytania
privacy-screenshot-denied = Nie może robić zrzutów ekranu
privacy-store-unavailable = Nie można odczytać, na co pozwolono aplikacjom
privacy-store-unavailable-detail = Magazyn uprawnień (xdg-permission-store, część xdg-desktop-portal) jest niedostępny
settings-pane-privacy = Prywatność

screencast-picker-remember = Zapamiętaj dla { $app }

## Users pane

settings-pane-account = Użytkownicy
settings-account-picture = Obraz
settings-account-picture-detail = Widoczny na ekranie logowania i blokady
settings-account-choose-picture = Wybierz obraz
settings-account-picture-unreadable = Ten plik nie jest obrazem, który Otto potrafi odczytać
settings-account-full-name = Imię i nazwisko
settings-account-name = Nazwa konta
settings-account-type = Typ konta
settings-account-type-administrator = Administrator
settings-account-type-standard = Standardowe
settings-account-no-accountsservice = Nie można tego zmienić tutaj: AccountsService nie działa
settings-account-not-permitted = System nie zezwolił na tę zmianę
settings-group-password = Hasło
settings-account-current-password = Obecne hasło
settings-account-new-password = Nowe hasło
settings-account-confirm-password = Potwierdź nowe hasło
settings-account-change-password = Zmień hasło
settings-account-change-password-ellipsis = Zmień hasło…
settings-account-password-detail = Służy do logowania, odblokowywania ekranu i zatwierdzania zmian
settings-account-password-changing = Zmienianie hasła…
settings-account-password-changed = Hasło zostało zmienione
settings-account-password-missing = Wpisz obecne hasło i nowe hasło
settings-account-password-mismatch = Nowe hasła nie są takie same
settings-account-password-same = Nowe hasło jest takie samo jak obecne
settings-account-password-wrong-current = Obecne hasło jest nieprawidłowe
settings-account-password-failed = Nie udało się zmienić hasła
settings-account-reset-password-ellipsis = Zresetuj hasło…
settings-account-reset-detail = Ustaw nowe hasło dla tego konta
settings-account-working = Oczekiwanie na system…
settings-users-you = { $kind } · Ty
settings-users-reset-title = Zresetuj hasło użytkownika { $name }
settings-users-reset-action = Zresetuj hasło
settings-users-add-title = Dodaj użytkownika
settings-users-add-action = Dodaj użytkownika
settings-users-delete-title = Usunąć użytkownika { $name }?
settings-users-delete-body = Ta osoba nie będzie mogła się już zalogować. Jej katalog domowy zostanie zachowany.
settings-users-delete-action = Usuń użytkownika
settings-users-invalid-name = Nazwy kont zaczynają się od małej litery i zawierają tylko a–z, 0–9, - i _
settings-users-name-taken = Konto o tej nazwie już istnieje
settings-users-password-missing = Wpisz hasło dla konta

## Ustawienia › Dyktowanie

settings-pane-dictation = Dyktowanie
settings-dictation-intro = Mowa wpisywana w pole tekstowe, rozpoznawana na tym komputerze. Ctrl+D dyktuje w launcherze, a Ctrl+Alt+M w innych aplikacjach. Gdy żadne pole tekstowe nie jest aktywne, słowa trafiają do Ask.
settings-dictation-model = Model
settings-dictation-model-missing = { $name } nie jest jeszcze pobrany ({ $size }). Pobierz go, aby zacząć dyktować.
settings-dictation-models = Modele
settings-dictation-models-checking = Sprawdzanie…
settings-dictation-models-unavailable = Usługa mowy otto-stt nie jest zainstalowana albo się nie uruchomiła.
settings-dictation-download = Pobierz
settings-dictation-cancel = Anuluj
settings-dictation-use = Użyj
settings-dictation-remove = Usuń
settings-dictation-show = Pokaż
settings-dictation-hide = Ukryj
settings-dictation-more-models = Więcej modeli: { $count }
settings-dictation-fewer-models = Mniej modeli
settings-dictation-more-models-detail = Do innych języków albo większe i dokładniejsze.
settings-dictation-in-use = W użyciu
settings-dictation-downloading = Pobieranie… { $done } z { $total }
settings-dictation-download-failed = Pobieranie się nie powiodło: { $error }
settings-dictation-language = Język
settings-dictation-language-auto = Automatycznie
settings-dictation-language-detail = Język mówienia. Modele wielojęzyczne rozpoznają go same w trybie Automatycznie.
settings-dictation-sounds = Dźwięki
settings-dictation-sounds-detail = Dźwięk, gdy mikrofon się włącza, i inny, gdy się wyłącza
settings-dictation-caps-lock = Dyktuj klawiszem Caps Lock
settings-dictation-caps-lock-detail = Caps Lock włącza i wyłącza dyktowanie zamiast blokować wielkie litery. Jego lampka świeci, gdy dyktowanie słucha
settings-dictation-caps-lock-remapped = Opcje klawiatury już przypisują klawiszowi Caps Lock inne zadanie, więc zostaje przy nim
settings-dictation-autostart = Uruchamiaj dyktowanie po zalogowaniu
settings-dictation-autostart-detail = Uruchamia otto-dictate razem z sesją, jak górny pasek. Działa od następnego logowania

## Studio — menus and the keyboard shortcuts sheet

studio-menu-file = Plik
studio-menu-edit = Edycja
studio-menu-marks = Oznaczenia
studio-menu-view = Widok
studio-menu-help = Pomoc
studio-close = Zamknij okno
studio-undo = Cofnij
studio-redo = Powtórz
studio-copy = Kopiuj
studio-select-all = Zaznacz wszystko
studio-pen = Wskaż agentowi
studio-show-marks = Pokaż oznaczenia
studio-delete-mark = Usuń ostatnie oznaczenie
studio-zoom-in = Powiększ
studio-zoom-out = Pomniejsz
studio-zoom-fit = Dopasuj do okna
studio-previous-page = Poprzednia strona
studio-next-page = Następna strona
studio-sidebar = Pokaż strony
studio-chat = Pokaż czat
studio-shortcuts = Skróty klawiszowe
studio-sheet-document = Dokument
studio-sheet-chat = Czat
studio-sheet-scroll = Przewijanie
studio-sheet-page = Następny ekran
studio-sheet-ends = Początek i koniec
studio-sheet-zoom-pointer = Powiększ przy wskaźniku
studio-sheet-stop = Odłóż pióro
studio-sheet-send = Wyślij
studio-sheet-dictate = Dyktuj
studio-sheet-stop-agent = Zatrzymaj agenta
studio-sheet-to-document = Wróć do dokumentu
studio-sheet-cmd = Cmd działa wszędzie tam, gdzie Ctrl
# Toggle: the strip of tools that fill in and mark up a PDF, written into
# the file itself.
studio-markup = Narzędzia oznaczeń
# Writes a PDF's form and markup changes over the file.
studio-save = Zapisz
# Saves the PDF under another name or in another folder, and carries on with that file.
studio-save-as = Zapisz jako…
# The save dialog's title.
studio-save-as-title = Zapisz kopię
studio-open-title = Otwórz w Studio
studio-open-filter-all = Obrazy i dokumenty
studio-open-filter-pictures = Obrazy
studio-pick-hint = Wybierz plik do otwarcia
# The line under the file's name in the header: how many pages it has.
studio-subtitle-pages =
    { $count ->
        [one] { $count } strona
        [few] { $count } strony
        [many] { $count } stron
       *[other] { $count } strony
    }
# The same line, while the file holds changes not yet saved.
studio-subtitle-edited = Edytowano
# Asked when a window with unsaved changes is closed. $name is the file's name.
studio-close-title = Zapisać zmiany w „{ $name }”?
studio-close-body = Jeśli ich nie zapiszesz, zmiany zostaną utracone.
studio-close-discard = Nie zapisuj
studio-close-cancel = Anuluj
# Asked when saving would replace changes made to the file by another app
# since it was opened. $name is the file's name.
studio-changed-title = Plik „{ $name }” zmienił się na dysku
studio-changed-body = Zapisanie zastąpi zmiany wprowadzone gdzie indziej.
# Saves over the file anyway, replacing the changes made elsewhere.
studio-changed-overwrite = Zapisz mimo to
# Shown when a PDF's changes couldn't be written; the reason follows on its
# own line. $name is the file's name.
studio-save-failed-title = Nie można zapisać pliku „{ $name }”
studio-save-failed-body = Zapisz kopię w innym miejscu, aby zachować zmiany.
# Deletes the highlight, drawing, text or signature selected on the page.
studio-delete-selection = Usuń zaznaczone
studio-sheet-next-field = Następne pole formularza
# The card a signature is drawn on, once, before it is placed on a PDF.
studio-signature-title = Narysuj podpis
studio-signature-hint = Podpisz nad linią
studio-signature-clear = Wyczyść
studio-signature-cancel = Anuluj
studio-signature-done = Gotowe
studio-menu-markup = Oznaczenia
studio-markup-select = Zaznacz
studio-markup-highlight = Wyróżnij
studio-markup-underline = Podkreśl
studio-markup-strike-out = Przekreśl
studio-markup-draw = Rysuj
studio-markup-text = Tekst
studio-markup-signature = Podpis
studio-new-signature = Narysuj nowy podpis…
studio-signature-from-photo = Zrób zdjęcie…
studio-manage-signatures = Zarządzaj podpisami…
studio-signature-row = Podpis { $number }
studio-photo-title = Podpis ze zdjęcia
studio-photo-hint = Podpisz się na białej kartce i pokaż ją kamerze.
studio-photo-asking = Prośba o dostęp do kamery…
studio-photo-starting = Uruchamianie kamery…
studio-photo-no-camera = Nie znaleziono kamery
studio-photo-refused = Studio nie może używać kamery
studio-photo-failed = Kamera przestała działać
studio-photo-picture-failed = Nie udało się otworzyć tego obrazu
studio-photo-result-empty = Tu pojawi się twój podpis
studio-photo-contrast = Kontrast
studio-photo-choose = Wybierz obraz…
studio-photo-use = Użyj
studio-photo-open-title = Wybierz obraz z podpisem
studio-manage-title = Twoje podpisy
studio-manage-empty = Nie ma jeszcze podpisów
studio-manage-delete = Usuń

## Network: the top bar's indicator, its password dialog, and the Settings pane

settings-pane-network = Sieć
settings-network-reading = Odczytywanie sieci…
settings-network-unavailable = NetworkManager nie działa
settings-network-unavailable-detail = Otto pokazuje i zmienia sieć przez NetworkManager. Uruchom go albo użyj narzędzi swojej usługi sieciowej.
settings-network-wifi = Wi-Fi
settings-network-wifi-hard-blocked = Wyłączone przełącznikiem sieci bezprzewodowej w komputerze
settings-network-wifi-soft-blocked = Wyłączone przez tryb samolotowy. Włączenie Wi-Fi go kończy.
settings-network-current = Sieć
settings-network-not-connected = Brak połączenia
settings-show-network = Pokazuj stan sieci na górnym pasku
settings-show-sound = Pokazuj dźwięk na górnym pasku
settings-group-network-status = Stan
settings-group-network-known = Znane sieci
settings-network-kind-wifi = Wi-Fi
settings-network-kind-ethernet = Ethernet
settings-network-kind-vpn = VPN
settings-network-state-connected = Połączono
settings-network-state-connecting = Łączenie…
settings-network-state-disconnecting = Rozłączanie…
settings-network-state-disconnected = Brak połączenia
settings-network-state-unplugged = Kabel odłączony
settings-network-state-off = Wyłączone
settings-network-state-failed = Nie połączono
settings-network-ipv4 = Adres IPv4
settings-network-router = Router
settings-network-dns = Serwery DNS
settings-network-ipv6 = Adres IPv6
settings-network-hardware-address = Adres sprzętowy
settings-network-limited = Połączono, ale internet jest nieosiągalny. W przeglądarce może czekać strona logowania.
settings-network-known-none = Brak zapisanych sieci
settings-network-known-detail = Łącz automatycznie
settings-network-known-in-use = W użyciu · Łącz automatycznie
settings-network-forget = Zapomnij
settings-group-network-connection = Połączenie
settings-network-signal = Sygnał
settings-network-signal-weak = Słaby
settings-network-signal-fair = Średni
settings-network-signal-good = Dobry
settings-network-signal-excellent = Doskonały
settings-network-band = Pasmo
settings-network-band-value = { $band }, kanał { $channel }
settings-network-link-rate = Szybkość łącza
settings-network-security = Zabezpieczenia
settings-network-security-open = Brak
settings-network-security-wpa2 = WPA2 Personal
settings-network-security-wpa3 = WPA3 Personal
settings-network-security-enterprise = WPA Enterprise
settings-network-bssid = Punkt dostępu
settings-group-network-tcpip = TCP/IP — { $name }
settings-group-network-options = Opcje — { $name }
settings-network-mac-wifi = Prywatny adres Wi-Fi
settings-network-mac-wired = Prywatny adres
settings-network-mac-off = Wyłączony
settings-network-mac-stable = Stały dla tej sieci
settings-network-mac-random = Zmienia się z czasem
settings-network-mac-unset = Domyślny
settings-network-mac-preserve = Taki, jaki ma urządzenie
settings-network-mac-detail = Działa od następnego połączenia
settings-network-metered = Połączenie taryfowe
settings-network-metered-detail = Aplikacje, które to sprawdzają, wstrzymują duże pobrania
settings-network-metered-auto = Automatycznie
settings-network-metered-on = Włączone
settings-network-metered-off = Wyłączone
settings-network-metered-now = Taryfowe
settings-network-metered-yes = Tak
settings-network-metered-guessed = Tak (przypuszczalnie)
settings-network-password = Hasło
settings-network-password-show = Pokaż…
settings-network-password-detail = Zobacz je albo udostępnij kodem QR
settings-network-password-reading = Odczytywanie hasła…
settings-network-password-not-stored = Hasło nie jest zapisane z tą siecią, więc nie można go pokazać
settings-network-password-enterprise = Ta sieć loguje się kontem, więc nie ma hasła do udostępnienia
settings-network-password-denied = Brak zgody na odczytanie hasła tej sieci
settings-network-share-body = Skieruj aparat telefonu na kod, aby dołączyć do tej sieci.
settings-network-share-open = Ta sieć nie ma hasła. Skieruj aparat telefonu na kod, aby do niej dołączyć.
settings-network-share-too-long = Nazwa i hasło są za długie, by zmieścić się w kodzie.
settings-network-share-done = Gotowe
settings-network-settings-for = Ustawienia dla
settings-network-configure-ipv4 = Konfiguruj IPv4
settings-network-configure-ipv6 = Konfiguruj IPv6
settings-network-method-dhcp = Automatycznie (DHCP)
settings-network-method-auto = Automatycznie
settings-network-method-dhcp-only = Automatycznie, tylko DHCP
settings-network-method-manual = Ręcznie
settings-network-method-link-local = Tylko link-local
settings-network-method-shared = Udostępniaj to połączenie
settings-network-method-off = Wyłączone
settings-network-router-v6 = Router IPv6
settings-network-address-detail-v4 = Z prefiksem, np. 192.168.1.20/24
settings-network-address-detail-v6 = Z prefiksem, np. fd00::20/64
settings-group-network-dns = DNS
settings-network-dns-auto = Automatyczny DNS
settings-network-dns-auto-detail = Pytaj też serwery oferowane przez sieć
settings-network-dns-detail = Pytane jako pierwsze. Kilka oddziel przecinkami.
settings-network-dns-search = Domeny wyszukiwania
settings-network-dns-search-detail = Dodawane do nazw bez kropki. ~domena tylko kieruje.
settings-network-dns-in-use = Używane serwery
settings-network-changes = Zmiany
settings-network-revert = Przywróć
settings-network-apply = Zastosuj
settings-network-unsaved = Jeszcze nie zastosowano
settings-network-applying = Stosowanie…
settings-network-apply-failed = NetworkManager odrzucił zmianę: { $reason }
settings-network-error-no-address = { $family } ma ustawienie Ręcznie, ale nie ma adresu.
settings-network-error-bad-address = { $family }: „{ $value }” nie jest adresem z prefiksem.
settings-network-error-bad-router = { $family }: „{ $value }” nie jest adresem routera.
settings-network-error-address-v4 = Adres IPv4 nie jest jeszcze kompletny.
settings-network-error-address-v6 = Adres IPv6 nie jest jeszcze kompletny.
settings-network-error-bad-dns = „{ $value }” nie jest adresem serwera DNS.
settings-network-error-bad-domain = „{ $value }” nie jest nazwą domeny.
settings-network-ethernet-no-profile = Nie zapisano jeszcze połączenia przewodowego. Po podłączeniu kabla NetworkManager je utworzy.
settings-group-network-vpn = VPN
settings-network-vpn-none = Brak połączeń VPN
settings-network-vpn-add = Dodaj VPN
settings-network-vpn-add-detail = Plik .conf WireGuard lub .ovpn OpenVPN
settings-network-vpn-import = Importuj…
settings-network-vpn-import-title = Importuj VPN
settings-network-vpn-import-filter = Konfiguracje VPN
settings-network-vpn-import-unknown = Można importować tylko pliki .conf WireGuard i .ovpn OpenVPN
settings-network-vpn-import-failed = Nie zaimportowano: { $reason }
settings-network-vpn-import-no-nmcli = Nie zaimportowano: nmcli nie jest zainstalowany
bar-network-wifi = Wi-Fi
bar-network-wifi-hard-blocked = Wi-Fi — wyłączone przełącznikiem sieci bezprzewodowej
bar-network-wifi-soft-blocked = Wyłączone przez tryb samolotowy
bar-network-connecting = { $name } — łączenie…
bar-network-secured = Zabezpieczona
bar-network-joining = Łączenie…
bar-network-join-failed = Nie udało się połączyć
bar-network-none-found = Nie znaleziono sieci
bar-network-other = Inne sieci
bar-network-ethernet-connected = Ethernet — połączono
bar-network-ethernet-connecting = Ethernet — łączenie…
bar-network-ethernet-unplugged = Ethernet — kabel odłączony
bar-network-ethernet-disconnected = Ethernet — brak połączenia
bar-network-disconnect = Rozłącz z „{ $name }”
bar-network-settings = Ustawienia sieci…
bar-network-join-other = Dołącz do innej sieci…
bar-network-ethernet-connected-speed = Ethernet — połączono, { $speed }
bar-network-channel = kanał { $channel }

## Top bar — sound
##
## The speaker in the top bar and the menu under it.

# Captions over the menu's groups: where sound plays, where it is recorded
# from, and the apps playing.
bar-sound-output = Wyjście
bar-sound-input = Wejście
bar-sound-apps = Aplikacje
# Screen-reader names of the sliders. $app is an app's name, e.g. Firefox.
bar-sound-output-volume = Głośność wyjścia
bar-sound-input-volume = Głośność wejścia
bar-sound-app-volume = Głośność: { $app }
# Screen-reader names of the round mute buttons beside the sliders.
bar-sound-mute-output = Wycisz wyjście
bar-sound-mute-input = Wycisz wejście
bar-sound-mute-app = Wycisz: { $app }
bar-sound-app-output-default = Domyślne
bar-sound-app-follow-default = Zgodnie z domyślnym
bar-sound-app-output = Wyjście: { $app }
# Beside each output and input, in the shortcut column: what kind of device
# it is. Virtual is one made in software, such as a mix or an effect.
bar-sound-kind-bluetooth = Bluetooth
bar-sound-kind-usb = USB
bar-sound-kind-hdmi = HDMI
bar-sound-kind-virtual = Wirtualne
bar-sound-kind-built-in = Wbudowane
bar-sound-kind-airplay = AirPlay
# The menu's last row, which opens the Mixer app.
bar-sound-open-mixer = Otwórz mikser…
bar-sound-recording = Nagrywanie
bar-sound-recording-stop-dictation = Zatrzymaj dyktowanie
bar-sound-recording-dictation-settings = Ustawienia dyktowania…
# What a screen reader calls the indicator. $percent is a whole number and
# $device the output's name.
bar-sound-label = Dźwięk, { $percent }%, { $device }
bar-sound-label-muted = Dźwięk wyciszony, { $device }
bar-sound-label-none = Dźwięk, brak wyjścia
bar-sound-label-recording = Mikrofon używany przez { $apps }
bar-join-title = Dołącz do „{ $name }”
bar-join-body = Wpisz hasło do tej sieci Wi-Fi.
bar-join-body-wep = Wpisz klucz WEP do tej sieci Wi-Fi.
bar-join-body-retry = Hasło nie zostało przyjęte. Wpisz je ponownie.
bar-join-hidden-title = Dołącz do ukrytej sieci
bar-join-hidden-body = Wpisz nazwę sieci i wybierz jej zabezpieczenia.
bar-join-name = Nazwa sieci
bar-join-password = Hasło
bar-join-show-password = Pokaż hasło
bar-join-security-none = Brak
bar-join-cancel = Anuluj
bar-join-join = Dołącz
bar-network-label-disconnected = Sieć: brak połączenia
bar-network-label-off = Sieć: Wi-Fi wyłączone
bar-network-label-hard-blocked = Sieć: Wi-Fi wyłączone przełącznikiem sieci bezprzewodowej
bar-network-label-connecting = Sieć: łączenie
bar-network-label-wired = Sieć: przewodowa, połączono
bar-network-label-wifi = Wi-Fi: połączono z { $name }, sygnał { $signal }
bar-network-label-limited = { $state }, brak internetu
bar-network-signal-weak = słaby
bar-network-signal-fair = średni
bar-network-signal-good = dobry
bar-network-signal-excellent = doskonały
schema-topbar-show-network-label = Pokazuj stan sieci
schema-topbar-show-network-description = Wskaźnik Wi-Fi i sieci przewodowej na górnym pasku, z menu do łączenia z siecią. Widoczny tam, gdzie działa NetworkManager.
schema-topbar-show-sound-label = Pokazuj dźwięk
schema-topbar-show-sound-description = Ikona głośnika na górnym pasku, z menu głośności, wyjścia i wejścia oraz aplikacji, które odtwarzają dźwięk. Widoczna tam, gdzie działa PipeWire.
schema-topbar-show-notifications-label = Pokaż powiadomienia
schema-topbar-show-notifications-description = Dzwonek na górnym pasku z menu trybu Nie przeszkadzać i ustawień powiadomień.
schema-notifications-do-not-disturb-label = Nie przeszkadzać
schema-notifications-do-not-disturb-description = Nowe powiadomienia trafiają na stos bez otwierania, z wyjątkiem pilnych.

## otto-mixer: the PipeWire graph as a patchbay (Graph), and the sound
## server's rate and buffer size (Engine). A card is about 220 px wide; the
## toolbar and the banner share one line with their buttons.

audio-title = Mikser
audio-window-title = Mikser Otto — { $pane }
audio-pane-graph = Graf
audio-pane-engine = Silnik
audio-no-server-title = Serwer dźwięku nie działa
audio-no-server-body = Mikser połączy się, gdy tylko uruchomi się PipeWire.
audio-no-server-start = Uruchom PipeWire
audio-graph-empty = Brak elementów dla tych filtrów
audio-filter-audio = Audio
audio-filter-midi = MIDI
audio-filter-video = Wideo
# Zooms the canvas so every card is in view.
audio-fit = Dopasuj
# The toolbar's key to the wires: solid ones are kept by the audio service.
audio-legend-saved = Zapisane
audio-legend-unsaved = Niezapisane
# Headings over the canvas's default columns.
audio-column-sources = Źródła
audio-column-between = Efekty i urządzenia wirtualne
audio-column-destinations = Cele
audio-column-midi-video = MIDI i wideo
# The title bar's readout of the engine, e.g. "48 kHz · 256 · 5.3 ms".
audio-readout = { $rate } · { $frames } · { $ms } ms
# Saves every link on the canvas so the audio service puts them back.
audio-save-routing = Zapisz routing
# On the selected wire.
audio-save-link = Zapisz połączenie
audio-forget-link = Zapomnij
audio-remove-link = Usuń
audio-service-down = Zapisane połączenia nie są utrzymywane, gdy usługa audio jest wyłączona.
audio-service-start = Uruchom usługę
# The sidebar's foot: whether the audio service is keeping saved links.
audio-service-on = Usługa audio działa
audio-service-off = Usługa audio jest wyłączona
# What a card stands for, under its name.
audio-role-playing = Odtwarza dźwięk
audio-role-recording = Nagrywa
audio-role-output-device = Urządzenie wyjściowe
audio-role-input-device = Urządzenie wejściowe
audio-role-virtual-output = Wirtualne wyjście
audio-role-virtual-input = Wirtualne wejście
audio-role-airplay = Głośnik AirPlay
audio-role-duplex = Wejście i wyjście
audio-role-midi = MIDI
audio-role-video = Wideo
audio-role-other = Inne
# A folded row with more channels than fit, e.g. "8 channels".
audio-channels = { $count ->
    [one] { $count } kanał
    [few] { $count } kanały
    [many] { $count } kanałów
   *[other] { $count } kanału
}
# A sink's monitor ports folded into one row, e.g. "Monitor FL FR".
audio-monitor = Monitor { $channels }
audio-state-running = Działa
audio-state-idle = Bezczynny
audio-state-suspended = Wstrzymany
audio-state-error = Błąd
audio-state-creating = Uruchamianie
audio-detail-app = Aplikacja
audio-detail-class = Klasa multimediów
audio-detail-state = Stan
# How saved links name this node across plugs and restarts.
audio-detail-identity = Zapisany jako
# Over the details panel's name.
audio-detail-selected = Wybrano
audio-detail-format = Format
audio-detail-latency = Opóźnienie
audio-detail-delay = Przesunięcie
# A channel count in the format, e.g. "F32 · 48 kHz · 2 ch".
audio-detail-channels = { $count ->
    [one] { $count } kanał
    [few] { $count } kanały
    [many] { $count } kanałów
   *[other] { $count } kanału
}
audio-detail-links = Połączenia
audio-detail-no-links = Brak połączeń
# A connection the audio service keeps.
audio-detail-saved = Zapisane
# Saves one connection, from the details panel.
audio-save = Zapisz
# Connections past the ones listed, e.g. "3 more".
audio-detail-more-links = Jeszcze { $count }
# The node's raw PipeWire properties, folded away, e.g. "Properties (42)".
audio-detail-properties-count = Właściwości ({ $count })
audio-engine-title = Silnik
audio-engine-rate = Częstotliwość próbkowania
audio-engine-rate-auto = { $rate }, wybrana przez silnik
audio-engine-rate-forced = { $rate }, ustawiona tutaj
# Lets the engine pick the value itself.
audio-engine-auto = Automatycznie
# A sample rate, e.g. "48 kHz" or "44.1 kHz".
audio-khz = { $value } kHz
audio-engine-quantum = Rozmiar bufora
# Under the buffer tiles, e.g. "Default 1024, from 32 to 2048 frames".
audio-engine-quantum-range-short = Domyślnie { $default }, od { $min } do { $max } ramek
audio-engine-intro = Jak często działa serwer dźwięku i ile dźwięku przetwarza za każdym razem.
audio-engine-latency-now = Bieżące opóźnienie
# e.g. "256 frames at 48000 Hz"
audio-engine-frames-at = { $frames ->
    [one] { $frames } ramka przy { $rate } Hz
    [few] { $frames } ramki przy { $rate } Hz
    [many] { $frames } ramek przy { $rate } Hz
   *[other] { $frames } ramki przy { $rate } Hz
}
# A value forced in this app rather than left to the engine.
audio-engine-set-here = Ustawione tutaj
audio-engine-rate-note = Strumienie o innej częstotliwości są przepróbkowywane.
# Milliseconds, alone after a large number, and with one.
audio-ms = ms
audio-ms-value = { $ms } ms
# A rate in a tight control, e.g. "48k" or "44.1k".
audio-khz-short = { $value }k
audio-engine-reset = Resetuj
audio-engine-note = Zmiany działają od razu. Usługa audio przywraca je po ponownym uruchomieniu serwera dźwięku.
audio-pane-devices = Urządzenia
audio-devices-title = Urządzenia
audio-devices-intro = Zmiany działają od razu, a serwer dźwięku je zapamiętuje.
audio-devices-empty = Brak urządzeń dźwiękowych
# Row labels on a device's card.
audio-devices-profile = Profil
audio-devices-codec = Kodek
audio-devices-output-port = Port wyjściowy
audio-devices-input-port = Port wejściowy
# Where the device's volume is set: on its own hardware mixer, or in software.
audio-devices-volume = Regulacja głośności
audio-devices-volume-hardware = Sprzętowa
audio-devices-volume-software = Programowa
# When output and input differ, e.g. "Output: Hardware · Input: Software".
audio-devices-volume-output = Wyjście: { $control }
audio-devices-volume-input = Wejście: { $control }
# A port with nothing plugged in, e.g. "Headphones (unplugged)".
audio-devices-unplugged = { $port } (odłączone)
# Under a Bluetooth device's codecs.
audio-devices-codec-note = Zmiana kodeka na chwilę przerywa dźwięk.
# Beside a device's name: the channels it records and plays now, e.g. "2 in · 2 out".
audio-devices-inputs = { $count } wej.
audio-devices-outputs = { $count } wyj.
# Beside a device's name when its profile is Off.
audio-devices-off = Wył.
# What a device is, under its name.
audio-devices-kind-bluetooth = Urządzenie Bluetooth
audio-devices-kind-bluetooth-headphones = Słuchawki Bluetooth
audio-devices-kind-bluetooth-headset = Zestaw słuchawkowy Bluetooth
audio-devices-kind-bluetooth-speaker = Głośnik Bluetooth
audio-devices-kind-usb = Audio USB
audio-devices-kind-built-in = Wbudowane audio
audio-devices-kind-other = Karta dźwiękowa

# The AirPlay speakers card under the device cards: a switch that has the
# audio service look for AirPlay speakers on the network.
audio-airplay-title = Głośniki AirPlay
audio-airplay-intro = Odtwarzanie na głośnikach i odbiornikach AirPlay w sieci.
audio-airplay-service-down = Głośniki AirPlay pojawiają się tylko wtedy, gdy działa usługa audio.
# { $package } is a package name, such as pipewire-zeroconf.
audio-airplay-missing-module = AirPlay wymaga pakietu { $package }, który nie jest zainstalowany.
# The command is typed as is; keep it untranslated.
audio-airplay-missing-avahi = AirPlay potrzebuje Avahi, aby znaleźć głośniki. Włącz poleceniem: systemctl enable --now avahi-daemon
audio-airplay-searching = Szukanie głośników w sieci…
# Beside a speaker that's playing now; the others say audio-airplay-tag.
audio-airplay-playing = Odtwarza
audio-airplay-tag = AirPlay
audio-airplay-delay = Głośniki AirPlay grają z opóźnieniem około 2 sekund, więc nie są zsynchronizowane z wideo.
# The value of the Delay fact in the Graph's details panel.
audio-airplay-delay-short = Około 2 s, przez sieć

## otto-mixer — Virtual devices: outputs, inputs and loopbacks the audio
## service makes. The cards are about 260 px wide; the form's labels sit in a
## column of about 78 px.

audio-pane-virtual = Urządzenia wirtualne
audio-virtual-title = Urządzenia wirtualne
audio-virtual-intro = Wyjścia, wejścia i pętle tworzone przez usługę audio. Aplikacje widzą je jak każde inne urządzenie.
audio-virtual-service-down = Urządzenia wirtualne istnieją tylko wtedy, gdy działa usługa audio.
audio-virtual-new-heading = Nowe urządzenie wirtualne
audio-virtual-name = Nazwa
# Greyed out in the empty name field.
audio-virtual-name-placeholder = Miks do streamu, Wejście rozmów…
audio-virtual-kind = Rodzaj
audio-virtual-channels = Kanały
audio-virtual-add = Dodaj
audio-virtual-kind-output = Wyjście
audio-virtual-kind-input = Wejście
# Plays what reaches its input straight out of its output.
audio-virtual-kind-loopback = Pętla
audio-virtual-about-output = Aplikacje odtwarzają do niego jak do głośnika. To, co odtwarzają, wychodzi przez jego monitor, by inna aplikacja mogła to nagrać.
audio-virtual-about-input = Aplikacje nagrywają z niego jak z mikrofonu. W widoku Graf można do niego podłączyć cokolwiek.
audio-virtual-about-loopback = Przekazuje wejście prosto na wyjście. Na początku jest niepołączona: obie strony łączy się w widoku Graf.
# Channel layouts. 5.1 and 7.1 are surround layouts; keep the numbers.
audio-virtual-mono = Mono
audio-virtual-stereo = Stereo
audio-virtual-quad = Quad
audio-virtual-surround-51 = 5.1
audio-virtual-surround-71 = 7.1
audio-virtual-made-heading = Urządzenia
audio-virtual-none = Nie ma jeszcze urządzeń wirtualnych
# Under a device's name, e.g. "Output · Stereo".
audio-virtual-card-kind = { $kind } · { $channels }
# The service runs but the device has not appeared yet.
audio-virtual-state-waiting = Tworzenie
audio-virtual-state-no-service = Powstanie po uruchomieniu usługi audio
audio-virtual-rename = Zmień nazwę
audio-virtual-remove = Usuń
audio-virtual-save-name = Zapisz
audio-virtual-cancel = Anuluj
# Example devices the offscreen preview shows when none are saved.
audio-virtual-sample-output = Miks do streamu
audio-virtual-sample-input = Wejście rozmów
audio-virtual-sample-loopback = Odsłuch mikrofonu

# The Graph section's view switch, in its toolbar: cards and wires, a grid
# of sources against destinations, or one row per path the sound takes.
audio-view-patchbay = Patchbay
audio-view-matrix = Macierz
audio-view-lanes = Ścieżki
# The matrix's top-left corner: rows are where sound comes from, columns
# where it goes.
audio-matrix-corner = Skąd ↓ · Dokąd →
# Over the Lanes view, which shows links but does not make them.
audio-lanes-note = Każda ścieżka śledzi dźwięk od miejsca, w którym się zaczyna, do miejsca, w którym się kończy. Połączenia tworzy się w widoku Patchbay lub Macierz.
audio-lanes-empty = Przy tych filtrach nic nie jest połączone
## otto-mixer — Effects: equalisers, limiters, compressors and noise
## suppression the audio service hosts, each sitting on a device. The list
## beside the editor is about 230 px wide; band cards are about 130 px wide.

audio-pane-effects = Efekty
audio-effects-service-down = Efekty istnieją tylko wtedy, gdy działa usługa audio.
# List headings, shown in small capitals.
audio-effects-outputs = Efekty wyjścia
audio-effects-inputs = Efekty wejścia
audio-effects-none = Jeszcze brak
audio-effects-new = Nowy efekt
# Under an effect's name in the list, e.g. "Equaliser · Headphones".
audio-effects-caption = { $kind } · { $place }
# The list caption of an effect that is switched off.
audio-effects-caption-off = { $caption } · Wył.
# Where an effect that sits on another effect is, e.g. "after Headphone EQ".
audio-effects-after = po { $name }
audio-effects-kind-equaliser = Korektor
audio-effects-kind-limiter = Limiter
audio-effects-kind-compressor = Kompresor
audio-effects-kind-noise = Tłumienie szumów
audio-effects-about-equaliser = Kształtuje dźwięk za pomocą maksymalnie dziesięciu pasm lub profilu słuchawek z AutoEQ.
audio-effects-about-limiter = Utrzymuje szczyty poniżej pułapu, aby nic nie było głośniejsze niż ustawiony poziom.
audio-effects-about-compressor = Wyrównuje głośne i ciche fragmenty, dla równego odsłuchu.
audio-effects-about-noise = Usuwa szum tła z głosu. Do mikrofonów.
audio-effects-kind-voice = Czyszczenie głosu
audio-effects-about-voice = Usuwa to, co grają głośniki, by rozmówcy nie słyszeli siebie, a do wyboru także stały szum, stukanie klawiatury, dudnienie i nierówną głośność. Dla mikrofonów.
audio-effects-kind-speaker = Korekcja głośników
audio-effects-about-speaker = Dostraja głośniki plikiem odpowiedzi impulsowej, jak strojenie dostarczane przez producenta laptopa. Może najpierw obciąć niskie tony.
# A kind whose plugin is missing, in the new effect form. $package is a
# distribution package name; keep it as it is.
audio-effects-missing = Wymaga pakietu { $package }, który nie jest zainstalowany
# Over an effect whose plugin is missing.
audio-effects-missing-made = Ten efekt wymaga pakietu { $package }, który nie jest zainstalowany, więc usługa audio nie może go utworzyć.
audio-effects-new-heading = Nowy efekt
# Whether the effect is for what plays (output) or what is recorded (input).
audio-effects-side = Dla
audio-effects-side-output = Wyjście
audio-effects-side-input = Wejście
# The device the new effect sits on.
audio-effects-device = Urządzenie
audio-effects-no-device = Brak urządzenia
audio-effects-add = Dodaj efekt
audio-effects-cancel = Anuluj
# Beside the switch that turns the effect on and off.
audio-effects-on = Wł.
audio-effects-remove = Usuń
audio-effects-import = Importuj
# The equaliser's preset pop-up, showing the preset last applied.
audio-effects-preset-custom = Własne
audio-effects-preset-flat = Płaskie
audio-effects-preset-import = Importuj plik AutoEQ…
# A preset imported from an AutoEQ file named after the headphones.
audio-effects-preset-autoeq = { $name } (AutoEQ)
audio-effects-import-title = Importuj profil AutoEQ
# File dialog filters.
audio-effects-import-filter = Profile AutoEQ (ParametricEQ.txt)
audio-effects-import-all = Wszystkie pliki
audio-effects-imported =
    { $count ->
        [one] Zaimportowano jedno pasmo.
        [few] Zaimportowano { $count } pasma.
        [many] Zaimportowano { $count } pasm.
       *[other] Zaimportowano { $count } pasma.
    }
audio-effects-imported-skipped =
    { $count ->
        [one] Zaimportowano jedno pasmo
        [few] Zaimportowano { $count } pasma
        [many] Zaimportowano { $count } pasm
       *[other] Zaimportowano { $count } pasma
    }; { $skipped ->
        [one] pominięto jeden filtr.
        [few] pominięto { $skipped } filtry.
        [many] pominięto { $skipped } filtrów.
       *[other] pominięto { $skipped } filtra.
    }
audio-effects-import-failed = Ten plik nie jest profilem AutoEQ ParametricEQ.
audio-effects-import-unreadable = Nie udało się odczytać tego pliku.
# The first step of the chain line when nothing plays through the effect.
audio-effects-chain-no-apps = Brak aplikacji
# Heading of the frequency response curve, in small capitals.
audio-effects-response = Charakterystyka
# The gain applied before the bands.
audio-effects-preamp = Przedwzmacniacz
audio-effects-band = Pasmo { $number }
audio-effects-band-low-shelf = Półka dolna
audio-effects-band-peak = Szczyt
audio-effects-band-high-shelf = Półka górna
audio-effects-band-low-pass = Dolnoprzepustowy
audio-effects-band-high-pass = Górnoprzepustowy
# Band card rows: frequency, gain and Q (the band's width). Keep them short.
audio-effects-freq = Częst.
audio-effects-gain = Wzm.
audio-effects-q = Q
audio-effects-add-band = Dodaj pasmo
audio-effects-hint = Przeciągnięcie punktu na krzywej przesuwa pasmo, a przewijanie nad nim zmienia jego szerokość. Wartość zmienia się, przeciągając ją w bok. Każdą zmianę słychać od razu.
# Units. $value is already formatted, with its sign.
audio-effects-db = { $value } dB
audio-effects-hz = { $value } Hz
audio-effects-khz = { $value } kHz
audio-effects-seconds = { $value } s
# A compression ratio, e.g. "4.0:1".
audio-effects-ratio = { $value }:1
audio-effects-percent = { $value } %
audio-effects-param-input-gain = Wzmocnienie wejścia
audio-effects-param-limit = Pułap
audio-effects-param-release = Zwolnienie
audio-effects-param-threshold = Próg
audio-effects-param-ratio = Współczynnik
audio-effects-param-attack = Atak
audio-effects-param-knee = Kolano
audio-effects-param-makeup = Wzmocnienie wyrównawcze
# How sure noise suppression must be that it hears a voice before it lets
# sound through.
audio-effects-param-voice-threshold = Próg głosu
# How long sound keeps going through after the voice stops.
audio-effects-param-grace = Podtrzymanie
audio-effects-param-strength = Siła
audio-effects-param-rumble = Usuń dudnienie
audio-effects-param-auto-gain = Wyrównaj głośność
audio-effects-param-clicks = Kliknięcia klawiatury
audio-effects-level-in = Mikrofon
audio-effects-level-out = Oczyszczony
audio-effects-listen = Odsłuchaj
audio-effects-listen-hint = Użyj słuchawek, inaczej mikrofon słyszy sam siebie
# Noise suppression's Cleaned row: whether it lets the mic through.
audio-effects-gate-open = Mikrofon otwarty
audio-effects-gate-closed = Wyciszony
# Tips under the noise suppression and voice cleanup controls.
audio-effects-hint-strength = Zmniejsz ją, żeby wpuścić trochę dźwięku pokoju, jeśli głos brzmi zbyt sztucznie.
audio-effects-hint-threshold = Jak bardzo musi być pewny, że mówisz, zanim otworzy mikrofon. Bądź cicho i podnoś go, aż przy Oczyszczony pojawi się Wyciszony; obniż go, jeśli ucina twoje pierwsze słowa.
audio-effects-hint-grace = Jak długo mikrofon zostaje otwarty, gdy przestaniesz mówić. Zwiększ je, jeśli ucina końcówki słów.
audio-effects-hint-cleaned = Szara część to usunięty dźwięk.
# Example effects the offscreen preview shows when none are saved.
audio-effects-sample-eq = EQ słuchawek
audio-effects-sample-mic = Czyszczenie mikrofonu
audio-effects-sample-preset = WH-1000XM5 (AutoEQ)
# Speaker correction: the impulse response file it plays through, and
# Choose File… to pick one.
audio-effects-impulse = Odpowiedź impulsowa
audio-effects-impulse-none = Jeszcze brak, dźwięk przechodzi bez zmian
audio-effects-choose-file = Wybierz plik…
audio-effects-impulse-title = Wybierz odpowiedź impulsową
# File dialog filter.
audio-effects-impulse-filter = Odpowiedzi impulsowe (.irs, .wav, .flac)
audio-effects-impulse-failed = Nie udało się skopiować tej odpowiedzi impulsowej.
# $file is the impulse response's file name.
audio-effects-impulse-gone = Brak pliku { $file } w folderze danych Otto, więc usługa audio nie może utworzyć tego efektu. Wybierz plik ponownie.
# A switch and a frequency slider: sound below the frequency is cut.
audio-effects-param-highpass = Obetnij niskie poniżej
audio-effects-param-output-gain = Wzmocnienie wyjścia
# Importing an EasyEffects output preset into a speaker correction.
audio-effects-import-easyeffects = Importuj preset EasyEffects…
audio-effects-easyeffects-title = Importuj preset EasyEffects
# File dialog filter.
audio-effects-easyeffects-filter = Presety EasyEffects (.json)
audio-effects-easyeffects-failed = Ten plik nie jest presetem wyjścia EasyEffects ze splotem.
# $file is the impulse response the preset names.
audio-effects-easyeffects-find-kernel = Odpowiedzi impulsowej presetu, { $file }, nie ma obok niego. Wybierz ją, aby dokończyć import.
audio-effects-easyeffects-stopped = Import przerwany: preset potrzebuje swojej odpowiedzi impulsowej.
audio-effects-easyeffects-imported = Zaimportowano preset z plikiem { $file }.
audio-effects-easyeffects-imported-limiter = Zaimportowano preset z plikiem { $file } i dodano za nim limiter.
# $imported is one of the two lines above; $skipped lists the preset's
# effects this one doesn't do, from the names below.
audio-effects-easyeffects-skipped = { $imported } Pominięto: { $skipped }.
audio-effects-ee-bass-enhancer = wzmacniacz basu
audio-effects-ee-multiband-compressor = kompresor wielopasmowy
audio-effects-ee-stereo-tools = narzędzia stereo
audio-effects-ee-limiter = limiter
audio-effects-ee-filter = filtr

audio-pane-mixer = Mikser
audio-pane-status = Stan
audio-sidebar-advanced = Zaawansowane
audio-status-line-on = Usługa dźwięku włączona
audio-status-line-off = Usługa dźwięku wyłączona
audio-status-short-device-missing = { $device } nie jest podłączone
audio-status-short-no-output = { $app } nie ma wyjścia
audio-status-short-dropouts = Przerwy na { $device }
audio-status-short-clipping = { $name } przesterowuje
audio-status-line-more = { $first } +{ $count }
audio-kind-hdmi = HDMI
audio-kind-virtual = Wirtualne
audio-mixer-title = Mikser
audio-mixer-intro = Gdzie gra dźwięk, jak głośno i które aplikacje go używają.
audio-mixer-service-down = Reguły aplikacji i ściszanie podczas rozmów działają tylko, gdy działa usługa audio.
audio-mixer-outputs = Wyjścia
audio-mixer-apps = Grające aplikacje
audio-mixer-inputs = Wejścia
audio-mixer-calls-heading = Podczas rozmów
audio-mixer-no-tuning = Bez strojenia
audio-mixer-tuning-off = { $name } (wyłączone)
audio-mixer-used-by = Używa: { $apps }
audio-mixer-not-used = Żadna aplikacja z niego nie nagrywa
audio-mixer-no-outputs = Nie znaleziono wyjść
audio-mixer-no-inputs = Nie znaleziono wejść
audio-mixer-nothing-playing = Teraz nic nie gra.
audio-mixer-follow-default = Jak domyślne
audio-mixer-default-output = Domyślne ({ $name })
audio-mixer-always-here = Zawsze graj { $app } tutaj
audio-mixer-calls-lower = Gdy aplikacja używa mikrofonu, ścisz inne aplikacje do
audio-status-title = Stan
audio-effects-not-in-use = Nieużywany
audio-devices-details = Profil, kodek i porty
audio-devices-sound = Dźwięk
audio-devices-sound-intro = Jak brzmi to wyjście, dla każdej aplikacji, która na nim gra.
audio-devices-tuning = Strojenie
audio-devices-compare = Porównaj
audio-devices-loudness = Głośność
audio-devices-protect = Chroń przed przesterowaniem
audio-devices-tuning-none = Brak
audio-devices-tuning-edit = Edytuj…
audio-devices-tuning-new = Nowy korektor
audio-devices-tuning-new-name = EQ { $device }
audio-devices-compare-off = Wyłączone
audio-devices-compare-on = Strojone
audio-devices-bt-title = Najlepszy dźwięk czy mikrofon
audio-devices-bt-about = Przez Bluetooth słuchawki dają najlepszy dźwięk tylko z wyłączonym mikrofonem. Profil zestawu słuchawkowego włącza mikrofon, ale dźwięk spada do jakości rozmowy.
audio-devices-bt-best = Najlepszy dźwięk
audio-devices-bt-headset = Zestaw z mikrofonem
audio-devices-bt-switch = Przełącz na zestaw, gdy rozmowa potrzebuje mikrofonu, a potem z powrotem
audio-status-intro = Co wymaga uwagi i dokąd teraz idzie dźwięk.
audio-status-worth-a-look = Warto sprawdzić
audio-status-nothing = Nic nie wymaga uwagi.
audio-status-playing = Teraz gra
audio-status-facts = Fakty
audio-status-service-off = Usługa audio jest wyłączona, więc reguły, efekty i zapisane połączenia nie są utrzymywane.
audio-status-rule-missing = { $app } ma grać na { $device }, które nie jest podłączone.
audio-status-stream-missing = { $app } trafia do urządzenia, które nie jest podłączone.
audio-status-dropouts =
    { $count ->
        [one] 1 przerwa na { $device } w ciągu ostatnich 10 minut.
        [few] { $count } przerwy na { $device } w ciągu ostatnich 10 minut.
       *[other] { $count } przerw na { $device } w ciągu ostatnich 10 minut.
    }
audio-status-raise-buffer = Użyj { $frames } ramek
audio-status-boost = { $name } podbija do { $db } dB, więc głośne fragmenty mogą przesterować.
audio-status-lower-preamp = Obniż przedwzmacniacz o { $db } dB
audio-status-not-playing-anywhere = Jeszcze niepołączone
audio-status-fact-dropouts = Przerwy, ostatnie 10 minut
audio-status-dropouts-count = { $count }
audio-status-fact-delay = Opóźnienie
audio-status-delay = { $ms } ms ({ $frames } ramek przy { $rate })
audio-status-fact-service = Usługa audio
audio-status-service-is-on = Działa
audio-status-service-is-off = Wyłączona
audio-status-fact-airplay = AirPlay
audio-status-airplay-off = Wyłączone
audio-status-airplay-no-module = Włączone, ale moduł AirPlay PipeWire nie jest zainstalowany
audio-status-airplay-no-avahi = Włączone, ale Avahi nie działa
audio-status-airplay-found =
    { $count ->
        [0] Włączone, szuka głośników
        [one] Włączone, znaleziono 1 głośnik
        [few] Włączone, znaleziono { $count } głośniki
       *[other] Włączone, znaleziono { $count } głośników
    }
audio-virtual-recording-mix = Miks do nagrywania
audio-virtual-recording-mix-add = Miks do nagrywania
audio-virtual-hears-none = Na razie nic nie słyszy. Aplikacje pojawiają się tu, gdy grają.
audio-engine-low-latency = Niskie opóźnienie


## Sleep, hibernate, restart and shut down

settings-sleep = Tryb uśpienia
settings-sleep-detail = Dotyczy bezczynności, pokrywy, przycisku zasilania i poleceń uśpienia w menu
settings-sleep-detail-hibernate = Dotyczy bezczynności, pokrywy, przycisku zasilania i poleceń uśpienia w menu. Po { $duration } uśpienia hibernuje
settings-sleep-detail-hibernate-unknown = Dotyczy bezczynności, pokrywy, przycisku zasilania i poleceń uśpienia w menu. Po pewnym czasie uśpienia, ustalonym przez system, hibernuje
settings-sleep-detail-no-hibernate = Ten komputer nie obsługuje hibernacji, więc przechodzi we wstrzymanie
settings-group-plugged-in = Na zasilaczu
settings-group-on-battery = Na baterii
settings-group-sleep = Uśpienie
settings-screen-off-after = Wyłączaj ekran po
settings-sleep-after = Usypiaj po
settings-hibernate-after = Hibernuj po
settings-choice-sleep-suspend = Wstrzymanie
settings-choice-sleep-suspend-then-hibernate = Wstrzymanie, potem hibernacja
settings-choice-sleep-hibernate = Hibernacja
bar-otto-sleep = Uśpij
bar-otto-hibernate = Hibernuj
bar-otto-restart = Uruchom ponownie…
bar-otto-shut-down = Wyłącz…
bar-restart-title = Uruchomić ponownie teraz?
bar-restart-body = Niezapisane zmiany w aplikacjach zostaną utracone.
bar-restart-grant = Uruchom ponownie
bar-shutdown-title = Wyłączyć teraz?
bar-shutdown-body = Niezapisane zmiany w aplikacjach zostaną utracone.
bar-shutdown-grant = Wyłącz
schema-power-management-sleep-label = Tryb uśpienia
schema-power-management-sleep-description = Jak komputer usypia: przy bezczynności, po zamknięciu pokrywy, przyciskiem zasilania i przyciskami uśpienia. Przytrzymanie Cmd na przycisku uśpienia hibernuje, albo wstrzymuje, jeśli wybrano Hibernację.
schema-power-management-hibernate-delay-label = Hibernuj po
schema-power-management-hibernate-delay-description = Jak długo komputer pozostaje uśpiony przed hibernacją, gdy Tryb uśpienia to Wstrzymanie, potem hibernacja.
schema-power-management-ac-lock-label = Blokuj po
schema-power-management-ac-lock-description = Sekundy bez aktywności przed zablokowaniem sesji na zasilaczu. 0 oznacza brak blokady.
schema-power-management-ac-screen-off-label = Wyłączaj ekrany po
schema-power-management-ac-screen-off-description = Sekundy bez aktywności przed wyłączeniem ekranów na zasilaczu. 0 oznacza nigdy.
schema-power-management-ac-sleep-label = Usypiaj po
schema-power-management-ac-sleep-description = Sekundy bez aktywności przed uśpieniem komputera na zasilaczu, zgodnie z Trybem uśpienia. 0 oznacza nigdy.
schema-power-management-battery-lock-label = Blokuj po
schema-power-management-battery-lock-description = Sekundy bez aktywności przed zablokowaniem sesji na baterii. 0 oznacza brak blokady.
schema-power-management-battery-screen-off-label = Wyłączaj ekrany po
schema-power-management-battery-screen-off-description = Sekundy bez aktywności przed wyłączeniem ekranów na baterii. 0 oznacza nigdy.
schema-power-management-battery-sleep-label = Usypiaj po
schema-power-management-battery-sleep-description = Sekundy bez aktywności przed uśpieniem komputera na baterii, zgodnie z Trybem uśpienia. 0 oznacza nigdy.
greeter-power-hibernate-denied = Hibernacja niedozwolona
greeter-power-hibernate-failed = Nie udało się zahibernować
lock-power-hibernate-denied = Hibernacja niedozwolona
lock-power-hibernate-failed = Nie udało się zahibernować: { $error }
