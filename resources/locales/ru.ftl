# Otto — Russian
#
# Mirrors resources/locales/en-GB.ftl (the source catalogue). Keep keys,
# order and comments in sync with it.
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

common-open = Открыть
common-save = Сохранить
common-cancel = Отмена
common-add = Добавить
common-remove = Убрать
common-quit = Завершить
common-cut = Вырезать
common-copy = Копировать
common-paste = Вставить
common-rename = Переименовать
common-delete = Удалить
common-replace = Заменить
common-move = Переместить


## Dock
##
## The dock's context menus. "Dock" is a product noun and stays untranslated.
## A tick prefixes the label when the setting is on; it is part of the string
## so the tick and the text can be reordered together if a language needs it.

dock-auto-hide = Автоскрытие
dock-auto-hide-on = ✓ Автоскрытие
dock-magnification = Увеличение
dock-magnification-on = ✓ Увеличение
dock-position-bottom = Внизу
dock-position-bottom-on = ✓ Внизу
dock-position-left = Слева
dock-position-left-on = ✓ Слева
dock-position-right = Справа
dock-position-right-on = ✓ Справа

# Shown on an app's icon when the app is not running.
dock-open = Открыть
# Pins an application to the dock so it stays after it quits.
dock-keep-in-dock = Оставить в Dock
dock-keep-in-dock-on = ✓ Оставить в Dock
dock-quit = Завершить


## Settings — pane names
##
## The sidebar of the settings application. These are short by necessity: the
## sidebar does not grow to fit them.

settings-pane-general = Основные
settings-pane-appearance = Оформление
settings-pane-displays = Дисплеи
settings-pane-dock = Dock
settings-pane-top-bar = Верхняя панель
settings-pane-tiling = Мозаика
settings-pane-keyboard = Клавиатура
settings-pane-pointing = Трекпад и мышь
settings-pane-sound = Звук
settings-pane-power = Питание
settings-pane-lock-and-login = Блокировка и вход
settings-pane-search = Поиск
settings-pane-agents = Агенты
settings-pane-about = Об Otto
settings-sidebar-search = Поиск
settings-sidebar-search-none = Нет настроек, соответствующих «{ $query }»
settings-group-about-machine = Этот компьютер
settings-about-version-line = Версия { $version }
settings-about-computer-name = Имя компьютера
settings-about-os = Операционная система
settings-about-kernel = Ядро
settings-about-processor = Процессор
settings-about-memory = Память
settings-about-memory-gb = { $size } ГБ


## Settings — General

settings-group-appearance = Оформление
settings-colour-scheme = Цветовая схема
settings-accent-colour = Цвет акцента
settings-rounded-corners = Скруглённые углы
settings-frosting = Матовое стекло
settings-frosting-detail = Полупрозрачный размытый материал за доком, панелью и панелями рабочего стола
settings-window-controls = Кнопки окна
settings-maximize-button = Кнопка развёртывания
settings-maximize-button-detail = Показывает кружок масштабирования; двойной щелчок по заголовку и так развернёт окно
settings-font = Системный шрифт
settings-gtk-theme = Тема GTK

settings-group-desktop = Рабочий стол
settings-background-colour = Цвет фона
settings-background-image = Изображение фона
settings-background-image-detail = Выбирается через диалог выбора файлов портала рабочего стола
settings-background-layout = Размещение
settings-background-zoom = Масштаб
settings-background-position-x = По горизонтали
settings-background-position-y = По вертикали
settings-background-position-detail = Или нажми на ту часть изображения, которая должна остаться видна
settings-desktop-widget = Фоновый виджет
settings-desktop-widget-needs-ewwii = Нужен ewwii, а он не установлен
# { $folder } is a path such as ~/.config/otto/widgets/ewwii.
settings-desktop-widget-detail = Рисуется ewwii. Добавляй свои виджеты в { $folder }
# Stands in for the wallpaper thumbnail when the file cannot be decoded.
settings-background-image-unavailable = Невозможно показать
settings-show-desk = Показывать файлы на рабочем столе
settings-show-desk-detail = Файлы из папки «Рабочий стол», за окнами

settings-group-desk = Рабочий стол
settings-group-side-canvas = Боковой холст
settings-canvas-show-in-expose = Показывать в Exposé
settings-canvas-show-in-expose-detail = Боковой холст остаётся справа в Exposé. Если выключено, он скрывается, пока Exposé открыт
settings-desk-folder = Папка
settings-desk-folder-default = Ваша папка «Рабочий стол»
settings-desk-choose-folder-title = Выберите папку для рабочего стола
settings-desk-layout = Размер и положение
settings-desk-layout-edit = Изменить…
settings-desk-layout-reset = Сбросить
settings-desk-layout-fill = На весь экран. «Изменить» показывает маркеры, чтобы перетащить его на место
settings-desk-layout-placed = Размещён вручную. «Сбросить» снова растянет его на весь экран
settings-desk-icon-size = Размер значков
settings-desk-arrange = Расположение
settings-desk-arrange-grid = Сетка по порядку
# Icons stay where they are dragged, snapped to the grid.
settings-desk-arrange-free = Свободное
settings-desk-arrange-detail = «Сетка по порядку» держит значки упорядоченными. «Свободное» оставляет каждый там, где его отпустишь, с привязкой к сетке
settings-desk-overflow = Когда значки не помещаются
settings-desk-overflow-scroll = Прокручивать
settings-desk-overflow-stack = Показывать поверх
settings-desk-overflow-detail = Прокрутка сдвигает сетку. «Показывать поверх» оставляет лишние значки в последней ячейке и открывает их над окнами

settings-group-pointer-and-icons = Указатель и значки
settings-cursor-theme = Тема курсора
settings-cursor-size = Размер курсора
settings-icon-theme = Тема значков

settings-group-app-menu = Меню приложений
settings-show-app-menu = Показывать меню приложений
settings-show-app-menu-detail = Рядом с названием активного приложения. Приложения, открытые, пока это выключено, оставляют меню в своём окне

settings-group-clock = Часы
settings-show-clock = Показывать дату и время
settings-show-clock-detail = У правого края верхней панели
settings-clock-format = Формат
settings-clock-format-detail = Подойдёт и любой формат strftime: clock_format в разделе [topbar] файла конфигурации
settings-clock-format-automatic = { $preview } (по умолчанию для языка)

settings-group-window-switcher = Переключатель окон
settings-follow-cursor = Показывать на дисплее с указателем

settings-group-language = Язык
settings-display-language = Язык интерфейса

settings-group-configuration = Конфигурация
settings-configuration-file = Файл конфигурации
# Shown in place of the file's path when the compositor does not answer.
settings-configuration-file-unknown = неизвестно — композитор не отвечает


## Settings — Displays

settings-display-active = Активен
settings-display-active-detail = Неактивный дисплей сохраняет своё место в расположении
settings-display-primary = Использовать как основной
settings-display-primary-detail = Dock и панель находятся на основном дисплее
settings-display-x-position = Позиция X
settings-display-y-position = Позиция Y
settings-display-x-position-detail = Верхний левый угол в системе координат рабочего стола
settings-display-width = Ширина
settings-display-width-detail = Пиксели. Автономный вывод может быть любого размера
settings-display-height = Высота
settings-display-refresh = Частота обновления
settings-display-refresh-detail = Герц — как часто в поток подаётся кадр
settings-display-resolution = Разрешение
settings-display-scale = Масштаб дисплея
settings-display-scale-detail = Применяется при следующем входе. Рабочий стол не перестраивается на лету
settings-display-subpixel = Субпиксельный текст
settings-display-subpixel-detail = Делает текст чётче на ЖК-экранах. Если у букв цветные края, попробуйте BGR. Применяется при следующем входе
settings-display-subpixel-vrgb = RGB по вертикали
settings-display-subpixel-vbgr = BGR по вертикали
settings-display-subpixel-off = Выкл.
settings-renderer = Движок отрисовки
settings-renderer-detail = Относится к сеансу, запущенному с экрана приветствия. Сеансы в окне всегда используют OpenGL. Применяется при следующем входе.
settings-renderer-no-vulkan-detail = Vulkan здесь недоступен, поэтому Otto рисует через OpenGL.
settings-renderer-windowed-detail = Сеансы в окне всегда используют OpenGL. Изменить это можно в сеансе, запущенном с экрана приветствия.

# Shown when the compositor reports no outputs at all.
settings-display-none = Нет дисплеев
settings-display-none-detail = Композитор не управляет ни одним выводом
# Under the display arrangement canvas, explaining what clicking one does.
settings-arrangement-hint = Нажмите на экран, чтобы изменить его настройки ниже

settings-virtual-displays = Виртуальные дисплеи
# $count is how many headless outputs exist. These are streamed to other
# machines rather than shown on a panel.
settings-virtual-displays-detail =
    { $count ->
        [one] { $count } автономный вывод, транслируется через PipeWire. «Убрать» удаляет выбранный
        [few] { $count } автономных вывода, транслируются через PipeWire. «Убрать» удаляет выбранный
        [many] { $count } автономных выводов, транслируются через PipeWire. «Убрать» удаляет выбранный
       *[other] { $count } автономного вывода, транслируется через PipeWire. «Убрать» удаляет выбранный
    }
# Pill on a row whose setting the compositor cannot apply until it restarts.
# Kept short: it is drawn inside a badge beside the row's label.
settings-restart-required = Нужен перезапуск


## Settings — Dock

settings-dock-size = Размер
settings-dock-position = Положение на экране
settings-dock-autohide = Автоматически скрывать
settings-dock-magnification = Увеличение
settings-group-magnification-and-icons = Увеличение и значки
settings-dock-magnification-amount = Степень увеличения
settings-dock-tint-icons = Тонировать значки
settings-switcher-colorize-icons = Тонировать переключатель
settings-dock-icon-tint = Оттенок значков
settings-dock-icon-tint-strength = Сила оттенка значков


## Settings — Tiling

settings-tiling-intro = Мозаичный рабочий стол заполняет экран своими окнами, бок о бок. Это значения по умолчанию; отдельный рабочий стол может задать свои отступы.
settings-tiling-decoration = Оформление мозаичных окон
settings-group-tiling-gaps = Отступы
settings-tiling-inner-gap = Между окнами
settings-tiling-outer-gap = Вокруг окон
settings-tiling-smart-gaps = Без отступов для одного окна
settings-group-tiling-keyboard = Клавиатура
settings-tiling-resize-step = Шаг изменения размера
settings-group-tiling-animation = Анимация
settings-tiling-layout-duration = Смена расположения
settings-tiling-layout-bounce = Отскок расположения
settings-tiling-mode-duration = Переход в мозаику
settings-tiling-mode-bounce = Отскок мозаики


## Settings — Keyboard

settings-key-repeat-delay = Задержка перед повтором
settings-key-repeat-rate = Скорость повтора
settings-press-and-hold-accents = Акценты при удержании
settings-group-input-source = Источник ввода
settings-xkb-layout-nth = Раскладка { $n }
settings-xkb-layout-default = Системная по умолчанию
settings-xkb-layout-remove = Удалить эту раскладку
settings-xkb-layouts = Раскладки
settings-xkb-layouts-detail = До четырёх, по порядку. Сеанс начинается с первой.
settings-xkb-variant = Вариант
settings-xkb-variant-standard = Стандартный
settings-xkb-switch = Переключать раскладки клавишами
settings-xkb-switch-detail = Клавиши, переключающие на следующую раскладку.
settings-xkb-switch-none = Нет
settings-xkb-show-in-bar = Показывать на панели
settings-xkb-options = Параметры
settings-group-shortcuts = Сочетания клавиш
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
key-name-space = Пробел
key-name-escape = Esc
key-name-brightness-up = Ярче
key-name-brightness-down = Темнее
key-name-volume-up = Громче
key-name-volume-down = Тише
key-name-mute = Без звука
key-name-mic-mute = Выкл. микрофон
key-name-play = Воспроизвести
key-name-pause = Пауза
key-name-next-track = Следующий трек
key-name-previous-track = Предыдущий трек
key-name-stop = Стоп
# The shortcuts table in the Keyboard pane and its New Shortcut sheet.
settings-shortcuts-title = Сочетания клавиш
settings-shortcuts-done = Готово
settings-shortcuts-row = Сочетания клавиш
settings-shortcuts-row-detail = Клавиши, которые запускают приложения, двигают окна и не только.
settings-shortcuts-customise = Настроить…
settings-shortcuts-search = Поиск сочетаний
# Above the shortcuts table: how a shortcut is changed.
# Where a shortcut has no keys. Lower case: it reads as a value.
settings-shortcuts-unset = нет
settings-shortcuts-listening = Нажмите клавиши…
settings-shortcuts-none = Сочетаний пока нет
settings-shortcuts-no-match = Ничего не найдено
settings-shortcuts-restore = Вернуть стандартные
# $keys is a combination drawn as symbols, $action the label of the
# shortcut that has it now.
settings-shortcuts-conflict = { $keys } занято: «{ $action }».
settings-shortcuts-replace = Заменить
settings-shortcuts-name = Название
settings-shortcuts-kind-run = Выполнить команду
settings-shortcuts-kind-open = Открыть приложение
settings-shortcuts-kind-action = Действие Otto
settings-shortcuts-command = Команда
settings-shortcuts-app = Приложение
settings-shortcuts-record = Записать
settings-shortcuts-add-line = Добавить
settings-shortcuts-edit = Изменить…
settings-shortcuts-choose-action = Выберите действие…
settings-shortcuts-draft-conflict = { $keys } занято действием «{ $action }». Новое сочетание заберёт его.
# browser, terminal, files and firefox.desktop are literal values: keep them.
# The groups the shortcuts table lists actions under.
settings-shortcuts-group-launch = Запуск
settings-shortcuts-group-windows = Окна
settings-shortcuts-group-tiling = Мозаика
settings-shortcuts-group-apps = Приложения
settings-shortcuts-group-workspaces = Рабочие столы и Exposé
settings-shortcuts-group-capture = Захват и голос
settings-shortcuts-group-media = Медиа и яркость
settings-shortcuts-group-system = Система
settings-shortcuts-group-custom = Свои
# What each shortcut does, as the shortcuts table lists it.
settings-shortcut-canvas-toggle = Показать или скрыть боковую панель
settings-shortcut-close-window = Закрыть окно
settings-shortcut-maximize-window = Развернуть окно
settings-shortcut-tile-left = Прикрепить окно слева
settings-shortcut-tile-right = Прикрепить окно справа
settings-shortcut-tiling-toggle = Включить или выключить плитки
settings-shortcut-focus-left = Перейти к плитке слева
settings-shortcut-focus-right = Перейти к плитке справа
settings-shortcut-focus-up = Перейти к плитке сверху
settings-shortcut-focus-down = Перейти к плитке снизу
settings-shortcut-move-left = Сдвинуть окно влево
settings-shortcut-move-right = Сдвинуть окно вправо
settings-shortcut-move-up = Сдвинуть окно вверх
settings-shortcut-move-down = Сдвинуть окно вниз
settings-shortcut-split-horizontal = Следующее окно — рядом
settings-shortcut-split-vertical = Следующее окно — снизу
settings-shortcut-grow-width = Расширить плитку
settings-shortcut-shrink-width = Сузить плитку
settings-shortcut-grow-height = Удлинить плитку
settings-shortcut-shrink-height = Укоротить плитку
settings-shortcut-equalize = Выровнять размеры плиток
settings-shortcut-floating-toggle = Сделать окно плавающим или плиткой
settings-shortcut-focus-mode-toggle = Переключиться между плавающими окнами и плитками
settings-shortcut-focus-mode-toggle-detail = Переводит клавиатуру между плавающими окнами и окнами-плитками
settings-shortcut-next-app = Следующее приложение
settings-shortcut-previous-app = Предыдущее приложение
settings-shortcut-next-window = Следующее окно приложения
settings-shortcut-quit-app = Закрыть приложение в переключателе
settings-shortcut-quit-app-detail = Закрывает приложение, выделенное в переключателе
settings-shortcut-show-all = Показать все окна
settings-shortcut-show-desktop = Показать рабочий стол
settings-shortcut-brightness-up = Ярче
settings-shortcut-brightness-down = Темнее
settings-shortcut-volume-up = Громче
settings-shortcut-volume-down = Тише
settings-shortcut-mute = Без звука
settings-shortcut-play-pause = Воспроизвести или приостановить
settings-shortcut-next-track = Следующий трек
settings-shortcut-previous-track = Предыдущий трек
settings-shortcut-stop = Остановить воспроизведение
settings-shortcut-quit = Выйти из Otto
settings-shortcut-lock = Заблокировать экран
settings-shortcut-scale-up = Крупнее
settings-shortcut-scale-down = Мельче
settings-shortcut-rotate = Повернуть экран
settings-shortcut-decorations = Сменить, кто рисует заголовки окон
settings-shortcut-decorations-detail = Переключает каждое окно между собственным заголовком и заголовком от Otto
settings-shortcut-scene-snapshot = Сохранить снимок сцены
settings-shortcut-skp-snapshot = Сохранить снимок отрисовки
settings-shortcut-launcher = Открыть панель запуска
settings-shortcut-find-window = Найти окно
settings-shortcut-emoji = Выбор эмодзи
settings-shortcut-stash-add = Добавить выделенное в Stash
settings-shortcut-stash-region = Добавить область экрана в Stash
settings-shortcut-stash-send = Отправить Stash в Ask
settings-shortcut-stash-cancel = Очистить Stash
settings-shortcut-dictate = Диктовка
settings-shortcut-dictate-ask = Спросить голосом
settings-shortcut-open-terminal = Открыть терминал
settings-shortcut-open-browser = Открыть браузер
settings-shortcut-open-files = Открыть Файлы
# A command or app with no label of its own. $command and $app are
# literal, as the config writes them.
settings-shortcut-run = Выполнить { $command }
settings-shortcut-open = Открыть { $app }
# $number counts from 1.
settings-shortcut-workspace = Перейти на рабочий стол { $number }
settings-shortcut-screen = Указатель на экран { $number }


## Settings — Trackpad & Mouse

settings-group-trackpad = Трекпад
settings-tap-to-click = Нажатие касанием
settings-tap-and-drag = Касание и перетаскивание
settings-drag-lock = Блокировка перетаскивания
settings-click-method = Способ нажатия
settings-ignore-while-typing = Игнорировать при наборе текста
settings-natural-scrolling = Естественная прокрутка
settings-left-handed = Для левши
settings-middle-click-emulation = Эмуляция средней кнопки
settings-group-pointer = Указатель
settings-tracking-speed = Скорость отслеживания
settings-pointer-acceleration = Ускорение
settings-scrolling-speed = Скорость прокрутки


## Settings — Sound

settings-interface-sounds = Звуки интерфейса
settings-sound-theme = Звуковая тема
settings-group-sound-output = Устройства вывода
settings-group-sound-input = Устройства ввода
settings-sound-output-device = Устройство вывода
settings-sound-input-device = Устройство ввода
settings-sound-volume = Громкость
settings-sound-mute = Выключить звук
settings-sound-no-outputs = Нет устройств вывода
settings-sound-no-inputs = Нет устройств ввода
settings-sound-unavailable = Звуковой сервер не отвечает. Для звука нужен PipeWire с pipewire-pulse или PulseAudio, а также pactl.
settings-sound-show = Показать
settings-sound-view-playback = Воспроизведение
settings-sound-view-recording = Запись
settings-sound-view-configuration = Конфигурация
settings-sound-port = Порт
settings-sound-unplugged = не подключено
settings-sound-default = Использовать по умолчанию
settings-sound-profile = Профиль
settings-sound-no-playback = Ни одно приложение не воспроизводит звук
settings-sound-no-recording = Ни одно приложение не записывает звук
settings-sound-no-cards = Нет звуковых карт


## Settings — Power

settings-manage-lid-switch = Обрабатывать закрытие крышки
settings-manage-lid-switch-detail = Otto переводит компьютер в сон при закрытии крышки вместо logind
settings-on-lid-close = При закрытии крышки
settings-on-lid-close-detail = Засыпает, как задано в «Режиме сна». Не засыпает при внешнем дисплее или удалённом подключении
settings-on-power-button = Кнопка питания


## Settings — Lock & Login

settings-group-lock = Блокировка
settings-lock-after = Блокировать через
settings-lock-screen = Экран блокировки
settings-lock-screen-detail = Применяется при следующей блокировке экрана
settings-lock-screen-arguments = Аргументы экрана блокировки
settings-lock-on-suspend = Блокировать при переходе в сон
settings-group-login = Вход
settings-greeter = Экран приветствия
settings-greeter-detail = Применяется при следующем входе
settings-greeter-arguments = Аргументы экрана приветствия
settings-group-start-at-login = Запускать при входе
settings-startup-bar = Верхняя панель
settings-startup-bar-detail = Панель вдоль верхнего края экрана
settings-startup-islands = Динамический остров
settings-startup-islands-detail = Уведомления, действия и системные диалоги
settings-startup-dictate = Диктовка
settings-startup-dictate-detail = Речь в текст в любом текстовом поле
settings-startup-stash = Запас
settings-startup-stash-detail = Карточка, в которую собирается всё, о чём вы хотите спросить в «Спросить»
settings-startup-canvas = Панель агентов
settings-startup-canvas-detail = Боковое полотно, которое появляется при смахивании от правого края
settings-startup-add = Добавить команду
settings-startup-add-detail = Введите команду и нажмите Enter. Вступает в силу при следующем входе
settings-startup-choose-title = Выберите приложение или программу
settings-startup-filter-apps = Приложения
settings-startup-filter-all = Все файлы
settings-startup-xdg-detail = Записи из ~/.config/autostart и /etc/xdg/autostart. Вступает в силу при следующем входе
settings-startup-apps = Приложения при запуске
settings-startup-apps-otto = Только Otto
settings-startup-apps-xdg = Otto + XDG
settings-startup-list = Приложения, запускаемые при входе
settings-startup-menu-app = Приложение или программа…
settings-startup-menu-command = Команда…
settings-startup-open-config = Открыть файл конфигурации
settings-lock-never = Никогда
settings-value-on = Вкл.
settings-value-off = Выкл.
settings-value-empty = Нет
settings-locked-by-admin = Задано администратором
settings-saved-for-everyone = Сохраняется для всех на этом компьютере, после ввода пароля администратора
settings-overrides-system = Заменяет общесистемную настройку: { $value }
settings-use-system-setting = Сбросить
settings-system-wide-row = Для всех на этом компьютере
settings-system-wide-detail = Сделать эти настройки начальными для всех пользователей
settings-system-wide-button = Сохранить для всей системы…
settings-system-wide-title = Сохранить настройки «{ $pane }» для всех
settings-system-wide-body = Все на этом компьютере начинают с этих настроек. Каждый может изменить их для себя, если ты их не заблокируешь.
settings-system-wide-lock = Не давать другим пользователям их менять
settings-system-wide-save = Сохранить для всех
settings-system-wide-waiting = Ожидание пароля администратора…
settings-system-wide-cancelled = Ничего не сохранено.
settings-login-background-failed = Не удалось изменить фон экрана входа
settings-login-background-not-image = Это не изображение PNG, JPEG или WebP
settings-login-background-too-large = Больше 20 МБ
settings-images-filter = Изображения
# The auto-lock interval pop-up.
settings-interval-minutes =
    { $count ->
        [one] { $count } минута
        [few] { $count } минуты
        [many] { $count } минут
       *[other] { $count } минуты
    }
settings-interval-hours =
    { $count ->
        [one] { $count } час
        [few] { $count } часа
        [many] { $count } часов
       *[other] { $count } часа
    }
settings-interval-seconds =
    { $count ->
        [one] { $count } секунда
        [few] { $count } секунды
        [many] { $count } секунд
       *[other] { $count } секунды
    }


## Settings — Search
##
## The file index Files searches, which LocalSearch keeps. These rows show
## what it is doing and change what it looks at, through the [search] section
## of Otto's configuration.

settings-search-intro = Файлы ищут по индексу ваших файлов, который LocalSearch обновляет в фоне.
# The row showing what the indexer is doing.
settings-search-index = Индекс файлов
settings-search-checking = Проверка…
# $files is already written with its digits grouped, such as 48,210.
settings-search-idle = Актуален · файлов: { $files }
settings-search-idle-uncounted = Актуален
# $percent is how far through the indexer is, 0 to 99.
settings-search-indexing = Индексация… { $percent }%
# $minutes is the indexer's own estimate, rounded up.
settings-search-indexing-minutes = Индексация… { $percent }% · осталось около { $minutes } мин
settings-search-indexing-hours = Индексация… { $percent }% · осталось около { $hours } ч
settings-search-paused = Приостановлен
settings-search-paused-detail = Индексатор приостанавливается при низком заряде или нехватке места на диске, а также по просьбе приложения. Потом продолжает сам.
# Under a Start button. A search starts the indexer by itself too.
settings-search-stopped = Не запущен. Поиск запустит его сам, или можно запустить сейчас.
settings-search-start = Запустить
settings-search-missing = Не установлен
# localsearch is the package name; keep it as is.
settings-search-missing-detail = Для поиска файлов нужен пакет localsearch. Установите его и снова откройте эту страницу.
# What goes between groups of three digits in a count: 48,210. Written as
# a string so a space survives.
settings-search-digit-separator = { "\u00A0" }
# The heading over the folders, switches and Re-index.
settings-search-looks-in = Что индексируется
settings-search-folders = Папки
# The home folder, in the list of folders the index looks in.
settings-search-folder-home = Домашняя папка
settings-search-folders-none = Нет
# The row under the folders, whose button opens a folder picker.
settings-search-add-folder = Добавить папку
settings-search-choose = Выбрать…
settings-search-add-folder-detail = Поиск смотрит в каждой папке и во всём, что в ней
# $folder is the folder just chosen, named as the list names it.
settings-search-folder-duplicate = { $folder } уже в списке
# $folder is the folder just chosen; $parent is the listed folder it is in,
# such as Home.
settings-search-folder-covered = { $folder } уже входит в поиск как часть { $parent }
# Under Folders when the list is empty.
settings-search-folders-empty = Ничего не индексируется, поэтому поиск не найдёт файлов
# The title of the folder picker.
settings-search-choose-folder-title = Выберите папку для поиска
settings-search-picker-failed = Не удалось открыть выбор папки
# Leaves out folders that hold a .git folder, which is to say code.
settings-search-skip-repos = Пропускать репозитории кода
settings-search-skip-repos-detail = Не индексирует папки, внутри которых есть папка .git
settings-search-removable = Искать на съёмных дисках
settings-search-removable-detail = Индексирует флешки и другие диски, пока они подключены
settings-search-reindex = Переиндексировать домашнюю папку
# The button on the Re-index Home row.
settings-search-reindex-button = Переиндексировать
settings-search-reindex-detail = Если результаты кажутся устаревшими. Всё в домашней папке будет проверено заново.
settings-search-reindex-asked = Индексатор заново проверит домашнюю папку. Это может занять время.
settings-search-reindex-failed = Не удалось связаться с индексатором. Он запущен?


## Settings — Agents
##
## The agents Ask sends requests to, read from agents.toml. Changes wait for
## Apply, which saves the file and restarts the agent service.

settings-agents-intro = Агенты, которым Ask может передать запрос. Разрешения определяют, что происходит, когда агент хочет что-то сделать, а его папка — это всё, что он может читать.
settings-agents-default = Агент по умолчанию
settings-agents-default-detail = Кому уходит запрос, если агент не выбран
settings-agents-backend = Где работают сеансы
settings-agents-backend-auto-herdr = В herdr, так как он установлен
settings-agents-backend-auto-acp = В Otto, так как herdr не установлен
settings-agents-backend-herdr-detail = Каждый агент в своём терминале. Только Claude Code, pi и opencode
settings-agents-backend-acp-detail = Otto сам запускает каждого агента
settings-agents-backend-auto = Автоматически
settings-agents-backend-herdr = herdr
settings-agents-backend-acp = Otto
# The row holding the Revert and Apply buttons.
settings-agents-changes = Изменения
settings-agents-revert = Отменить
settings-agents-apply = Применить
settings-agents-saved = Всё сохранено
settings-agents-unsaved = Ещё не сохранено. «Применить» записывает agents.toml и перезапускает службу агентов.
# $error is the reason, as the system gives it.
settings-agents-failed = Не удалось сохранить: { $error }
# The otto-agents service, which runs the agents; the row shows whether it is
# up, with Start or Restart.
settings-agents-service = Служба агентов
settings-agents-service-checking = Проверка…
settings-agents-service-running = Работает
settings-agents-service-stopped = Остановлена. Ask не может связаться ни с одним агентом, пока она не запустится.
settings-agents-service-failed = Остановлена после ошибки. Причину покажет journalctl --user -u otto-agents.
settings-agents-service-missing = Не установлена
# The system has no systemctl, so the app can't tell whether the service runs.
settings-agents-service-unmanaged = Неизвестно: в этой системе нет systemctl
settings-agents-start = Запустить
settings-agents-restart = Перезапустить
# The row that opens agents.toml. Its path is shown under it.
settings-agents-file = Файл конфигурации
settings-agents-none = Агенты не настроены
settings-agents-none-detail = Добавь их в { $path }. Как это сделать, описано в руководстве по Ask и агентам.
# Titles an agent's section. $id is how agents.toml and the agent's sessions
# know it, such as claude.
settings-agent-id = id: { $id }
# The field that replaces that row while the agent is being renamed.
settings-agent-name = Имя
settings-agents-rename = Переименовать
# The row under the list of agents, holding its Add button.
settings-agents-add = Новый агент
# What an agent is called until it is renamed.
settings-agents-new-name = Новый агент
# The program an agent runs on: Claude Code, Codex, OpenCode and so on.
settings-agent-harness = Программа
# A harness Settings doesn't recognise, set up by its command alone.
settings-agent-harness-custom = Другая
settings-agent-command = Команда
# Which agent file the agent runs as: who it is and how it answers.
settings-agent-instructions = Инструкции
# No instructions from Otto: the harness runs as itself, Claude Code as
# Claude Code and so on.
settings-agent-instructions-default = По умолчанию
settings-agent-instructions-detail = Файлы агентов лежат в ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file the agent names, which wasn't found.
settings-agent-instructions-missing = Нет файла агента с именем { $name }. Положи его в ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file; Hermes runs it in a profile of that name, which
# Hermes has to make.
settings-agent-instructions-hermes = Для этого Hermes нужен профиль: выполни hermes profile create { $name }
# The row that opens the agent file. Its path is shown under it.
settings-agent-instructions-file = Файл инструкций
settings-agent-permissions = Разрешения
settings-agent-permissions-deny = Всегда отказывать
settings-agent-permissions-ask = Спрашивать меня
settings-agent-permissions-allow = Всегда разрешать
settings-agent-model = Модель
settings-agent-folder = Папка
# Under an agent's Folder when none is set. $path is Ask's scratch folder,
# such as ~/.local/state/otto/ask.
settings-agent-folder-unset = Не задана: сеансы начинаются в { $path }, временной папке
settings-agent-folder-detail = Агент может читать всё, что в ней есть
# The tint of an agent's cards in Ask. None keeps the plain material.
settings-agent-colour = Цвет
settings-agent-colour-none = Нет
settings-agent-colour-red = Красный
settings-agent-colour-orange = Оранжевый
settings-agent-colour-amber = Янтарный
settings-agent-colour-yellow = Жёлтый
settings-agent-colour-lime = Лаймовый
settings-agent-colour-green = Зелёный
settings-agent-colour-teal = Бирюзовый
settings-agent-colour-cyan = Голубой
settings-agent-colour-blue = Синий
settings-agent-colour-indigo = Индиго
settings-agent-colour-violet = Фиолетовый
settings-agent-colour-magenta = Пурпурный


## Settings — choices
##
## The options inside pop-up menus. Each belongs to the setting named in its
## key, so the same English word may need different translations in different
## languages depending on what it modifies.

settings-choice-light = Светлая
settings-choice-dark = Тёмная
settings-choice-controls-left = Слева
settings-choice-controls-right = Справа
settings-choice-position-bottom = Внизу
settings-choice-position-left = Слева
settings-choice-position-right = Справа
settings-choice-clickfinger = Нажатие пальцами
settings-choice-buttonareas = Нажатие в углах
settings-choice-accel-flat = Постоянная скорость
settings-choice-accel-adaptive = Скорость зависит от движения
settings-choice-lid-auto = Сон
settings-choice-lid-disable-internal = Продолжать работу
settings-choice-power-ignore = Ничего не делать
settings-choice-power-lock = Заблокировать экран
settings-choice-power-suspend = Сон
settings-choice-power-shutdown = Выключить
settings-choice-widget-none = Нет
settings-choice-widget-calendar = Календарь
# The next two name pages whose text is in English, so they stay as written.
settings-choice-widget-cross-pad = Cross pad
settings-choice-widget-grid-pad = Grid pad
# How a background image fills the screen.
settings-choice-background-fill = Заполнить экран
settings-choice-background-fit = По размеру экрана
settings-choice-background-stretch = Растянуть
settings-choice-background-center = По центру
settings-choice-background-tile = Замостить
settings-choice-background-span = На все дисплеи
# The automatic option for a theme that follows the system.
settings-choice-auto = Авто


## Settings — readouts
##
## Units shown beside a slider. $value is already formatted as a number.

settings-readout-percent = { $value }%
settings-readout-pixels = { $value } пикс.
settings-readout-milliseconds = { $value } мс
settings-readout-seconds = { $value } с
# Key repeats per second.
settings-readout-per-second = { $value } / с


## Files — windows

files-window-title = Файлы
# The Get Info panel's own window.
files-info-window-title = Свойства


## Files — commands

files-get-info = Свойства
files-open-with = Открыть с помощью…
files-open-with-window-title = Открыть с помощью
files-open-with-count =
    { $count ->
        [one] { $count } файл
        [few] { $count } файла
        [many] { $count } файлов
       *[other] { $count } файла
    }
files-open-with-mixed = Файлы разных типов
files-open-with-search = Поиск приложений
files-open-with-default = По умолчанию
files-open-with-other-apps = Другие приложения
files-open-with-no-match = Нет подходящих приложений
files-open-with-always = Всегда использовать для типа «{ $kind }»
files-open-with-not-remembered = Открыто, но выбор не сохранён: { $error }
files-new-folder = Новая папка
files-desk-open-in-files = Открыть в Файлах
# The desk's background menu: how the icons are laid out. Grid keeps them
# sorted; Free leaves each where it was dropped.
files-desk-arrange = Расположение
files-desk-arrange-grid = Сетка по порядку
files-desk-arrange-free = Свободное
# Puts every icon on the desk back in sorted order.
files-desk-clean-up = Упорядочить
files-desk-edit-done = Готово
# The desk's overflow tile: the caption under it, and what a screen reader
# says for it. $count is how many items it holds.
files-desk-overflow-caption = Ещё
files-desk-overflow =
    { $count ->
        [one] Ещё { $count } объект
        [few] Ещё { $count } объекта
        [many] Ещё { $count } объектов
       *[other] Ещё { $count } объекта
    }
files-move-to-trash = Переместить в корзину
# $count is always two or more; the single-item case uses files-move-to-trash.
files-move-count-to-trash =
    { $count ->
        [one] Переместить { $count } элемент в корзину
        [few] Переместить { $count } элемента в корзину
        [many] Переместить { $count } элементов в корзину
       *[other] Переместить { $count } элемента в корзину
    }
files-put-back = Вернуть на место
files-empty-trash = Очистить корзину
files-delete-immediately = Удалить немедленно
# $count всегда два или больше; для одного элемента используется files-delete-immediately.
files-delete-count-immediately =
    { $count ->
        [one] Удалить { $count } элемент немедленно
        [few] Удалить { $count } элемента немедленно
        [many] Удалить { $count } элементов немедленно
       *[other] Удалить { $count } элемента немедленно
    }


## Files — sidebar and columns

files-places = Места
files-recent = Недавние
files-home = Домашняя папка
files-desktop = Рабочий стол
files-documents = Документы
files-downloads = Загрузки
files-music = Музыка
files-pictures = Изображения
files-videos = Видео
files-trash = Корзина

# Заголовки дней в списке «Недавние», над файлами, сохранёнными в каждый из
# них.
files-recent-today = Сегодня
files-recent-yesterday = Вчера
files-recent-this-week = Ранее на этой неделе
files-recent-this-month = Ранее в этом месяце
files-recent-earlier = Ранее
# Показывается, когда команда, которой нужна папка, — переименование, открытие,
# перемещение в корзину, предпросмотр — применяется к списку, у которого папки
# нет: «Недавние» или результаты поиска.
files-synthetic-no-action = У этого списка нет папки.
files-recent-grid-only = «Недавние» показываются сеткой.
files-recent-not-a-folder = «Недавние» — это список, а не папка.
files-recent-no-location = У «Недавних» нет расположения, к которому можно перейти.

# Полоса фильтра между заголовком окна и списком и то, что она сообщает.
files-search-placeholder = Фильтр: { $folder }
files-search-scope-folder = Эта папка
files-search-scope-everywhere = Везде
files-search-found =
    { $count ->
        [one] { $count } результат
        [few] { $count } результата
        [many] { $count } результатов
       *[other] { $count } результата
    }
files-search-none = Ничего не найдено
files-search-no-columns = У результатов нет столбцов для показа.
# Показывается вместо числа результатов, когда индексирование файлов в системе
# не работает. Поиск и «Недавние» обращаются к нему, поэтому без него ни один
# из них не может ответить — а пустой список читался бы как «такого файла нет»,
# а не как «искать было нечем».
files-search-unavailable = Индексирование файлов выключено
files-search-indexing = Индексирование ещё идёт ({ $percent }%), результаты могут быть неполными
files-search-indexing-paused = Индексирование приостановлено, результаты могут быть неполными

files-preview-dimensions = { $width } × { $height }
files-preview-animation = { $width } × { $height } · { $duration }

files-column-name = Имя
files-column-size = Размер
files-column-kind = Тип
files-column-date-modified = Дата изменения
# Заголовок столбца «Тип» в окне корзины, где важнее, откуда файл попал сюда,
# чем какого он типа.
files-column-original-location = Исходное расположение


## Files — kinds
##
## The Kind column. These name what a file is, as a user would say it.

files-kind-folder = Папка
attachments-screen-region = Область экрана
files-add-to-stash = Добавить в подборку
files-add-to-sidebar = Добавить в боковую панель
files-remove-from-sidebar = Убрать из боковой панели
files-sidebar-show = Показать «{ $place }»
files-sidebar-save-failed = Не удалось обновить боковую панель: { $error }
files-kind-image = Изображение
files-kind-movie = Видео
files-kind-audio = Аудио
files-kind-text = Текст
files-kind-document = Документ
files-kind-archive = Архив
files-kind-application = Приложение


## Files — status
##
## The line under the listing. It reports what just happened; it never
## apologises and never blames.

files-loading = Загрузка…
files-empty = Пусто
# The idle line: what the folder holds.
files-status-no-items = Нет элементов
files-status-items =
    { $count ->
        [one] { $count } элемент
        [few] { $count } элемента
        [many] { $count } элементов
       *[other] { $count } элемента
    }
# $items is an already-formatted count from files-status-items.
files-status-items-hidden = { $items }, скрытых: { $hidden }
files-status-selected = Выбрано { $count } из { $total }
files-status-opening-preview = Открытие предпросмотра…
files-task-copying = Копирование { $done } из { $total }
files-task-moving = Перемещение { $done } из { $total }
# The status bar's fuller line: $name is the file being handled right now.
files-task-progress = { $name } — { $done } из { $total }
files-task-already-running = По одной операции за раз — эта ещё выполняется
files-nothing-to-undo = Нечего отменять
# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undid = Действие отменено: { $label }
files-undo-move = Перемещение
files-undo-copy = Копирование
files-undo-link = Создание ссылки
files-undo-delete = Удаление
files-undo-rename = Переименование
files-undo-rotate = Поворот
files-undo-flip = Отражение
files-turn-failed = Не удалось повернуть «{ $name }»: { $error }
# $name is a file or folder name, already wrapped in quotation marks.
files-renamed-to = Переименовано в «{ $name }»
files-new-folder-created = Новая папка «{ $name }»
files-gone = «{ $name }» больше не существует
files-no-such-folder = «{ $path }» не существует
files-rename-failed = Не удалось переименовать: { $error }
files-new-folder-failed = Не удалось создать папку: { $error }
files-open-failed = Не удалось открыть файл: { $error }
files-open-app-broken = команда запуска приложения повреждена
files-open-no-app = нет установленного приложения, которое открывает файлы этого типа
files-new-window-failed = Не удалось открыть новое окно: { $error }
files-settings-open-failed = Не удалось открыть Настройки: { $error }


## Files — the listing

files-folder-empty = Эта папка пуста.
files-trash-empty = Корзина пуста.
# Открыть файл из корзины — значит запустить приложение над тем, что уже
# выброшено; вместо этого предлагается сначала вернуть его на место.
files-trash-cant-open = Элементы в корзине нельзя открыть. Сначала верните их на место.
files-trash-cant-rename = Элементы в корзине нельзя переименовать.
files-folder-denied = Нет прав на просмотр содержимого этой папки.
files-folder-gone = Этой папки больше не существует.
files-folder-open-failed = Не удалось открыть эту папку: { $error }


## Files — Get Info
##
## The panel behind Get Info. The left column is a set of field names; keep
## them short, they share a narrow column with the values beside them.

files-info-where = Расположение
files-info-kind = Тип
files-info-text = Текст
files-info-text-reading = Распознаётся…
files-info-text-words =
    { $count ->
        [one] { $count } слово
        [few] { $count } слова
       *[many] { $count } слов
    }
files-info-text-none = Текста нет
files-info-text-unread = Ещё не распознан
files-info-modified = Изменено
files-info-created = Создано
files-info-accessed = Открыто
files-info-owner = Владелец
files-info-links-to = Ссылается на
files-info-permissions = Права доступа
# Column headers over the permission checkboxes — narrower still.
files-perm-read = Чтение
files-perm-write = Запись
files-perm-exec = Выполнение
# Row labels: who each set of permissions applies to.
files-perm-owner = Владелец
files-perm-group = Группа
files-perm-everyone = Все

## Files — the file picker
##
## Shown to other applications through the desktop portal, so these are the
## first Otto strings many users see.

files-picker-open = Открыть
files-picker-save-as = Сохранить как
files-picker-save-files = Сохранить файлы
files-picker-all-files = Все файлы
# The label beside the name field, so it carries its colon.
files-picker-save-as-field = Сохранить как:

# Why the Save button is refusing. Each states the situation, not the mistake.
files-save-enter-a-name = Введите имя
files-save-name-has-slash = Имя не может содержать «/»
files-save-name-reserved = Это имя зарезервировано
files-save-nowhere = Некуда сохранить
files-save-permission-denied = Нет прав на сохранение здесь

# Confirming an overwrite. $name is a file name, already in quotation marks;
# $count is always two or more.
files-replace-one = «{ $name }» уже существует. Заменить?
files-replace-one-detail = Замена перезапишет текущее содержимое файла.
files-replace-many = { $count } из этих файлов уже существуют. Заменить?
files-replace-many-detail = Замена перезапишет текущее содержимое файлов.
files-delete-forever-one = Удалить «{ $name }» безвозвратно?
files-delete-forever-many = Удалить { $count } элементов безвозвратно?
files-delete-forever-detail = Это действие нельзя отменить.
files-empty-trash-confirm = Очистить корзину?
files-empty-trash-detail =
    { $count ->
        [one] { $count } элемент будет удалён безвозвратно. Это действие нельзя отменить.
        [few] { $count } элемента будут удалены безвозвратно. Это действие нельзя отменить.
        [many] { $count } элементов будут удалены безвозвратно. Это действие нельзя отменить.
       *[other] { $count } элемента будут удалены безвозвратно. Это действие нельзя отменить.
    }


## Files — sizes
##
## Byte units. Otto counts in powers of 1000, so these are the SI units — KB,
## not KiB. Most languages keep the symbols as they are; translate only the
## spelled-out "bytes".

size-bytes =
    { $count ->
        [one] { $count } байт
        [few] { $count } байта
        [many] { $count } байт
       *[other] { $count } байта
    }
size-kb = { $value } КБ
size-mb = { $value } МБ
size-gb = { $value } ГБ
size-tb = { $value } ТБ


## Files — dates
##
## Assembled from the parts below rather than from a format string, because
## the month names have to be translated too.
##
## $day is the day of the month, $month one of the abbreviations below, $year
## the four-digit year, $time the time as HH:MM. Reorder them freely — en-US
## puts the month first.

files-date-modified = { $day } { $month } { $year }, { $time }

files-month-jan = янв.
files-month-feb = февр.
files-month-mar = мар.
files-month-apr = апр.
files-month-may = мая
files-month-jun = июн.
files-month-jul = июл.
files-month-aug = авг.
files-month-sep = сент.
files-month-oct = окт.
files-month-nov = нояб.
files-month-dec = дек.


## Files — commands (continued)

files-new-folder-with-selection = Новая папка с выбранными элементами
# $count is always two or more; the single-item case uses
# files-new-folder-with-selection.
files-new-folder-with-count =
    { $count ->
        [one] Новая папка с { $count } элементом
        [few] Новая папка с { $count } элементами
        [many] Новая папка с { $count } элементами
       *[other] Новая папка с { $count } элементами
    }


## Files — command palette

# The panel opened with Ctrl+P: type a few letters of a command's name to run it.
files-palette-placeholder = Выполнить команду
files-palette-no-matches = Нет подходящих команд
files-palette-menu-item = Палитра команд…
# $count is how many commands the palette is offering; announced when it opens.
files-palette-opened =
    { $count ->
        [one] Палитра команд, { $count } команда
        [few] Палитра команд, { $count } команды
        [many] Палитра команд, { $count } команд
       *[other] Палитра команд, { $count } команды
    }

files-command-group-go = Переход
files-command-group-file = Файл
files-command-group-edit = Правка
files-command-group-view = Вид

files-command-back = Назад
files-command-forward = Вперёд
files-command-up = Вверх
files-command-go-to-path = Перейти к пути
files-command-go-to-place = Перейти к месту
files-command-undo = Отменить
files-command-select-all = Выбрать все
files-command-select-matching = Выбрать по шаблону
files-command-move-to = Переместить в папку
files-command-change-view = Изменить вид
files-command-sort-by = Сортировать по
files-command-show-hidden = Показать скрытые файлы
files-command-hide-hidden = Скрыть скрытые файлы
files-command-quick-look = Быстрый просмотр
files-command-search = Поиск
files-command-recognise-text = Распознать текст
files-recognise-no-pictures = Здесь нечего распознавать

# The non-editable prefix the palette's field wears while an argument is being
# typed. A colon and a space are added after it.
files-command-go-to-path-prompt = Перейти к пути
files-command-go-to-place-prompt = Перейти к месту
files-command-rename-prompt = Переименовать в
files-command-new-folder-prompt = Имя новой папки
files-command-change-view-prompt = Вид
files-command-sort-by-prompt = Сортировать по
files-command-search-prompt = Найти
files-command-select-matching-prompt = Выбрать по шаблону
files-command-move-to-prompt = Переместить в
files-command-rename-many-prompt = Переименовать в

# The one-word name of what a command is asking for, shown dimmed after its
# title in the list.
files-command-arg-path = путь
files-command-arg-place = место
files-command-arg-name = имя
files-command-arg-view = вид
files-command-arg-sort = критерий
files-command-arg-query = текст
files-command-arg-pattern = шаблон

files-view-list = Список
files-view-grid = Сетка
files-view-columns = Колонки
# Refused when a name could not belong to a file — empty, or with a slash in it.
files-name-invalid = Такое имя файлу не подходит
files-no-pattern = Введите шаблон, например *.png
files-nothing-matches = Ничто не соответствует «{ $pattern }»

# Renaming a selection from one pattern — see `rename.rs` for the pattern.
files-rename-many =
    { $count ->
        [one] Переименовать { $count } элемент
        [few] Переименовать { $count } элемента
        [many] Переименовать { $count } элементов
       *[other] Переименовать { $count } элемента
    }
# The dry run's summary line under the palette's rows.
files-rename-preview = Переименует { $count } из { $total }
files-rename-preview-unchanged = Ничего не изменится
files-rename-conflicts = { $count ->
    [one] { $count } имя уже занято
    [few] { $count } имени уже заняты
    [many] { $count } имён уже заняты
   *[other] { $count } имени уже заняты
}
files-rename-invalid = { $count ->
    [one] { $count } имя окажется пустым
    [few] { $count } имени окажутся пустыми
    [many] { $count } имён окажутся пустыми
   *[other] { $count } имени окажутся пустыми
}
files-renamed-count =
    { $count ->
        [one] Переименован { $count } элемент
        [few] Переименовано { $count } элемента
        [many] Переименовано { $count } элементов
       *[other] Переименовано { $count } элемента
    }

# Scripts in ~/.config/otto/files-scripts/; see components/otto-files/src/scripts.rs.
files-script-running = Выполняется { $title }…
files-script-failed-quietly = Скрипт завершился с ошибкой без объяснения
files-script-timed-out = Скрипт выполнялся слишком долго
files-nothing-selected = Ничего не выбрано
files-cant-move-into-itself = Папку нельзя переместить в саму себя
# $count is how many entries a pattern selected.
files-selected-count =
    { $count ->
        [one] Выбран { $count } элемент
        [few] Выбрано { $count } элемента
        [many] Выбрано { $count } элементов
       *[other] Выбрано { $count } элемента
    }
files-name-taken = «{ $name }» уже существует


## Files — status (continued)

files-undo-new-folder-with-selection = Создание папки с выбранными элементами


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

bar-battery-percent = Батарея { $percent } %
bar-battery-remaining = Батарея { $percent } % — осталось { $time }
bar-battery-charging-time = Батарея { $percent } % — до полной зарядки { $time }
bar-battery-full = Батарея { $percent } % — полностью заряжена
bar-battery-charging = Батарея { $percent } % — заряжается
bar-battery-plugged = Батарея { $percent } % — подключена, не заряжается
bar-cpu-frequency = ЦП: в среднем { $avg } ГГц, пик { $max } ГГц
bar-cpu-governor = Регулятор: { $governor }
bar-power-saver = Энергосбережение
bar-power-balanced = Сбалансированный
bar-power-performance = Производительность
bar-power-settings = Настройки питания…
bar-keyboard-settings = Настройки клавиатуры…
bar-notifications-do-not-disturb = Не беспокоить
bar-notifications-settings = Настройки уведомлений…
bar-notifications-label = Уведомления
bar-notifications-label-dnd = Уведомления, режим «Не беспокоить» включён
bar-keyboard-layout-label = Раскладка клавиатуры: { $layout }
bar-otto-menu = Otto
bar-otto-update-available = Доступна новая версия…
bar-otto-about = Об Otto
bar-otto-settings = Настройки…
bar-otto-lock = Заблокировать экран
bar-otto-lock-shortcut = Ctrl+Alt+Esc
bar-otto-log-out = Выйти
# The menu under the focused application's name in the top bar.
bar-app-minimize = Свернуть
bar-app-quit = Завершить { $app }
bar-logout-title = Выйти сейчас?
bar-logout-body = Сначала приложения получат запрос на закрытие, чтобы несохранённое можно было сохранить.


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
settings-not-set = Не задано
# The button that opens the file picker, and the field beside it before a file
# has been chosen.
settings-choose = Выбрать…
settings-no-file-chosen = Файл не выбран
settings-choose-background-image = Выбор изображения фона

# The settings window's title bar. $pane is the selected pane's name.
settings-window-title = Настройки Otto — { $pane }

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
schema-screen-scale-label = Масштаб дисплея
schema-screen-scale-description = Общий коэффициент масштабирования рабочего стола.
schema-theme-scheme-label = Цветовая схема
schema-theme-scheme-description = Светлая или тёмная цветовая схема.
schema-accent-color-label = Цвет акцента
schema-accent-color-description = Название из палитры, которое следует светлой и тёмной схемам, или цвет #RRGGBB.
schema-rounded-corners-label = Скруглённые углы
schema-rounded-corners-description = Dock, верхняя панель, оформление окон и панели рабочего стола.
schema-frosting-label = Матовое стекло
schema-frosting-description = Полупрозрачный размытый материал за доком, верхней панелью, лаунчером и панелями рабочего стола.
schema-window-controls-side-label = Кнопки окна
schema-window-controls-side-description = У какого края заголовка окна расположены кнопки закрытия, сворачивания и масштабирования.
schema-show-maximize-button-label = Кнопка развёртывания
schema-show-maximize-button-description = Показывать кнопку масштабирования в заголовке окна. По умолчанию выключено: двойной щелчок по заголовку и так разворачивает окно.
schema-font-family-label = Шрифт интерфейса
schema-font-family-description = Семейство шрифтов, используемое собственным интерфейсом Otto.
schema-desk-enabled-label = Показывать файлы на рабочем столе
schema-desk-enabled-description = Файлы из папки «Рабочий стол», за окнами.
schema-canvas-width-label = Ширина бокового холста
schema-canvas-width-description = Ширина бокового холста в логических точках. Всё, что на нём есть, рисуется такой ширины.
schema-canvas-show-in-expose-label = Показывать боковой холст в Exposé
schema-canvas-show-in-expose-description = Показывает боковой холст справа в Exposé. Если выключено, он скрывается, пока Exposé открыт.
schema-desktop-widget-label = Фоновый виджет
schema-desktop-widget-description = Страница во весь экран поверх обоев, за окнами. Нужен ewwii.
schema-topbar-show-clock-label = Показывать дату и время
schema-topbar-show-clock-description = Часы у правого края верхней панели.
schema-topbar-clock-format-label = Формат часов
schema-topbar-clock-format-description = Как верхняя панель пишет дату и время, в формате strftime. Пусто — по языку.
schema-topbar-show-app-menu-label = Показывать меню приложений
schema-topbar-show-app-menu-description = Меню активного приложения рядом с его названием на верхней панели.
schema-background-color-label = Цвет фона
schema-background-color-description = Цвет фона рабочего стола в виде шестнадцатеричной строки: градиент, который виден без изображения, и то, что видно вокруг изображения, вписанного в экран или размещённого по центру.
schema-background-image-label = Изображение фона
schema-background-image-description = Путь к изображению фона рабочего стола. Пусто, если фон не задан.
schema-background-mode-label = Размещение фона
schema-background-mode-description = Как изображение фона заполняет экран.
schema-background-position-x-label = Положение фона по горизонтали
schema-background-position-x-description = Какая часть обрезанного изображения фона видна и где находится изображение меньшего размера, от 0 (слева) до 1 (справа).
schema-background-position-y-label = Положение фона по вертикали
schema-background-position-y-description = Какая часть обрезанного изображения фона видна и где находится изображение меньшего размера, от 0 (сверху) до 1 (снизу).
schema-background-zoom-label = Масштаб фона
schema-background-zoom-description = Увеличение изображения фона, заполняющего экран или растянутого на все дисплеи, от 1 (ровно покрывает экран).
schema-cursor-theme-label = Тема курсора
schema-cursor-theme-description = Название темы XCursor.
schema-cursor-size-label = Размер курсора
schema-cursor-size-description = Размер курсора в логических пикселях.
schema-icon-theme-label = Тема значков
schema-icon-theme-description = Название темы значков. Пусто — определяется автоматически.
schema-gtk-theme-label = Тема GTK
schema-gtk-theme-description = Название темы GTK, передаваемое клиентам. Пусто — определяется автоматически.
schema-locales-label = Локали
schema-locales-description = Предпочитаемые локали, в порядке убывания предпочтения.

# --- tiling ---
schema-tiling-decoration-label = Оформление мозаичных окон
schema-tiling-decoration-description = Сколько оформления сохраняет окно при мозаичном размещении: полоса высотой в одну строку текста, с заголовком и кнопкой закрытия, либо отсутствие полосы, а активное окно отмечено тонкой рамкой.
schema-tiling-inner-gap-label = Отступ между окнами
schema-tiling-inner-gap-description = Логические пиксели между двумя соседними окнами.
schema-tiling-outer-gap-label = Отступ вокруг окон
schema-tiling-outer-gap-description = Логические пиксели между окнами и краем экрана.
schema-tiling-smart-gaps-label = Без отступов для одного окна
schema-tiling-smart-gaps-description = Рабочий стол с единственным окном не оставляет отступов, чтобы одно окно не выглядело без причины вдавленным.
schema-tiling-resize-step-label = Шаг изменения размера
schema-tiling-resize-step-description = Насколько меняется контейнер за один шаг с клавиатуры — долей его ширины или высоты.
schema-tiling-layout-duration-label = Анимация расположения
schema-tiling-layout-duration-description = Секунды, которые занимает смена расположения: окно входит в дерево или покидает его, перемещение, обмен, выравнивание. Ноль переключает сразу.
schema-tiling-layout-bounce-label = Отскок расположения
schema-tiling-layout-bounce-description = Насколько смена расположения проскакивает цель, прежде чем остановиться. Ноль останавливается без отскока.
schema-tiling-mode-duration-label = Анимация мозаики
schema-tiling-mode-duration-description = Секунды, за которые рабочий стол перестраивается при включении или выключении мозаики, когда каждое окно летит на своё место. Ноль переключает сразу.
schema-tiling-mode-bounce-label = Отскок мозаики
schema-tiling-mode-bounce-description = Насколько эта перестройка проскакивает цель, прежде чем остановиться.

# --- dock ---
schema-dock-size-label = Размер
schema-dock-size-description = Множитель размера Dock.
schema-dock-position-label = Положение на экране
schema-dock-position-description = Край экрана, у которого расположен Dock.
schema-dock-autohide-label = Автоматически скрывать
schema-dock-autohide-description = Скрывать Dock, пока указатель не достигнет края экрана, где он находится.
schema-dock-magnification-label = Увеличение
schema-dock-magnification-description = Увеличивать значки под указателем.
schema-dock-genie-scale-label = Степень увеличения
schema-dock-genie-scale-description = Насколько увеличиваются значки под указателем.
schema-dock-genie-span-label = Радиус увеличения
schema-dock-genie-span-description = Сколько соседних значков затрагивает увеличение.
schema-dock-colorize-icons-label = Тонировать значки
schema-dock-colorize-icons-description = Тонировать значки Dock одним цветом.
schema-dock-colorize-color-label = Оттенок значков
schema-dock-colorize-color-description = Цвет, которым тонируются значки Dock, в виде шестнадцатеричной строки.
schema-dock-colorize-intensity-label = Сила оттенка значков
schema-dock-colorize-intensity-description = Насколько сильно применяется тонирование.

# --- general ---
schema-keyboard-repeat-delay-label = Задержка повтора
schema-keyboard-repeat-delay-description = Сколько миллисекунд клавиша должна быть зажата, прежде чем начнётся повтор.
schema-keyboard-repeat-rate-label = Скорость повтора
schema-keyboard-repeat-rate-description = Количество повторов в секунду при удержании клавиши.

# --- input ---
schema-input-xkb-layout-label = Раскладка клавиатуры
schema-input-xkb-layout-description = Названия раскладок XKB через запятую, первая активна при запуске. Пусто — используется системная раскладка по умолчанию.
schema-input-xkb-variant-label = Вариант клавиатуры
schema-input-xkb-variant-description = Названия вариантов XKB через запятую, по одному на раскладку. Пусто — используется стандартный вариант каждой раскладки.
schema-input-xkb-options-label = Параметры клавиатуры
schema-input-xkb-options-description = Строки параметров XKB.
schema-input-show-layout-in-bar-label = Показывать раскладку на панели
schema-input-show-layout-in-bar-description = Показывает активную раскладку клавиатуры в otto-bar, если их больше одной.
schema-input-press-and-hold-accents-label = Акценты при удержании
schema-input-press-and-hold-accents-description = При удержании буквы, например e или n, у текстового курсора появляются её варианты с диакритикой вместо повтора.
schema-input-caps-lock-dictation-label = Диктовка клавишей Caps Lock
schema-input-caps-lock-dictation-description = Caps Lock включает и выключает диктовку вместо фиксации заглавных букв, а его индикатор горит, пока диктовка слушает.
schema-input-tap-enabled-label = Нажатие касанием
schema-input-tap-enabled-description = Считать касание тачпада нажатием.
schema-input-tap-drag-enabled-label = Касание и перетаскивание
schema-input-tap-drag-enabled-description = Начинать перетаскивание с касания, за которым следует удержание пальца.
schema-input-tap-drag-lock-enabled-label = Блокировка перетаскивания
schema-input-tap-drag-lock-enabled-description = Продолжать перетаскивание через касание при кратком отрыве пальца.
schema-input-touchpad-click-method-label = Способ нажатия
schema-input-touchpad-click-method-description = Определяет ли нажатие количество пальцев или зона кнопки.
schema-input-touchpad-dwt-enabled-label = Отключать при наборе текста
schema-input-touchpad-dwt-enabled-description = Игнорировать тачпад, пока используется клавиатура.
schema-input-touchpad-natural-scroll-enabled-label = Естественная прокрутка
schema-input-touchpad-natural-scroll-enabled-description = Содержимое следует за пальцами.
schema-input-touchpad-left-handed-label = Для левши
schema-input-touchpad-left-handed-description = Поменять местами основную и дополнительную кнопки.
schema-input-touchpad-middle-emulation-enabled-label = Эмуляция средней кнопки
schema-input-touchpad-middle-emulation-enabled-description = Одновременное нажатие обеих кнопок считается нажатием средней кнопки.
schema-input-scroll-speed-label = Скорость прокрутки
schema-input-scroll-speed-description = Программный множитель, применяемый к событиям прокрутки.
schema-input-pointer-accel-speed-label = Скорость указателя
schema-input-pointer-accel-speed-description = Ускорение указателя — от -1 (самое медленное) до 1 (самое быстрое).
schema-input-pointer-accel-profile-label = Ускорение указателя
schema-input-pointer-accel-profile-description = Постоянное — исходная скорость без изменений; адаптивное следует кривой libinput.

# --- audio ---
schema-audio-sound-enabled-label = Звуки интерфейса
schema-audio-sound-enabled-description = Воспроизводить звуковую обратную связь для событий интерфейса.
schema-audio-sound-theme-label = Звуковая тема
schema-audio-sound-theme-description = Название звуковой темы XDG. Пусто — определяется автоматически.

# --- power_management ---
schema-power-management-manage-lid-switch-label = Обрабатывать закрытие крышки
schema-power-management-manage-lid-switch-description = Позволить Otto реагировать на крышку вместо того, чтобы оставлять это logind.
schema-power-management-on-lid-close-label = При закрытии крышки
schema-power-management-on-lid-close-description = Что происходит при закрытии крышки ноутбука. Засыпает, как задано в «Режиме сна».
schema-power-management-on-power-button-label = При нажатии кнопки питания
schema-power-management-on-power-button-description = Что происходит при нажатии аппаратной кнопки питания. Сон следует «Режиму сна».

# --- lock ---
schema-lock-locker-command-label = Команда экрана блокировки
schema-lock-locker-command-description = Программа блокировки, запускаемая для блокировки сеанса.
schema-lock-locker-args-label = Аргументы экрана блокировки
schema-lock-locker-args-description = Аргументы, передаваемые программе блокировки.
schema-lock-on-suspend-label = Блокировать при переходе в сон
schema-lock-on-suspend-description = Блокировать экран перед переходом компьютера в сон, чтобы он просыпался на экране блокировки.

# --- login ---
schema-login-greeter-command-label = Команда экрана приветствия
schema-login-greeter-command-description = Приветственный экран, запускаемый в режиме входа.
schema-login-greeter-args-label = Аргументы экрана приветствия
schema-login-greeter-args-description = Аргументы, передаваемые экрану приветствия.

# --- search ---
schema-search-folders-label = Индексируемые папки
schema-search-folders-description = Папки, которые просматривает индекс файлов, со всем содержимым. ~ — ваша домашняя папка.
schema-search-skip-code-repositories-label = Пропускать репозитории кода
schema-search-skip-code-repositories-description = Не индексировать папки, внутри которых есть папка .git.
schema-search-index-removable-drives-label = Искать на съёмных дисках
schema-search-index-removable-drives-description = Индексировать флешки и другие диски, пока они подключены.

# --- rendering ---
schema-rendering-renderer-label = Движок отрисовки
schema-rendering-renderer-description = GPU API, через который Otto рисует в сеансе, запущенном с экрана приветствия. Сеансы в окне всегда используют OpenGL.

# --- appswitcher ---
schema-appswitcher-follow-cursor-label = Переключатель следует за указателем
schema-appswitcher-follow-cursor-description = Показывать переключатель окон на выводе, где находится указатель.
schema-appswitcher-colorize-icons-label = Тонировать значки переключателя
schema-appswitcher-colorize-icons-description = Применять тонирование значков Dock и к переключателю окон. Ничего не делает, пока тонирование Dock выключено.


## Late additions

# The auto-detect entry in a theme pop-up, offered when no theme is set.
settings-choice-automatic = Автоматически
settings-choice-system-language = Системный язык


## Accent colour names
##
## The named accents Otto offers. Colour names, translated the way the
## platform names colours — not invented.

settings-choice-accent-blue = Синий
settings-choice-accent-purple = Фиолетовый
settings-choice-accent-pink = Розовый
settings-choice-accent-red = Красный
settings-choice-accent-orange = Оранжевый
settings-choice-accent-yellow = Жёлтый
settings-choice-accent-green = Зелёный
settings-choice-accent-mint = Мятный
settings-choice-accent-teal = Бирюзовый
settings-choice-accent-cyan = Голубой
settings-choice-accent-indigo = Индиго
settings-choice-accent-brown = Коричневый
settings-choice-accent-graphite = Графитовый
# A workspace nobody has named, in the switcher and expose. `number` counts
# from 1. Follow the platform's own word for a virtual desktop.
workspace-numbered = Рабочий стол { $number }


## Launcher

# What the search field says when empty. It names the mode, because the
# launcher has three and the field is the only thing that says which is up.
launcher-search-everything = Поиск приложений и окон…
launcher-search-apps = Поиск приложений…
launcher-search-windows = Поиск окон…
# What is typed matched nothing.
launcher-no-results = Нет результатов
# Ask mode: what is typed is a request for an AI agent, not a search.
launcher-search-ask = Спросить агента…
# Ask mode, with an agent picked from the list: the empty field says whose
# request it is. { $agent } is the agent's name.
launcher-search-ask-agent = Спросить @{ $agent }…
# Ask mode, once a request has been sent: the empty field takes the next one.
launcher-search-ask-more = Задать ещё вопрос…
# Agents mode: what is typed narrows the list of agent sessions to pick one
# to open.
launcher-search-agents = Поиск сеансов агентов…
# Agents mode: a session in the list. Its title, when it has none yet.
launcher-agents-untitled = Сеанс без названия
# Agents mode: what a session in the list is doing, before its folder.
launcher-agents-idle = Неактивен
launcher-agents-done = Готово
launcher-agents-working = Работает
launcher-agents-needs-input = Ждёт ответа
launcher-agents-error = Ошибка
launcher-agents-none = Сеансов агентов пока нет
canvas-sessions-heading = Агенты
stash-drop-invite = Перетащите файлы сюда, чтобы добавить в подборку
# Ask mode: the files that go with a request, under it in the log, or above
# the field before it is sent. { $files } is their names, comma-separated.
# Ask mode, while an existing session is being opened to continue it.
launcher-ask-opening = Открытие сеанса…
launcher-ask-loading = Загрузка беседы…
# The session is going to its terminal window.
launcher-ask-handing-over = Продолжение в терминале…
launcher-ask-handing-over-busy = По завершении текущей работы — продолжение в терминале…
# The terminal window's title, as the dock shows it.
launcher-ask-window-title = Ask: @{ $agent }: { $title }
launcher-ask-window-title-agent = Ask: @{ $agent }
launcher-ask-window-title-plain = Ask: { $title }
launcher-ask-window-title-bare = Ask
# Ask mode: the last line of the log above the field, saying what the agent is
# doing now.
launcher-ask-starting = Запуск: { $agent }…
launcher-ask-starting-agent = Запуск агента…
launcher-ask-thinking = Думает…
launcher-ask-writing = Пишет…
launcher-ask-running = Выполняется: { $tool }…
launcher-ask-working = Работает…
launcher-ask-sending = Отправка следующего сообщения…
# The agent asked for permission; its answers are the rows under the field.
launcher-ask-waiting = Ждёт ответа ниже
# Ask mode: the line under the status naming the agent and the mode it is in.
# The agent is shown as a handle, like "@Claude"; the mode's name follows in a
# pill of its own, and the hint after it, only when the agent has more than one
# mode. Keep the hint's brackets: they hold it apart from the mode.
launcher-ask-agent = @{ $agent }
launcher-ask-mode-hint = (Shift+Tab — переключение)
# Ask mode: a tool call the agent made, in the log. { $tool } is the command or
# file, as the agent names it.
launcher-ask-step-running = ▸ { $tool }
launcher-ask-step-done = ✓ { $tool }
launcher-ask-step-failed = ✗ { $tool }
launcher-ask-step-denied = Отклонено: { $tool }
# Ask mode: under a request in the log, what became of it.
launcher-ask-queued = В очереди
launcher-ask-cancelled = Отменено
launcher-ask-failed = Ошибка: { $error }
# Ask mode, when the agent service is not running to take a request.
launcher-ask-unreachable = Служба агентов не запущена
# Ask mode: the agent asked the person something (a choice, a value, a link to
# open). The rows under the field are the answers; these are their labels.
launcher-input-yes = Да
launcher-input-no = Нет
launcher-input-continue = Продолжить
launcher-input-skip = Пропустить вопрос
launcher-input-decline = Не отвечать
launcher-input-open-link = Открыть ссылку
# Sends a request that only asked to open a link.
launcher-input-done = Готово
launcher-input-send = Отправить ответы
# Beside an option the agent suggests.
launcher-input-suggested = Рекомендуется
# What the empty field says while it takes the answer.
launcher-input-type-answer = Ответ…
launcher-input-type-number = Число…
launcher-input-type-other = Или свой ответ…
# In the log, above a question when the agent asked several.
launcher-input-progress = Вопрос { $current } из { $total }
# In the log, a question already answered, and its answer.
launcher-input-answer = { $question }: { $answer }
launcher-input-skipped = Пропущено
# In the log, under a request nobody answered the usual way.
launcher-input-declined = Отклонено
launcher-input-dismissed = Закрыто
launcher-input-unanswered = Нет ответа
# In the log, under a question, when the answer typed can’t be taken.
launcher-input-error-empty = Нужен ответ
launcher-input-error-number = Нужно число
launcher-input-error-integer = Нужно целое число
launcher-input-error-min = Должно быть не меньше { $min }
launcher-input-error-max = Должно быть не больше { $max }
launcher-input-error-short = { $min ->
        [one] Нужно не меньше { $min } символа
        [few] Нужно не меньше { $min } символов
        [many] Нужно не меньше { $min } символов
       *[other] Нужно не меньше { $min } символа
    }
launcher-input-error-long = { $max ->
        [one] Не больше { $max } символа
        [few] Не больше { $max } символов
        [many] Не больше { $max } символов
       *[other] Не больше { $max } символа
    }
launcher-input-error-pick-min = Нужно выбрать не меньше { $min }
launcher-input-error-pick-max = Можно выбрать не больше { $max }

# The badge on a result row, saying what kind of thing it is. Very short —
# it sits in a small pill beside the result.
launcher-badge-app = Приложение
launcher-badge-window = Окно
launcher-badge-calc = Калькулятор


## Agent service

## The dialog otto-agents puts up when an agent asks to use a tool. The
## sentence is composed by the service and drawn by the islands.

# { $agent } is the agent's name; { $action } one of the phrases below.
agents-permission-title = { $agent } хочет { $action }
# What the tool does, by kind. Each completes "{ $agent } wants to …".
agents-permission-read = прочитать файл
agents-permission-edit = изменить файл
agents-permission-delete = удалить файл
agents-permission-move = переместить файл
agents-permission-search = выполнить поиск
agents-permission-execute = выполнить команду
agents-permission-fetch = получить данные из интернета
agents-permission-switch-mode = изменить принцип работы
agents-permission-tool = использовать инструмент
# The dialog's body: the session's folder, as ~/… when it is under home.
agents-permission-in-folder = в { $folder }
# The dialog's own words for the answer buttons, chosen by the option's kind
# rather than the agent's label, which the agent could word misleadingly.
agents-permission-allow = Разрешить
agents-permission-allow-always = Всегда разрешать
agents-permission-reject = Отклонить
agents-permission-reject-always = Никогда не разрешать
# The button that hands the question to the Ask window instead.
agents-permission-open-in-ask = Открыть в Ask
# The same button for a session started in Preview about a file: the
# question opens there, beside the file. Use the app's name as in its menu entry.
agents-permission-open-in-preview = Открыть в Studio


## Emoji picker

# What the search field says when empty.
emoji-search = Поиск эмодзи…
# Shown in the grid when nothing matches what was typed.
emoji-no-results = Эмодзи не найдены
# The section and tab titles. These are Unicode's own category names, and
# the CLDR translations of them are the reference where one exists.
emoji-group-recent = Недавние
emoji-group-smileys = Смайлики и эмоции
emoji-group-people = Люди и тело
emoji-group-nature = Животные и природа
emoji-group-food = Еда и напитки
emoji-group-travel = Путешествия и места
emoji-group-activities = Занятия
emoji-group-objects = Предметы
emoji-group-symbols = Символы
emoji-group-flags = Флаги


## Login, lock and authentication
##
## The greeter, the lock screen, and the panel both of them draw. Text that
## arrives from PAM or greetd at runtime is not here: those localise
## themselves, and restating them would be guessing at another program's words.
# Button under the login/lock card, offered only while the fingerprint reader
# is being waited on: it abandons the finger and asks for a password instead.
# The button sizes itself to the text, but it sits on a card 380pt wide — keep
# it to roughly 20 characters so it does not overhang.
auth-enter-password = Ввести пароль

# Stands in for the person's name above the field when nobody has been
# identified yet — the greeter before a username is typed. Drawn 22pt bold and
# centred on a 380pt card; two or three words at most.
auth-sign-in = Вход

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
greeter-prompt-username = Имя пользователя

# Label above the input field once a password is what is being asked for.
# Replaces the username label in the same place, same width.
greeter-prompt-password = Пароль

# Label above the field during the pause between the username being submitted
# and the login service asking its first question. It replaces the prompt, so
# it must fit the same one-line slot. Ends in an ellipsis: work is in progress.
greeter-prompt-authenticating = Аутентификация…

# Status line under the field: the login service (greetd) could not be reached
# or stopped responding mid-login. { $error } is the operating system's own
# error text and arrives in English. The line is clipped, not wrapped, so keep
# the part before the error short.
greeter-error-service-unavailable = Служба входа недоступна: { $error }

# Status line under the field: the login service closed the connection while a
# login was in progress. The screen has returned to the username field.
greeter-error-service-gone = Служба входа разорвала соединение

# Status line under the field: the session was asked to start and the login
# screen is still here several seconds later, so the session did not launch.
# { $session } is the session's own name from its .desktop file ("Otto",
# "GNOME") and is never translated.
greeter-error-session-did-not-start = Сеанс { $session } не запустился

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the session starts. One short line.
greeter-status-authenticated = Аутентификация пройдена

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
greeter-status-place-finger = Приложите палец к сканеру

# As above, for a swipe reader rather than one you rest a finger on.
greeter-status-swipe-finger = Проведите пальцем по сканеру

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names, in the middle of the sentence
# — reorder the line freely, but keep it to the same one clipped line. The
# lock screen says the same thing in lock-status-*-named-finger; the two are
# separate keys because the two screens are separate places.
greeter-status-place-named-finger = Коснитесь сканера { $finger }
greeter-status-swipe-named-finger = Проведите по сканеру { $finger }

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
greeter-status-no-match = Отпечаток не распознан

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
greeter-status-waiting-for-reader = Ожидание сканера отпечатков…

# Replaces the input field entirely once the login has succeeded and the
# session is being launched. Centred on the card, one short line.
greeter-status-starting-session = Запуск сеанса…

# Status line under the field: the system refused the suspend request from the
# login screen (a policy decision, not a failure). One short line.
greeter-power-suspend-denied = Переход в спящий режим не разрешён

# As above, for the restart request.
greeter-power-restart-denied = Перезагрузка не разрешена

# As above, for the shut down request.
greeter-power-shutdown-denied = Выключение не разрешено

# Status line under the field: the suspend request could not be run at all —
# the system tool behind it is missing or failed to launch. One short line.
greeter-power-suspend-failed = Не удалось перейти в спящий режим

# As above, for the restart request.
greeter-power-restart-failed = Не удалось перезагрузить

# As above, for the shut down request.
greeter-power-shutdown-failed = Не удалось выключить

### otto-lock — the lock screen shown over a running session.
### Everything here is drawn on the unlock card, centred on each screen.
### The card is narrow: the prompt sits above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field on the lock screen. Also the fallback when the
# authentication stack asks a question with no readable text of its own.
# One line, above a field roughly 20 characters wide — one or two words.
lock-prompt-password = Пароль

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the screen unlocks. One short line.
lock-status-authenticated = Аутентификация пройдена

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
lock-status-place-finger = Приложите палец к сканеру

# As above, for a swipe reader rather than one you rest a finger on.
lock-status-swipe-finger = Проведите пальцем по сканеру

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names below, in the middle of the
# sentence — reorder the line freely, but keep it to the same one clipped line.
lock-status-place-named-finger = Коснитесь сканера { $finger }
lock-status-swipe-named-finger = Проведите по сканеру { $finger }

# The ten fingers a fingerprint reader can ask for by name, as they appear
# inside the two lines above and nowhere else. Lower case, no article: the
# sentence supplies it. If the local grammar needs an article or a possessive
# glued to the name, move it out of the sentence and into these instead.
auth-finger-left-thumb = левым большим пальцем
auth-finger-left-index = левым указательным пальцем
auth-finger-left-middle = левым средним пальцем
auth-finger-left-ring = левым безымянным пальцем
auth-finger-left-little = левым мизинцем
auth-finger-right-thumb = правым большим пальцем
auth-finger-right-index = правым указательным пальцем
auth-finger-right-middle = правым средним пальцем
auth-finger-right-ring = правым безымянным пальцем
auth-finger-right-little = правым мизинцем

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
lock-status-no-match = Отпечаток не распознан

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
lock-status-waiting-for-reader = Ожидание сканера отпечатков…

# Status line under the field: the lock screen could not work out whose
# session it is locking, so there is no account to authenticate against.
# Rare, and not recoverable from the lock screen. One line.
lock-error-no-user = Нет пользователя для аутентификации

# Status line under the field: the authentication stack stopped answering
# part-way through an attempt. The card offers another try afterwards.
lock-error-service-failed = Сбой службы аутентификации

# Status line under the field: the account name of the locked session cannot
# be used for authentication (it contains something the stack rejects).
lock-error-invalid-user = Недопустимое имя пользователя

# Status line under the field: the authentication stack could not be started
# at all, so no password can be checked.
lock-error-unavailable = Аутентификация недоступна

# Status line under the field: an attempt failed and the authentication stack
# gave no reason. { $status } is its numeric result code, shown so a support
# request has something to quote; do not translate it.
lock-error-auth-failed = Аутентификация не пройдена ({ $status })

# Status line under the field: the system refused the suspend request from the
# lock screen (a policy decision, not a failure). One short line.
lock-power-suspend-denied = Переход в спящий режим не разрешён

# As above, for the restart request.
lock-power-restart-denied = Перезагрузка не разрешена

# As above, for the shut down request.
lock-power-shutdown-denied = Выключение не разрешено

# Status line under the field: the suspend request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
# The line is clipped, not wrapped, so keep the part before the error short.
lock-power-suspend-failed = Не удалось перейти в спящий режим: { $error }

# As above, for the restart request.
lock-power-restart-failed = Не удалось перезагрузить: { $error }

# As above, for the shut down request.
lock-power-shutdown-failed = Не удалось выключить: { $error }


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
peek-fact-kind = Тип
# Column heading for the file's size on disk. Max ~12 characters.
peek-fact-size = Размер
# Column heading for an image's or a video's pixel dimensions. Max ~12 characters.
peek-fact-dimensions = Размеры
# Column heading for a video's or an audio track's running time. Max ~12 characters.
peek-fact-duration = Длительность
# Column heading for an image's total pixel count, in megapixels. Max ~12 characters.
peek-fact-pixels = Пиксели
# Column heading for a PDF's page count. Max ~12 characters.
peek-fact-pages = Страницы
# Column heading for a PDF's document title, taken from the document itself.
# Max ~12 characters.
peek-fact-title = Название
# Column heading for a song's performer, from its ID3 tags. Max ~12 characters.
peek-fact-artist = Исполнитель
# Column heading for a song's album, from its ID3 tags. Max ~12 characters.
peek-fact-album = Альбом
# Column heading for a song's year of release, from its ID3 tags. Max ~12 characters.
peek-fact-year = Год

# Subtitle of the card for a file that is zero bytes long. Shown under the
# file's name in place of its type.
peek-empty-file = Пустой файл
# Subtitle for an image with too many pixels to decode safely. Its real
# dimensions are still listed below it.
peek-image-too-large = Слишком большое для просмотра
# The value beside "Pixels" on that card. $count is a whole number of
# megapixels.
peek-megapixels =
    { $count ->
        [one] { $count } мегапиксель
        [few] { $count } мегапикселя
        [many] { $count } мегапикселей
       *[other] { $count } мегапикселя
    }
# Subtitle for a PDF when no page rasteriser is installed. $packages is a
# comma-separated list of package names — pdftoppm's package and so on — and
# is not translated. Wraps to two lines if it has to.
peek-pdf-install-rasteriser = Чтобы увидеть страницы, установите один из пакетов: { $packages }
# Which page of a PDF the panel is showing, in the corner of its title strip.
# $page and $pages are whole numbers. Very little room — keep it to a few
# characters, and drop the word for "page" if the language can.
peek-page-of = { $page } / { $pages }


## Preview — chat

# The chat field beside a file in Preview, before anything is typed.
# $name is the file's name.
preview-chat-placeholder = Спросить о { $name }
# Shown in the empty chat beside a file, until something is asked.
preview-chat-empty = Спросите агента об этом файле или попросите изменить его.
# Over the chat field in Preview, when marks drawn on the file will go with
# the next message. $marks lists their numbers ("1, 2"); $count is how many.
preview-chat-marks = { $count ->
    [one] С сообщением уйдёт пометка { $marks }
   *[other] С сообщением уйдут пометки: { $marks }
}


## Peek — listings
##
## A folder or an archive is previewed as a list of what is inside, with one
## summary line under it.

# Summary line for a folder with nothing in it.
peek-empty-folder = Пустая папка
# Summary line for a folder or archive: how many entries it holds. Hidden
# entries are counted.
peek-item-count =
    { $count ->
        [one] { $count } элемент
        [few] { $count } элемента
        [many] { $count } элементов
       *[other] { $count } элемента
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
peek-error-not-previewable = этот файл нельзя просмотреть
# The file's metadata could not be read.
peek-error-stat-file = не удалось получить сведения о файле: { $error }
# The file's bytes could not be read. Also used by the text previewer.
peek-error-read-file = не удалось прочитать файл: { $error }
# The file cannot be rewound, so it cannot be identified and then read.
peek-error-not-seekable = в файле невозможно перемещение
# The worker refused to parse the file because it could not confine itself
# first. Parsing an untrusted file uncontained is not something Otto does.
peek-error-sandbox = не удалось изолировать программу просмотра: { $error }

# Image previewer.
peek-error-read-image = не удалось прочитать изображение: { $error }
# The bytes are an image format this build has no decoder for.
peek-error-image-unsupported = эта сборка не поддерживает такой формат изображения
peek-error-image-no-size = изображение не сообщает свой размер
peek-error-image-decode = изображение не декодировано: { $error }
peek-error-image-readback = не удалось прочитать декодированное изображение

# SVG previewer. "the drawing" means the SVG, as distinct from a photograph.
peek-error-read-drawing = не удалось прочитать рисунок: { $error }
peek-error-drawing-parse = не удалось разобрать рисунок
peek-error-drawing-surface = нет поверхности для его отрисовки
peek-error-drawing-readback = не удалось прочитать готовый рисунок

# Text previewer: the bytes are not text in UTF-8 or in Latin-1.
peek-error-not-text = это не текст ни в одной из читаемых кодировок

# PDF previewer.
peek-error-read-document = не удалось прочитать документ: { $error }
peek-error-page-readback = не удалось прочитать отрисованную страницу

# Folder listing.
peek-error-read-folder = не удалось прочитать папку

## The worker process itself failed. "the previewer" is the separate program
## that parses the file; a person never sees it by name anywhere else, so
## describing it as "the previewer" rather than naming it is deliberate.

peek-error-previewer-missing = не удалось найти программу просмотра: { $error }
peek-error-previewer-start = не удалось запустить программу просмотра: { $error }
peek-error-previewer-no-output = программа просмотра ничего не выдала
peek-error-previewer-unreadable = программа просмотра выдала неразборчивый результат
peek-error-previewer-failed = сбой программы просмотра: { $error }
# The worker was still going after the deadline and was killed.
peek-error-timeout = просмотр этого файла занял слишком много времени

## Islands
##
## The dynamic island: the small dark bubble at the top of the screen that
## grows into a notification card, and the permission dialogs the portal
## raises through it. Space is very tight — a card is about 320 px wide and
## 64 px tall, drawn at 9–13 px.


## Islands — notification card

islands-music-elsewhere = Воспроизводится на другом устройстве
islands-dictation = Слушаю…
islands-dictation-sending = Отправка…
islands-dictation-needs-model = Для диктовки нужна модель
islands-dictation-needs-model-body = Нажмите, чтобы скачать её в Настройках

# The button that dismisses a notification card. Drawn inside a fixed 40 px
# column at 9 px, so it must fit in roughly 7 characters — a shorter word is
# better than a truer one here.
islands-close = Закрыть

# Age of a notification, shown at the bottom right of its card. Under a
# minute old.
islands-elapsed-just-now = только что
# Age of a notification between one minute and an hour old. $count is whole
# minutes. English abbreviates hard ("5m ago") because there is no room for
# more; keep it to about 7 characters.
islands-elapsed-minutes = { $count } мин назад
# Age of a notification an hour or more old. $count is whole hours. Same
# width constraint as above.
islands-elapsed-hours = { $count } ч назад


## Islands — permission dialogs
##
## Default button labels for a dialog raised by the desktop portal — screen
## sharing, file access. An application may supply its own labels instead, in
## which case these are not used. Buttons are side by side and narrow: one
## word each.

# Grants the request outright, when the dialog asks nothing else.
islands-dialog-allow = Разрешить
# Grants the request when the dialog also asks the person to choose something
# — which screen to share, for instance — so it carries them onward rather
# than simply consenting.
islands-dialog-continue = Продолжить
# Refuses the request.
islands-dialog-deny = Запретить


## Islands — agents' questions
##
## An agent (Claude, say) asking the person something: one question a page,
## with the options as rows beneath it. The dialog owns these words, not the
## agent — only the question and its options come from the agent itself.
## Buttons sit side by side and narrow: one word each.

# Sends the answers back to the agent, on the last (or only) question.
islands-dialog-answer = Ответить
# Leaves every question unanswered and lets the agent carry on without them.
islands-dialog-skip = Пропустить
# Goes on to the next question, keeping what has been picked so far. Shown in
# the place of "Answer" until the last question.
islands-dialog-next = Далее
# Goes back to the question before. A small button at the top-left corner; the
# chevron pointing back is drawn, so the word alone belongs here.
islands-dialog-back = Назад
# Which question of how many this is: a caption on its own line between the
# options and the buttons, shown whenever there is more than one question.
islands-dialog-page = { $current } из { $total }
# Under a question that takes any number of answers, where the rows are
# toggles rather than a single choice. No full stop: it is a hint, not a
# sentence of instructions.
islands-dialog-multi-hint = Выберите все подходящие


## Accessibility
##
## Spoken by a screen reader, never drawn on screen, so these are the only
## strings in the catalogue with no width limit — say the whole thing rather
## than abbreviating. They name parts of the desktop a sighted person
## recognises by shape: read them as answers to "what is this?".

a11y-dock = Док
a11y-app-running = Запущено
a11y-app-not-running = Не запущено
a11y-app-switcher = Переключатель программ
a11y-windows = Окна
a11y-workspaces = Рабочие столы
a11y-untitled-window = Окно без названия
a11y-menu-bar = Строка меню
a11y-status = Состояние
a11y-tray-item = Элемент { $number }
a11y-notifications = Уведомления
a11y-categories = Категории
a11y-search-settings = Поиск настроек
a11y-results = Результаты
a11y-settings = Настройки
a11y-preview = Просмотр
a11y-preview-page = Просмотр, страница { $page } из { $pages }
a11y-preview-pages = Просмотр, { $pages } страниц
a11y-preview-shortened = Просмотр, сокращённый

## The Photos view

files-view-photos = Фото
files-photos-day = { $weekday }, { $day } { $month }
files-photos-day-year = { $weekday }, { $day } { $month } { $year }
files-photos-undated = Без даты
files-photos-other = Другие файлы
files-photos-summary = { $images }, { $folders }
files-photos-images =
    { $count ->
        [one] { $count } изображение
        [few] { $count } изображения
        [many] { $count } изображений
       *[other] { $count } изображения
    }
files-photos-folders =
    { $count ->
        [one] { $count } папка
        [few] { $count } папки
        [many] { $count } папок
       *[other] { $count } папки
    }

files-weekday-sun = Воскресенье
files-weekday-mon = Понедельник
files-weekday-tue = Вторник
files-weekday-wed = Среда
files-weekday-thu = Четверг
files-weekday-fri = Пятница
files-weekday-sat = Суббота

files-month-long-jan = января
files-month-long-feb = февраля
files-month-long-mar = марта
files-month-long-apr = апреля
files-month-long-may = мая
files-month-long-jun = июня
files-month-long-jul = июля
files-month-long-aug = августа
files-month-long-sep = сентября
files-month-long-oct = октября
files-month-long-nov = ноября
files-month-long-dec = декабря
files-photos-month =
    { $number ->
        [1] Январь { $year }
        [2] Февраль { $year }
        [3] Март { $year }
        [4] Апрель { $year }
        [5] Май { $year }
        [6] Июнь { $year }
        [7] Июль { $year }
        [8] Август { $year }
        [9] Сентябрь { $year }
        [10] Октябрь { $year }
        [11] Ноябрь { $year }
        [12] Декабрь { $year }
       *[other] { $month } { $year }
    }
files-photos-folders-title = Папки
files-photos-group-day = По дням
files-photos-group-month = По месяцам
files-photos-group-none = Без группировки
files-photos-info-kind = Изображение { $format }
files-photos-info-copied = Скопировано
files-photos-info-dimensions = Размеры
files-photos-info-modified = Изменён
files-photos-info-taken = Снято
files-photos-info-where = Где
files-photos-info-camera = Камера
files-photos-info-lens = Объектив
files-photos-info-exposure = Экспозиция
files-photos-info-location = Место
files-photos-info-many =
    { $count ->
        [one] { $count } объект
        [few] { $count } объекта
        [many] { $count } объектов
       *[other] { $count } объекта
    }


## otto-authorize — the panel that asks for the password before a sensitive setting changes.
## The reason line is composed by Otto from the setting and the value asked for; { $value } is the program or options, quoted.

authorize-cancel = Отмена
authorize-error-failed = Не удалось пройти проверку подлинности
authorize-path-in = { $name } (в { $dir })
polkit-unknown-program = Неизвестная программа

## Settings › Privacy: what apps were allowed, read from xdg-permission-store.

settings-pane-notifications = Уведомления
notifications-do-not-disturb = Не беспокоить
notifications-do-not-disturb-detail = Новые уведомления сразу уходят в стопку и не открываются, кроме срочных
notifications-show-in-top-bar = Показывать на верхней панели
notifications-show-in-top-bar-detail = Колокольчик с меню, чтобы включать и выключать «Не беспокоить»
notifications-group-apps = Приложения
notifications-apps-none = Ни одно приложение ещё не отправляло уведомлений
notifications-delivery-banners = Баннеры
notifications-delivery-stack-only = Только стопка
notifications-delivery-off = Выкл.

privacy-applies-to-unsandboxed = относится ко всем приложениям вне песочницы
privacy-app-unsandboxed = Приложения вне песочницы
privacy-decision-allow = Разрешать
privacy-decision-ask = Спрашивать
privacy-decision-deny = Не разрешать
privacy-forget = Забыть
privacy-group-screen = Доступ к экрану
privacy-reading = Чтение…
privacy-remembered-by = запомнено в { $desktop }
privacy-remote-desktop = Управляет мышью и клавиатурой и видит экран
privacy-reset = Сбросить
privacy-screencast = Записывает экран
privacy-screencast-monitor = Записывает экран { $screen }
privacy-screencast-window = Записывает окно
privacy-screen-none = Ни одному приложению не запомнено разрешение на доступ к экрану
privacy-screenshot = Делает снимки экрана
privacy-screenshot-allowed = Делает снимки экрана без запроса
privacy-screenshot-denied = Не может делать снимки экрана
privacy-store-unavailable = Не удаётся прочитать, что разрешено приложениям
privacy-store-unavailable-detail = Хранилище разрешений (xdg-permission-store из xdg-desktop-portal) недоступно
settings-pane-privacy = Конфиденциальность

screencast-picker-remember = Запомнить для { $app }

## Users pane

settings-pane-account = Пользователи
settings-account-picture = Изображение
settings-account-picture-detail = Показывается на экранах входа и блокировки
settings-account-choose-picture = Выбрать изображение
settings-account-picture-unreadable = Otto не может прочитать этот файл как изображение
settings-account-full-name = Полное имя
settings-account-name = Имя учётной записи
settings-account-type = Тип учётной записи
settings-account-type-administrator = Администратор
settings-account-type-standard = Обычная
settings-account-no-accountsservice = Здесь это изменить нельзя: AccountsService не запущен
settings-account-not-permitted = Система не разрешила это изменение
settings-group-password = Пароль
settings-account-current-password = Текущий пароль
settings-account-new-password = Новый пароль
settings-account-confirm-password = Подтвердите новый пароль
settings-account-change-password = Изменить пароль
settings-account-change-password-ellipsis = Изменить пароль…
settings-account-password-detail = Нужен для входа, разблокировки экрана и подтверждения изменений
settings-account-password-changing = Изменение пароля…
settings-account-password-changed = Пароль изменён
settings-account-password-missing = Введите текущий пароль и новый
settings-account-password-mismatch = Новые пароли не совпадают
settings-account-password-same = Новый пароль совпадает с текущим
settings-account-password-wrong-current = Текущий пароль неверен
settings-account-password-failed = Не удалось изменить пароль
settings-account-reset-password-ellipsis = Сбросить пароль…
settings-account-reset-detail = Задать новый пароль для этой учётной записи
settings-account-working = Ожидание системы…
settings-users-you = { $kind } · Вы
settings-users-reset-title = Сброс пароля: { $name }
settings-users-reset-action = Сбросить пароль
settings-users-add-title = Добавить пользователя
settings-users-add-action = Добавить пользователя
settings-users-delete-title = Удалить { $name }?
settings-users-delete-body = Этот пользователь больше не сможет войти. Его домашняя папка сохранится.
settings-users-delete-action = Удалить пользователя
settings-users-invalid-name = Имя учётной записи начинается со строчной латинской буквы и содержит только a–z, 0–9, - и _
settings-users-name-taken = Учётная запись с таким именем уже есть
settings-users-password-missing = Введите пароль для учётной записи

## Настройки › Диктовка

settings-pane-dictation = Диктовка
settings-dictation-intro = Речь набирается в текстовое поле и распознаётся на этом компьютере. Ctrl+D включает диктовку в лаунчере, Ctrl+Alt+M — в других приложениях. Если текстовое поле не в фокусе, слова уходят в Ask.
settings-dictation-model = Модель
settings-dictation-model-missing = { $name } ещё не загружена ({ $size }). Загрузите её, чтобы начать диктовать.
settings-dictation-models = Модели
settings-dictation-models-checking = Проверка…
settings-dictation-models-unavailable = Речевая служба otto-stt не установлена или не запустилась.
settings-dictation-download = Загрузить
settings-dictation-cancel = Отмена
settings-dictation-use = Использовать
settings-dictation-remove = Удалить
settings-dictation-show = Показать
settings-dictation-hide = Скрыть
settings-dictation-more-models = Ещё моделей: { $count }
settings-dictation-fewer-models = Меньше моделей
settings-dictation-more-models-detail = Для других языков или крупнее и точнее.
settings-dictation-in-use = Используется
settings-dictation-downloading = Загрузка… { $done } из { $total }
settings-dictation-download-failed = Загрузка не завершилась: { $error }
settings-dictation-language = Язык
settings-dictation-language-auto = Автоматически
settings-dictation-language-detail = Язык речи. Многоязычные модели определяют его сами в режиме «Автоматически».
settings-dictation-sounds = Звуки
settings-dictation-sounds-detail = Звук, когда микрофон включается, и другой, когда выключается
settings-dictation-caps-lock = Диктовка клавишей Caps Lock
settings-dictation-caps-lock-detail = Caps Lock включает и выключает диктовку вместо фиксации заглавных букв. Его индикатор горит, пока диктовка слушает
settings-dictation-caps-lock-remapped = Параметры клавиатуры уже дают Caps Lock другую роль, и она остаётся
settings-dictation-autostart = Запускать диктовку при входе
settings-dictation-autostart-detail = Запускает otto-dictate вместе с сеансом, как верхнюю панель. Действует со следующего входа

## Studio — menus and the keyboard shortcuts sheet

studio-menu-file = Файл
studio-menu-edit = Правка
studio-menu-marks = Пометки
studio-menu-view = Вид
studio-menu-help = Справка
studio-close = Закрыть окно
studio-undo = Отменить
studio-redo = Повторить
studio-copy = Копировать
studio-select-all = Выбрать всё
studio-pen = Показать агенту
studio-show-marks = Показывать пометки
studio-delete-mark = Удалить последнюю пометку
studio-zoom-in = Увеличить
studio-zoom-out = Уменьшить
studio-zoom-fit = По размеру окна
studio-previous-page = Предыдущая страница
studio-next-page = Следующая страница
studio-sidebar = Показывать страницы
studio-chat = Показывать чат
studio-shortcuts = Сочетания клавиш
studio-sheet-document = Документ
studio-sheet-chat = Чат
studio-sheet-scroll = Прокрутка
studio-sheet-page = Следующий экран
studio-sheet-ends = Начало и конец
studio-sheet-zoom-pointer = Масштаб у указателя
studio-sheet-stop = Отложить перо
studio-sheet-send = Отправить
studio-sheet-dictate = Диктовать
studio-sheet-stop-agent = Остановить агента
studio-sheet-to-document = Вернуться к документу
studio-sheet-cmd = Cmd работает везде, где Ctrl
# Toggle: the strip of tools that fill in and mark up a PDF, written into
# the file itself.
studio-markup = Инструменты разметки
# Writes a PDF's form and markup changes over the file.
studio-save = Сохранить
# Saves the PDF under another name or in another folder, and carries on with that file.
studio-save-as = Сохранить как…
# The save dialog's title.
studio-save-as-title = Сохранить копию
studio-open-title = Открыть в Studio
studio-open-filter-all = Изображения и документы
studio-open-filter-pictures = Изображения
studio-pick-hint = Выберите файл, чтобы открыть
# The line under the file's name in the header: how many pages it has.
studio-subtitle-pages =
    { $count ->
        [one] { $count } страница
        [few] { $count } страницы
        [many] { $count } страниц
       *[other] { $count } страницы
    }
# The same line, while the file holds changes not yet saved.
studio-subtitle-edited = Изменено
# Asked when a window with unsaved changes is closed. $name is the file's name.
studio-close-title = Сохранить изменения в «{ $name }»?
studio-close-body = Если не сохранить изменения, они будут потеряны.
studio-close-discard = Не сохранять
studio-close-cancel = Отмена
# Asked when saving would replace changes made to the file by another app
# since it was opened. $name is the file's name.
studio-changed-title = Файл «{ $name }» изменён на диске
studio-changed-body = Сохранение заменит изменения, сделанные в другом месте.
# Saves over the file anyway, replacing the changes made elsewhere.
studio-changed-overwrite = Всё равно сохранить
# Shown when a PDF's changes couldn't be written; the reason follows on its
# own line. $name is the file's name.
studio-save-failed-title = Не удалось сохранить «{ $name }»
studio-save-failed-body = Чтобы не потерять изменения, сохрани копию в другом месте.
# Deletes the highlight, drawing, text or signature selected on the page.
studio-delete-selection = Удалить выбранное
studio-sheet-next-field = Следующее поле формы
# The card a signature is drawn on, once, before it is placed on a PDF.
studio-signature-title = Нарисуй подпись
studio-signature-hint = Распишись над линией
studio-signature-clear = Очистить
studio-signature-cancel = Отмена
studio-signature-done = Готово
studio-menu-markup = Разметка
studio-markup-select = Выбрать
studio-markup-highlight = Выделить
studio-markup-underline = Подчеркнуть
studio-markup-strike-out = Зачеркнуть
studio-markup-draw = Рисовать
studio-markup-text = Текст
studio-markup-signature = Подпись
studio-new-signature = Нарисовать новую подпись…
studio-signature-from-photo = Сделать фото…
studio-manage-signatures = Управление подписями…
studio-signature-row = Подпись { $number }
studio-photo-title = Подпись с фотографии
studio-photo-hint = Распишись на белой бумаге и поднеси её к камере.
studio-photo-asking = Запрос доступа к камере…
studio-photo-starting = Запуск камеры…
studio-photo-no-camera = Камера не найдена
studio-photo-refused = Studio не разрешено использовать камеру
studio-photo-failed = Камера перестала работать
studio-photo-picture-failed = Не удалось открыть изображение
studio-photo-result-empty = Здесь появится твоя подпись
studio-photo-contrast = Контраст
studio-photo-choose = Выбрать изображение…
studio-photo-use = Использовать
studio-photo-open-title = Выбери изображение с подписью
studio-manage-title = Твои подписи
studio-manage-empty = Подписей пока нет
studio-manage-delete = Удалить

## Network: the top bar's indicator, its password dialog, and the Settings pane

settings-pane-network = Сеть
settings-network-reading = Чтение сети…
settings-network-unavailable = NetworkManager не запущен
settings-network-unavailable-detail = Otto показывает и меняет сеть через NetworkManager. Запусти его или используй средства своей сетевой службы.
settings-network-wifi = Wi-Fi
settings-network-wifi-hard-blocked = Выключено переключателем беспроводной связи на компьютере
settings-network-wifi-soft-blocked = Выключено режимом полёта. Включение Wi-Fi его отменяет.
settings-network-current = Сеть
settings-network-not-connected = Не подключено
settings-show-network = Показывать состояние сети на верхней панели
settings-show-sound = Показывать звук на верхней панели
settings-group-network-status = Состояние
settings-group-network-known = Известные сети
settings-network-kind-wifi = Wi-Fi
settings-network-kind-ethernet = Ethernet
settings-network-kind-vpn = VPN
settings-network-state-connected = Подключено
settings-network-state-connecting = Подключение…
settings-network-state-disconnecting = Отключение…
settings-network-state-disconnected = Не подключено
settings-network-state-unplugged = Кабель не подключён
settings-network-state-off = Выключено
settings-network-state-failed = Подключиться не удалось
settings-network-ipv4 = IPv4-адрес
settings-network-router = Маршрутизатор
settings-network-dns = DNS-серверы
settings-network-ipv6 = IPv6-адрес
settings-network-hardware-address = Аппаратный адрес
settings-network-limited = Подключено, но интернет недоступен. Возможно, в браузере ждёт страница входа.
settings-network-known-none = Нет сохранённых сетей
settings-network-known-detail = Подключаться автоматически
settings-network-known-in-use = Используется · Подключаться автоматически
settings-network-forget = Забыть
settings-group-network-connection = Подключение
settings-network-signal = Сигнал
settings-network-signal-weak = Слабый
settings-network-signal-fair = Средний
settings-network-signal-good = Хороший
settings-network-signal-excellent = Отличный
settings-network-band = Диапазон
settings-network-band-value = { $band }, канал { $channel }
settings-network-link-rate = Скорость соединения
settings-network-security = Защита
settings-network-security-open = Нет
settings-network-security-wpa2 = WPA2 Personal
settings-network-security-wpa3 = WPA3 Personal
settings-network-security-enterprise = WPA Enterprise
settings-network-bssid = Точка доступа
settings-group-network-tcpip = TCP/IP — { $name }
settings-group-network-options = Параметры — { $name }
settings-network-mac-wifi = Частный адрес Wi-Fi
settings-network-mac-wired = Частный адрес
settings-network-mac-off = Выкл.
settings-network-mac-stable = Постоянный для этой сети
settings-network-mac-random = Меняется со временем
settings-network-mac-unset = По умолчанию
settings-network-mac-preserve = Как у устройства
settings-network-mac-detail = Начнёт действовать при следующем подключении
settings-network-metered = Лимитное подключение
settings-network-metered-detail = Приложения, которые это учитывают, откладывают большие загрузки
settings-network-metered-auto = Автоматически
settings-network-metered-on = Вкл.
settings-network-metered-off = Выкл.
settings-network-metered-now = Лимитное
settings-network-metered-yes = Да
settings-network-metered-guessed = Да (предположительно)
settings-network-password = Пароль
settings-network-password-show = Показать…
settings-network-password-detail = Посмотреть или поделиться QR-кодом
settings-network-password-reading = Чтение пароля…
settings-network-password-not-stored = Пароль не сохранён вместе с этой сетью, поэтому его нельзя показать
settings-network-password-enterprise = Эта сеть входит через учётную запись, пароля для передачи нет
settings-network-password-denied = Нет разрешения на чтение пароля этой сети
settings-network-share-body = Наведите камеру телефона на код, чтобы подключиться к этой сети.
settings-network-share-open = У этой сети нет пароля. Наведите камеру телефона на код, чтобы подключиться.
settings-network-share-too-long = Имя и пароль слишком длинные для кода.
settings-network-share-done = Готово
settings-network-settings-for = Настройки для
settings-network-configure-ipv4 = Конфигурация IPv4
settings-network-configure-ipv6 = Конфигурация IPv6
settings-network-method-dhcp = Автоматически (DHCP)
settings-network-method-auto = Автоматически
settings-network-method-dhcp-only = Автоматически, только DHCP
settings-network-method-manual = Вручную
settings-network-method-link-local = Только локальная связь
settings-network-method-shared = Общий доступ к соединению
settings-network-method-off = Выключено
settings-network-router-v6 = IPv6-маршрутизатор
settings-network-address-detail-v4 = С префиксом, например 192.168.1.20/24
settings-network-address-detail-v6 = С префиксом, например fd00::20/64
settings-group-network-dns = DNS
settings-network-dns-auto = Автоматический DNS
settings-network-dns-auto-detail = Спрашивать и серверы, которые предлагает сеть
settings-network-dns-detail = Опрашиваются первыми. Несколько — через запятую.
settings-network-dns-search = Домены поиска
settings-network-dns-search-detail = Добавляются к именам без точки. ~домен только направляет.
settings-network-dns-in-use = Используемые серверы
settings-network-changes = Изменения
settings-network-revert = Отменить
settings-network-apply = Применить
settings-network-unsaved = Ещё не применено
settings-network-applying = Применение…
settings-network-apply-failed = NetworkManager отклонил изменение: { $reason }
settings-network-error-no-address = Для { $family } выбрано «Вручную», но адреса нет.
settings-network-error-bad-address = { $family }: «{ $value }» — не адрес с префиксом.
settings-network-error-bad-router = { $family }: «{ $value }» — не адрес маршрутизатора.
settings-network-error-address-v4 = IPv4-адрес ещё не дописан.
settings-network-error-address-v6 = IPv6-адрес ещё не дописан.
settings-network-error-bad-dns = «{ $value }» — не адрес DNS-сервера.
settings-network-error-bad-domain = «{ $value }» — не имя домена.
settings-network-ethernet-no-profile = Проводное подключение ещё не сохранено. Когда кабель подключён, NetworkManager его создаёт.
settings-group-network-vpn = VPN
settings-network-vpn-none = Нет VPN-подключений
settings-network-vpn-add = Добавить VPN
settings-network-vpn-add-detail = Файл .conf WireGuard или .ovpn OpenVPN
settings-network-vpn-import = Импортировать…
settings-network-vpn-import-title = Импорт VPN
settings-network-vpn-import-filter = Конфигурации VPN
settings-network-vpn-import-unknown = Импортировать можно только файлы .conf WireGuard и .ovpn OpenVPN
settings-network-vpn-import-failed = Не импортировано: { $reason }
settings-network-vpn-import-no-nmcli = Не импортировано: nmcli не установлен
bar-network-wifi = Wi-Fi
bar-network-wifi-hard-blocked = Wi-Fi — выключен переключателем беспроводной связи
bar-network-wifi-soft-blocked = Выключено режимом полёта
bar-network-connecting = { $name } — подключение…
bar-network-secured = Защищена
bar-network-joining = Подключение…
bar-network-join-failed = Не удалось подключиться
bar-network-none-found = Сети не найдены
bar-network-other = Другие сети
bar-network-ethernet-connected = Ethernet — подключено
bar-network-ethernet-connecting = Ethernet — подключение…
bar-network-ethernet-unplugged = Ethernet — кабель не подключён
bar-network-ethernet-disconnected = Ethernet — не подключено
bar-network-disconnect = Отключиться от «{ $name }»
bar-network-settings = Настройки сети…
bar-network-join-other = Подключиться к другой сети…
bar-network-ethernet-connected-speed = Ethernet — подключено, { $speed }
bar-network-channel = канал { $channel }

## Top bar — sound
##
## The speaker in the top bar and the menu under it.

# Captions over the menu's groups: where sound plays, where it is recorded
# from, and the apps playing.
bar-sound-output = Выход
bar-sound-input = Вход
bar-sound-apps = Приложения
# Screen-reader names of the sliders. $app is an app's name, e.g. Firefox.
bar-sound-output-volume = Громкость выхода
bar-sound-input-volume = Громкость входа
bar-sound-app-volume = { $app }: громкость
# Screen-reader names of the round mute buttons beside the sliders.
bar-sound-mute-output = Выключить звук выхода
bar-sound-mute-input = Выключить звук входа
bar-sound-mute-app = Выключить звук: { $app }
bar-sound-app-output-default = По умолчанию
bar-sound-app-follow-default = Как по умолчанию
bar-sound-app-output = { $app }: выход
# Beside each output and input, in the shortcut column: what kind of device
# it is. Virtual is one made in software, such as a mix or an effect.
bar-sound-kind-bluetooth = Bluetooth
bar-sound-kind-usb = USB
bar-sound-kind-hdmi = HDMI
bar-sound-kind-virtual = Виртуальное
bar-sound-kind-built-in = Встроенное
bar-sound-kind-airplay = AirPlay
# The menu's last row, which opens the Mixer app.
bar-sound-open-mixer = Открыть микшер…
bar-sound-recording = Запись
bar-sound-recording-stop-dictation = Остановить диктовку
bar-sound-recording-dictation-settings = Настройки диктовки…
# What a screen reader calls the indicator. $percent is a whole number and
# $device the output's name.
bar-sound-label = Звук, { $percent } %, { $device }
bar-sound-label-muted = Звук выключен, { $device }
bar-sound-label-none = Звук, нет выхода
bar-sound-label-recording = Микрофон использует { $apps }
bar-join-title = Подключиться к «{ $name }»
bar-join-body = Введи пароль этой сети Wi-Fi.
bar-join-body-wep = Введи ключ WEP этой сети Wi-Fi.
bar-join-body-retry = Пароль не принят. Введи его ещё раз.
bar-join-hidden-title = Подключиться к скрытой сети
bar-join-hidden-body = Введи имя сети и выбери её защиту.
bar-join-name = Имя сети
bar-join-password = Пароль
bar-join-show-password = Показать пароль
bar-join-security-none = Нет
bar-join-cancel = Отмена
bar-join-join = Подключиться
bar-network-label-disconnected = Сеть: не подключено
bar-network-label-off = Сеть: Wi-Fi выключен
bar-network-label-hard-blocked = Сеть: Wi-Fi выключен переключателем беспроводной связи
bar-network-label-connecting = Сеть: подключение
bar-network-label-wired = Сеть: проводная, подключено
bar-network-label-wifi = Wi-Fi: подключено к { $name }, сигнал { $signal }
bar-network-label-limited = { $state }, нет интернета
bar-network-signal-weak = слабый
bar-network-signal-fair = средний
bar-network-signal-good = хороший
bar-network-signal-excellent = отличный
schema-topbar-show-network-label = Показывать состояние сети
schema-topbar-show-network-description = Индикатор Wi-Fi и проводной сети на верхней панели, с меню для подключения к сети. Показывается там, где работает NetworkManager.
schema-topbar-show-sound-label = Показывать звук
schema-topbar-show-sound-description = Значок динамика на верхней панели, с меню громкости, выхода и входа и приложений, которые воспроизводят звук. Показывается там, где работает PipeWire.
schema-topbar-show-notifications-label = Показывать уведомления
schema-topbar-show-notifications-description = Колокольчик на верхней панели с меню для режима «Не беспокоить» и настроек уведомлений.
schema-notifications-do-not-disturb-label = Не беспокоить
schema-notifications-do-not-disturb-description = Новые уведомления уходят в стопку и не открываются, кроме срочных.

## otto-mixer: the PipeWire graph as a patchbay (Graph), and the sound
## server's rate and buffer size (Engine). A card is about 220 px wide; the
## toolbar and the banner share one line with their buttons.

audio-title = Микшер
audio-window-title = Микшер Otto — { $pane }
audio-pane-graph = Граф
audio-pane-engine = Движок
audio-no-server-title = Звуковой сервер не запущен
audio-no-server-body = Микшер подключится, как только запустится PipeWire.
audio-no-server-start = Запустить PipeWire
audio-graph-empty = С этими фильтрами нечего показать
audio-filter-audio = Аудио
audio-filter-midi = MIDI
audio-filter-video = Видео
# Zooms the canvas so every card is in view.
audio-fit = Вписать
# The toolbar's key to the wires: solid ones are kept by the audio service.
audio-legend-saved = Сохранены
audio-legend-unsaved = Не сохранены
# Headings over the canvas's default columns.
audio-column-sources = Источники
audio-column-between = Эффекты и виртуальные устройства
audio-column-destinations = Назначения
audio-column-midi-video = MIDI и видео
# The title bar's readout of the engine, e.g. "48 kHz · 256 · 5.3 ms".
audio-readout = { $rate } · { $frames } · { $ms } ms
# Saves every link on the canvas so the audio service puts them back.
audio-save-routing = Сохранить маршруты
# On the selected wire.
audio-save-link = Сохранить связь
audio-forget-link = Забыть
audio-remove-link = Удалить
audio-service-down = Сохранённые связи не восстанавливаются, пока служба аудио выключена.
audio-service-start = Запустить службу
# The sidebar's foot: whether the audio service is keeping saved links.
audio-service-on = Служба аудио работает
audio-service-off = Служба аудио выключена
# What a card stands for, under its name.
audio-role-playing = Воспроизводит звук
audio-role-recording = Записывает
audio-role-output-device = Устройство вывода
audio-role-input-device = Устройство ввода
audio-role-virtual-output = Виртуальный выход
audio-role-virtual-input = Виртуальный вход
audio-role-airplay = Колонка AirPlay
audio-role-duplex = Вход и выход
audio-role-midi = MIDI
audio-role-video = Видео
audio-role-other = Другое
# A folded row with more channels than fit, e.g. "8 channels".
audio-channels = { $count ->
    [one] { $count } канал
    [few] { $count } канала
    [many] { $count } каналов
   *[other] { $count } канала
}
# A sink's monitor ports folded into one row, e.g. "Monitor FL FR".
audio-monitor = Монитор { $channels }
audio-state-running = Работает
audio-state-idle = Простаивает
audio-state-suspended = Приостановлен
audio-state-error = Ошибка
audio-state-creating = Запускается
audio-detail-app = Приложение
audio-detail-class = Класс медиа
audio-detail-state = Состояние
# How saved links name this node across plugs and restarts.
audio-detail-identity = Сохранён как
# Over the details panel's name.
audio-detail-selected = Выбрано
audio-detail-format = Формат
audio-detail-latency = Задержка
audio-detail-delay = Отставание
# A channel count in the format, e.g. "F32 · 48 kHz · 2 ch".
audio-detail-channels = { $count ->
    [one] { $count } канал
    [few] { $count } канала
    [many] { $count } каналов
   *[other] { $count } канала
}
audio-detail-links = Связи
audio-detail-no-links = Нет связей
# A connection the audio service keeps.
audio-detail-saved = Сохранена
# Saves one connection, from the details panel.
audio-save = Сохранить
# Connections past the ones listed, e.g. "3 more".
audio-detail-more-links = Ещё { $count }
# The node's raw PipeWire properties, folded away, e.g. "Properties (42)".
audio-detail-properties-count = Свойства ({ $count })
audio-engine-title = Движок
audio-engine-rate = Частота дискретизации
audio-engine-rate-auto = { $rate }, выбрана движком
audio-engine-rate-forced = { $rate }, задана здесь
# Lets the engine pick the value itself.
audio-engine-auto = Авто
# A sample rate, e.g. "48 kHz" or "44.1 kHz".
audio-khz = { $value } kHz
audio-engine-quantum = Размер буфера
# Under the buffer tiles, e.g. "Default 1024, from 32 to 2048 frames".
audio-engine-quantum-range-short = По умолчанию { $default }, от { $min } до { $max } фреймов
audio-engine-intro = Как часто работает звуковой сервер и сколько звука он обрабатывает за раз.
audio-engine-latency-now = Текущая задержка
# e.g. "256 frames at 48000 Hz"
audio-engine-frames-at = { $frames ->
    [one] { $frames } фрейм при { $rate } Hz
    [few] { $frames } фрейма при { $rate } Hz
    [many] { $frames } фреймов при { $rate } Hz
   *[other] { $frames } фрейма при { $rate } Hz
}
# A value forced in this app rather than left to the engine.
audio-engine-set-here = Задано здесь
audio-engine-rate-note = Потоки с другой частотой передискретизируются.
# Milliseconds, alone after a large number, and with one.
audio-ms = ms
audio-ms-value = { $ms } ms
# A rate in a tight control, e.g. "48k" or "44.1k".
audio-khz-short = { $value }k
audio-engine-reset = Сбросить
audio-engine-note = Изменения применяются сразу. Служба аудио восстанавливает их при перезапуске звукового сервера.
audio-pane-devices = Устройства
audio-devices-title = Устройства
audio-devices-intro = Изменения применяются сразу, и звуковой сервер их запоминает.
audio-devices-empty = Нет звуковых устройств
# Row labels on a device's card.
audio-devices-profile = Профиль
audio-devices-codec = Кодек
audio-devices-output-port = Порт выхода
audio-devices-input-port = Порт входа
# Where the device's volume is set: on its own hardware mixer, or in software.
audio-devices-volume = Регулировка громкости
audio-devices-volume-hardware = Аппаратная
audio-devices-volume-software = Программная
# When output and input differ, e.g. "Output: Hardware · Input: Software".
audio-devices-volume-output = Выход: { $control }
audio-devices-volume-input = Вход: { $control }
# A port with nothing plugged in, e.g. "Headphones (unplugged)".
audio-devices-unplugged = { $port } (не подключено)
# Under a Bluetooth device's codecs.
audio-devices-codec-note = При смене кодека звук ненадолго прерывается.
# Beside a device's name: the channels it records and plays now, e.g. "2 in · 2 out".
audio-devices-inputs = { $count } вх.
audio-devices-outputs = { $count } вых.
# Beside a device's name when its profile is Off.
audio-devices-off = Выкл.
# What a device is, under its name.
audio-devices-kind-bluetooth = Bluetooth-устройство
audio-devices-kind-bluetooth-headphones = Bluetooth-наушники
audio-devices-kind-bluetooth-headset = Bluetooth-гарнитура
audio-devices-kind-bluetooth-speaker = Bluetooth-колонка
audio-devices-kind-usb = USB-аудио
audio-devices-kind-built-in = Встроенное аудио
audio-devices-kind-other = Звуковая карта

# The AirPlay speakers card under the device cards: a switch that has the
# audio service look for AirPlay speakers on the network.
audio-airplay-title = Колонки AirPlay
audio-airplay-intro = Воспроизведение на колонках и ресиверах AirPlay в сети.
audio-airplay-service-down = Колонки AirPlay появляются, только пока работает служба аудио.
# { $package } is a package name, such as pipewire-zeroconf.
audio-airplay-missing-module = Для AirPlay нужен пакет { $package }, но он не установлен.
# The command is typed as is; keep it untranslated.
audio-airplay-missing-avahi = Чтобы находить колонки, AirPlay нужен Avahi. Включить: systemctl enable --now avahi-daemon
audio-airplay-searching = Поиск колонок в сети…
# Beside a speaker that's playing now; the others say audio-airplay-tag.
audio-airplay-playing = Играет
audio-airplay-tag = AirPlay
audio-airplay-delay = Колонки AirPlay отстают примерно на 2 секунды, поэтому звук не совпадает с видео.
# The value of the Delay fact in the Graph's details panel.
audio-airplay-delay-short = Около 2 с, через сеть

## otto-mixer — Virtual devices: outputs, inputs and loopbacks the audio
## service makes. The cards are about 260 px wide; the form's labels sit in a
## column of about 78 px.

audio-pane-virtual = Виртуальные устройства
audio-virtual-title = Виртуальные устройства
audio-virtual-intro = Выходы, входы и петли, которые создаёт служба аудио. Приложения видят их как любые другие устройства.
audio-virtual-service-down = Виртуальные устройства существуют, только пока работает служба аудио.
audio-virtual-new-heading = Новое виртуальное устройство
audio-virtual-name = Название
# Greyed out in the empty name field.
audio-virtual-name-placeholder = Микс для стрима, Вход для звонков…
audio-virtual-kind = Тип
audio-virtual-channels = Каналы
audio-virtual-add = Добавить
audio-virtual-kind-output = Выход
audio-virtual-kind-input = Вход
# Plays what reaches its input straight out of its output.
audio-virtual-kind-loopback = Петля
audio-virtual-about-output = Приложения воспроизводят в него, как в динамик. Звук выходит через его монитор, чтобы другое приложение могло его записать.
audio-virtual-about-input = Приложения записывают с него, как с микрофона. На вкладке «Граф» к нему можно подключить что угодно.
audio-virtual-about-loopback = Передаёт вход прямо на выход. Сначала ни с чем не связана: обе стороны связываются на вкладке «Граф».
# Channel layouts. 5.1 and 7.1 are surround layouts; keep the numbers.
audio-virtual-mono = Моно
audio-virtual-stereo = Стерео
audio-virtual-quad = Квадро
audio-virtual-surround-51 = 5.1
audio-virtual-surround-71 = 7.1
audio-virtual-made-heading = Устройства
audio-virtual-none = Виртуальных устройств пока нет
# Under a device's name, e.g. "Output · Stereo".
audio-virtual-card-kind = { $kind } · { $channels }
# The service runs but the device has not appeared yet.
audio-virtual-state-waiting = Создаётся
audio-virtual-state-no-service = Будет создано при запуске службы аудио
audio-virtual-rename = Переименовать
audio-virtual-remove = Удалить
audio-virtual-save-name = Сохранить
audio-virtual-cancel = Отменить
# Example devices the offscreen preview shows when none are saved.
audio-virtual-sample-output = Микс для стрима
audio-virtual-sample-input = Вход для звонков
audio-virtual-sample-loopback = Монитор микрофона

# The Graph section's view switch, in its toolbar: cards and wires, a grid
# of sources against destinations, or one row per path the sound takes.
audio-view-patchbay = Патчбей
audio-view-matrix = Матрица
audio-view-lanes = Дорожки
# The matrix's top-left corner: rows are where sound comes from, columns
# where it goes.
audio-matrix-corner = Откуда ↓ · Куда →
# Over the Lanes view, which shows links but does not make them.
audio-lanes-note = Каждая дорожка прослеживает звук от начала пути до конца. Связи создаются на вкладках «Патчбей» и «Матрица».
audio-lanes-empty = С этими фильтрами ничего не связано
## otto-mixer — Effects: equalisers, limiters, compressors and noise
## suppression the audio service hosts, each sitting on a device. The list
## beside the editor is about 230 px wide; band cards are about 130 px wide.

audio-pane-effects = Эффекты
audio-effects-service-down = Эффекты существуют, только пока работает служба аудио.
# List headings, shown in small capitals.
audio-effects-outputs = Эффекты выхода
audio-effects-inputs = Эффекты входа
audio-effects-none = Пока нет
audio-effects-new = Новый эффект
# Under an effect's name in the list, e.g. "Equaliser · Headphones".
audio-effects-caption = { $kind } · { $place }
# The list caption of an effect that is switched off.
audio-effects-caption-off = { $caption } · Выкл.
# Where an effect that sits on another effect is, e.g. "after Headphone EQ".
audio-effects-after = после { $name }
audio-effects-kind-equaliser = Эквалайзер
audio-effects-kind-limiter = Лимитер
audio-effects-kind-compressor = Компрессор
audio-effects-kind-noise = Шумоподавление
audio-effects-about-equaliser = Формирует звук с помощью до десяти полос или профиля наушников из AutoEQ.
audio-effects-about-limiter = Держит пики ниже потолка, чтобы ничто не звучало громче заданного уровня.
audio-effects-about-compressor = Выравнивает громкие и тихие фрагменты для ровного звучания.
audio-effects-about-noise = Убирает фоновый шум из голоса. Для микрофонов.
audio-effects-kind-voice = Очистка голоса
audio-effects-about-voice = Убирает то, что играют динамики, чтобы собеседники не слышали себя, а по выбору ещё ровный шум, щелчки клавиатуры, гул и неровную громкость. Для микрофонов.
audio-effects-kind-speaker = Коррекция динамиков
audio-effects-about-speaker = Настраивает динамики по файлу импульсной характеристики, как это делает производитель ноутбука. Может сначала срезать низкие частоты.
# A kind whose plugin is missing, in the new effect form. $package is a
# distribution package name; keep it as it is.
audio-effects-missing = Нужен пакет { $package }, но он не установлен
# Over an effect whose plugin is missing.
audio-effects-missing-made = Этому эффекту нужен пакет { $package }, но он не установлен, поэтому служба аудио не может его создать.
audio-effects-new-heading = Новый эффект
# Whether the effect is for what plays (output) or what is recorded (input).
audio-effects-side = Для
audio-effects-side-output = Выход
audio-effects-side-input = Вход
# The device the new effect sits on.
audio-effects-device = Устройство
audio-effects-no-device = Нет устройства
audio-effects-add = Добавить эффект
audio-effects-cancel = Отменить
# Beside the switch that turns the effect on and off.
audio-effects-on = Вкл.
audio-effects-remove = Удалить
audio-effects-import = Импортировать
# The equaliser's preset pop-up, showing the preset last applied.
audio-effects-preset-custom = Свой
audio-effects-preset-flat = Ровный
audio-effects-preset-import = Импорт файла AutoEQ…
# A preset imported from an AutoEQ file named after the headphones.
audio-effects-preset-autoeq = { $name } (AutoEQ)
audio-effects-import-title = Импорт профиля AutoEQ
# File dialog filters.
audio-effects-import-filter = Профили AutoEQ (ParametricEQ.txt)
audio-effects-import-all = Все файлы
audio-effects-imported =
    { $count ->
        [one] Импортирована { $count } полоса.
        [few] Импортировано { $count } полосы.
        [many] Импортировано { $count } полос.
       *[other] Импортировано { $count } полосы.
    }
audio-effects-imported-skipped =
    { $count ->
        [one] Импортирована { $count } полоса
        [few] Импортировано { $count } полосы
        [many] Импортировано { $count } полос
       *[other] Импортировано { $count } полосы
    }; { $skipped ->
        [one] { $skipped } фильтр пропущен.
        [few] { $skipped } фильтра пропущено.
        [many] { $skipped } фильтров пропущено.
       *[other] { $skipped } фильтра пропущено.
    }
audio-effects-import-failed = Этот файл не является профилем AutoEQ ParametricEQ.
audio-effects-import-unreadable = Не удалось прочитать этот файл.
# The first step of the chain line when nothing plays through the effect.
audio-effects-chain-no-apps = Нет приложений
# Heading of the frequency response curve, in small capitals.
audio-effects-response = АЧХ
# The gain applied before the bands.
audio-effects-preamp = Предусилитель
audio-effects-band = Полоса { $number }
audio-effects-band-low-shelf = Полка НЧ
audio-effects-band-peak = Пик
audio-effects-band-high-shelf = Полка ВЧ
audio-effects-band-low-pass = ФНЧ
audio-effects-band-high-pass = ФВЧ
# Band card rows: frequency, gain and Q (the band's width). Keep them short.
audio-effects-freq = Частота
audio-effects-gain = Усиление
audio-effects-q = Q
audio-effects-add-band = Добавить полосу
audio-effects-hint = Перетаскивание точки на кривой сдвигает полосу, а прокрутка над ней меняет ширину. Значение меняется перетаскиванием вбок. Каждое изменение слышно сразу.
# Units. $value is already formatted, with its sign.
audio-effects-db = { $value } dB
audio-effects-hz = { $value } Hz
audio-effects-khz = { $value } kHz
audio-effects-seconds = { $value } s
# A compression ratio, e.g. "4.0:1".
audio-effects-ratio = { $value }:1
audio-effects-percent = { $value } %
audio-effects-param-input-gain = Входное усиление
audio-effects-param-limit = Потолок
audio-effects-param-release = Восстановление
audio-effects-param-threshold = Порог
audio-effects-param-ratio = Степень сжатия
audio-effects-param-attack = Атака
audio-effects-param-knee = Колено
audio-effects-param-makeup = Компенсация усиления
# How sure noise suppression must be that it hears a voice before it lets
# sound through.
audio-effects-param-voice-threshold = Порог голоса
# How long sound keeps going through after the voice stops.
audio-effects-param-grace = Удержание
audio-effects-param-strength = Сила
audio-effects-param-rumble = Убрать гул
audio-effects-param-auto-gain = Выравнивать громкость
audio-effects-param-clicks = Щелчки клавиатуры
audio-effects-level-in = Микрофон
audio-effects-level-out = Очищенный
audio-effects-listen = Прослушать
audio-effects-listen-hint = Наденьте наушники, иначе микрофон услышит сам себя
# Noise suppression's Cleaned row: whether it lets the mic through.
audio-effects-gate-open = Микрофон открыт
audio-effects-gate-closed = Заглушён
# Tips under the noise suppression and voice cleanup controls.
audio-effects-hint-strength = Уменьшите, чтобы вернуть немного звука комнаты, если голос звучит слишком обработанно.
audio-effects-hint-threshold = Насколько он должен быть уверен, что вы говорите, прежде чем открыть микрофон. Помолчите и поднимайте его, пока у «Очищенный» не появится «Заглушён»; опустите, если обрезаются первые слова.
audio-effects-hint-grace = Сколько микрофон остаётся открытым после того, как вы замолчали. Увеличьте, если обрезаются концы слов.
audio-effects-hint-cleaned = Серая часть — это убранный звук.
# Example effects the offscreen preview shows when none are saved.
audio-effects-sample-eq = EQ для наушников
audio-effects-sample-mic = Очистка микрофона
audio-effects-sample-preset = WH-1000XM5 (AutoEQ)
# Speaker correction: the impulse response file it plays through, and
# Choose File… to pick one.
audio-effects-impulse = Импульсная характеристика
audio-effects-impulse-none = Пока нет, звук проходит без изменений
audio-effects-choose-file = Выбрать файл…
audio-effects-impulse-title = Выбор импульсной характеристики
# File dialog filter.
audio-effects-impulse-filter = Импульсные характеристики (.irs, .wav, .flac)
audio-effects-impulse-failed = Не удалось скопировать эту импульсную характеристику.
# $file is the impulse response's file name.
audio-effects-impulse-gone = Файла { $file } нет в папке данных Otto, поэтому служба аудио не может создать этот эффект. Выбери файл ещё раз.
# A switch and a frequency slider: sound below the frequency is cut.
audio-effects-param-highpass = Срез НЧ ниже
audio-effects-param-output-gain = Выходное усиление
# Importing an EasyEffects output preset into a speaker correction.
audio-effects-import-easyeffects = Импорт пресета EasyEffects…
audio-effects-easyeffects-title = Импорт пресета EasyEffects
# File dialog filter.
audio-effects-easyeffects-filter = Пресеты EasyEffects (.json)
audio-effects-easyeffects-failed = Этот файл не является выходным пресетом EasyEffects со свёрткой.
# $file is the impulse response the preset names.
audio-effects-easyeffects-find-kernel = Импульсной характеристики пресета, { $file }, нет рядом с ним. Выбери её, чтобы завершить импорт.
audio-effects-easyeffects-stopped = Импорт остановлен: пресету нужна его импульсная характеристика.
audio-effects-easyeffects-imported = Пресет импортирован с файлом { $file }.
audio-effects-easyeffects-imported-limiter = Пресет импортирован с файлом { $file }, после него добавлен лимитер.
# $imported is one of the two lines above; $skipped lists the preset's
# effects this one doesn't do, from the names below.
audio-effects-easyeffects-skipped = { $imported } Пропущено: { $skipped }.
audio-effects-ee-bass-enhancer = усилитель баса
audio-effects-ee-multiband-compressor = многополосный компрессор
audio-effects-ee-stereo-tools = стереоинструменты
audio-effects-ee-limiter = лимитер
audio-effects-ee-filter = фильтр

audio-pane-mixer = Микшер
audio-pane-status = Состояние
audio-sidebar-advanced = Дополнительно
audio-status-line-on = Аудиослужба включена
audio-status-line-off = Аудиослужба выключена
audio-status-short-device-missing = { $device } не подключено
audio-status-short-no-output = У { $app } нет выхода
audio-status-short-dropouts = Пропуски на { $device }
audio-status-short-clipping = { $name } перегружает
audio-status-line-more = { $first } +{ $count }
audio-kind-hdmi = HDMI
audio-kind-virtual = Виртуальное
audio-mixer-title = Микшер
audio-mixer-intro = Где играет звук, насколько громко и какие приложения его используют.
audio-mixer-service-down = Правила приложений и приглушение во время звонков работают, только пока запущена аудиослужба.
audio-mixer-outputs = Выходы
audio-mixer-apps = Играющие приложения
audio-mixer-inputs = Входы
audio-mixer-calls-heading = Во время звонков
audio-mixer-no-tuning = Без настройки
audio-mixer-tuning-off = { $name } (выкл.)
audio-mixer-used-by = Используют: { $apps }
audio-mixer-not-used = Никакое приложение не записывает отсюда
audio-mixer-no-outputs = Выходы не найдены
audio-mixer-no-inputs = Входы не найдены
audio-mixer-nothing-playing = Сейчас ничего не играет.
audio-mixer-follow-default = Как по умолчанию
audio-mixer-default-output = По умолчанию ({ $name })
audio-mixer-always-here = Всегда играть { $app } здесь
audio-mixer-calls-lower = Когда приложение использует микрофон, приглушать остальные до
audio-status-title = Состояние
audio-effects-not-in-use = Не используется
audio-devices-details = Профиль, кодек и порты
audio-devices-sound = Звук
audio-devices-sound-intro = Как звучит этот выход для всех приложений, которые на нём играют.
audio-devices-tuning = Настройка
audio-devices-compare = Сравнить
audio-devices-loudness = Громкость
audio-devices-protect = Защита от перегрузки
audio-devices-tuning-none = Нет
audio-devices-tuning-edit = Изменить…
audio-devices-tuning-new = Новый эквалайзер
audio-devices-tuning-new-name = EQ { $device }
audio-devices-compare-off = Выкл.
audio-devices-compare-on = Настроено
audio-devices-bt-title = Лучший звук или микрофон
audio-devices-bt-about = По Bluetooth наушники дают лучший звук, только пока микрофон выключен. Профиль гарнитуры включает микрофон, но звук падает до качества звонка.
audio-devices-bt-best = Лучший звук
audio-devices-bt-headset = Гарнитура с микрофоном
audio-devices-bt-switch = Переключаться на гарнитуру, когда звонку нужен микрофон, и обратно после
audio-status-intro = Что требует внимания и куда сейчас идёт звук.
audio-status-worth-a-look = Стоит проверить
audio-status-nothing = Ничего не требует внимания.
audio-status-playing = Сейчас играет
audio-status-facts = Сведения
audio-status-service-off = Аудиослужба выключена, поэтому правила, эффекты и сохранённые соединения не поддерживаются.
audio-status-rule-missing = { $app } должно играть на { $device }, но это устройство не подключено.
audio-status-stream-missing = { $app } отправлено на устройство, которое не подключено.
audio-status-dropouts =
    { $count ->
        [one] { $count } сбой на { $device } за последние 10 минут.
        [few] { $count } сбоя на { $device } за последние 10 минут.
       *[other] { $count } сбоев на { $device } за последние 10 минут.
    }
audio-status-raise-buffer = { $frames } кадров
audio-status-boost = { $name } усиливает до { $db } дБ, громкие места могут искажаться.
audio-status-lower-preamp = Снизить предусиление на { $db } дБ
audio-status-not-playing-anywhere = Пока не подключено
audio-status-fact-dropouts = Сбои за 10 минут
audio-status-dropouts-count = { $count }
audio-status-fact-delay = Задержка
audio-status-delay = { $ms } мс ({ $frames } кадров при { $rate })
audio-status-fact-service = Аудиослужба
audio-status-service-is-on = Работает
audio-status-service-is-off = Выключена
audio-status-fact-airplay = AirPlay
audio-status-airplay-off = Выключено
audio-status-airplay-no-module = Включено, но модуль AirPlay для PipeWire не установлен
audio-status-airplay-no-avahi = Включено, но Avahi не запущен
audio-status-airplay-found =
    { $count ->
        [0] Включено, идёт поиск колонок
        [one] Включено, найдена { $count } колонка
        [few] Включено, найдено { $count } колонки
       *[other] Включено, найдено { $count } колонок
    }
audio-virtual-recording-mix = Микс для записи
audio-virtual-recording-mix-add = Микс для записи
audio-virtual-hears-none = Пока ничего не слышит. Приложения появляются здесь, пока играют.
audio-engine-low-latency = Низкая задержка


## Sleep, hibernate, restart and shut down

settings-sleep = Режим сна
settings-sleep-detail = Для бездействия, крышки, кнопки питания и пунктов «Сон» в меню
settings-sleep-detail-hibernate = Для бездействия, крышки, кнопки питания и пунктов «Сон» в меню. Через { $duration } сна переходит в гибернацию
settings-sleep-detail-hibernate-unknown = Для бездействия, крышки, кнопки питания и пунктов «Сон» в меню. Через заданное системой время сна переходит в гибернацию
settings-sleep-detail-no-hibernate = Этот компьютер не поддерживает гибернацию, поэтому переходит в ждущий режим
settings-group-plugged-in = От сети
settings-group-on-battery = От батареи
settings-group-sleep = Сон
settings-screen-off-after = Выключать экран через
settings-sleep-after = Сон через
settings-hibernate-after = Гибернация через
settings-choice-sleep-suspend = Ждущий режим
settings-choice-sleep-suspend-then-hibernate = Ждущий режим, затем гибернация
settings-choice-sleep-hibernate = Гибернация
bar-otto-sleep = Сон
bar-otto-hibernate = Гибернация
bar-otto-restart = Перезагрузить…
bar-otto-shut-down = Выключить…
bar-restart-title = Перезагрузить сейчас?
bar-restart-body = Всё несохранённое в приложениях будет потеряно.
bar-restart-grant = Перезагрузить
bar-shutdown-title = Выключить сейчас?
bar-shutdown-body = Всё несохранённое в приложениях будет потеряно.
bar-shutdown-grant = Выключить
schema-power-management-sleep-label = Режим сна
schema-power-management-sleep-description = Как засыпает компьютер: при бездействии, при закрытии крышки, от кнопки питания и от кнопок сна. С зажатым Cmd на кнопке сна — гибернация, или ждущий режим, если выбрана гибернация.
schema-power-management-hibernate-delay-label = Гибернация через
schema-power-management-hibernate-delay-description = Сколько компьютер спит перед гибернацией, когда «Режим сна» — ждущий режим, затем гибернация.
schema-power-management-ac-lock-label = Блокировать через
schema-power-management-ac-lock-description = Секунды бездействия до блокировки сеанса при питании от сети. 0 отключает блокировку.
schema-power-management-ac-screen-off-label = Выключать экраны через
schema-power-management-ac-screen-off-description = Секунды бездействия до выключения дисплеев при питании от сети. 0 — никогда.
schema-power-management-ac-sleep-label = Сон через
schema-power-management-ac-sleep-description = Секунды бездействия до перехода компьютера в сон при питании от сети, как задано в «Режиме сна». 0 — никогда.
schema-power-management-battery-lock-label = Блокировать через
schema-power-management-battery-lock-description = Секунды бездействия до блокировки сеанса при питании от батареи. 0 отключает блокировку.
schema-power-management-battery-screen-off-label = Выключать экраны через
schema-power-management-battery-screen-off-description = Секунды бездействия до выключения дисплеев при питании от батареи. 0 — никогда.
schema-power-management-battery-sleep-label = Сон через
schema-power-management-battery-sleep-description = Секунды бездействия до перехода компьютера в сон при питании от батареи, как задано в «Режиме сна». 0 — никогда.
greeter-power-hibernate-denied = Гибернация не разрешена
greeter-power-hibernate-failed = Не удалось перейти в гибернацию
lock-power-hibernate-denied = Гибернация не разрешена
lock-power-hibernate-failed = Не удалось перейти в гибернацию: { $error }
