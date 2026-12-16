# Otto — Simplified Chinese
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

common-open = 打开
common-save = 存储
common-cancel = 取消
common-add = 添加
common-remove = 移除
common-quit = 退出
common-cut = 剪切
common-copy = 拷贝
common-paste = 粘贴
common-rename = 重命名
common-delete = 删除
common-replace = 替换
common-move = 移动


## Dock
##
## The dock's context menus. "Dock" is a product noun and stays untranslated.
## A tick prefixes the label when the setting is on; it is part of the string
## so the tick and the text can be reordered together if a language needs it.

dock-auto-hide = 自动隐藏
dock-auto-hide-on = ✓ 自动隐藏
dock-magnification = 放大
dock-magnification-on = ✓ 放大
dock-position-bottom = 底部
dock-position-bottom-on = ✓ 底部
dock-position-left = 左侧
dock-position-left-on = ✓ 左侧
dock-position-right = 右侧
dock-position-right-on = ✓ 右侧

# Shown on an app's icon when the app is not running.
dock-open = 打开
# Pins an application to the dock so it stays after it quits.
dock-keep-in-dock = 在 Dock 中保留
dock-keep-in-dock-on = ✓ 在 Dock 中保留
dock-quit = 退出


## Settings — pane names
##
## The sidebar of the settings application. These are short by necessity: the
## sidebar does not grow to fit them.

settings-pane-general = 通用
settings-pane-appearance = 外观
settings-pane-displays = 显示器
settings-pane-dock = Dock
settings-pane-top-bar = 顶部栏
settings-pane-tiling = 平铺
settings-pane-keyboard = 键盘
settings-pane-pointing = 触控板与鼠标
settings-pane-sound = 声音
settings-pane-power = 电源
settings-pane-lock-and-login = 锁定与登录
settings-pane-search = 搜索
settings-pane-agents = 智能体
settings-pane-about = 关于
settings-sidebar-search = 搜索
settings-sidebar-search-none = 没有与“{ $query }”匹配的设置
settings-group-about-machine = 关于本机
settings-about-version-line = 版本 { $version }
settings-about-computer-name = 计算机名称
settings-about-os = 操作系统
settings-about-kernel = 内核
settings-about-processor = 处理器
settings-about-memory = 内存
settings-about-memory-gb = { $size } GB


## Settings — General

settings-group-appearance = 外观
settings-colour-scheme = 配色方案
settings-accent-colour = 强调色
settings-rounded-corners = 圆角
settings-frosting = 磨砂效果
settings-frosting-detail = 程序坞、顶栏和桌面面板背后的半透明模糊材质
settings-window-controls = 窗口控件
settings-maximize-button = 最大化按钮
settings-maximize-button-detail = 显示缩放圆点；双击标题栏同样可以缩放
settings-font = 系统字体
settings-gtk-theme = GTK 主题

settings-group-desktop = 桌面
settings-background-colour = 背景颜色
settings-background-image = 背景图片
settings-background-image-detail = 通过桌面门户的文件选择器选取
settings-background-layout = 显示方式
settings-background-zoom = 缩放
settings-background-position-x = 水平位置
settings-background-position-y = 垂直位置
settings-background-position-detail = 也可以点按图片中要保持可见的部分
settings-desktop-widget = 背景小组件
settings-desktop-widget-needs-ewwii = 需要 ewwii，但尚未安装
# { $folder } is a path such as ~/.config/otto/widgets/ewwii.
settings-desktop-widget-detail = 由 ewwii 绘制。你可以在 { $folder } 中添加自己的小组件
# Stands in for the wallpaper thumbnail when the file cannot be decoded.
settings-background-image-unavailable = 无法显示
settings-show-desk = 在桌面上显示文件
settings-show-desk-detail = “桌面”文件夹中的文件，显示在窗口后面

settings-group-desk = 桌面
settings-group-side-canvas = 侧边画布
settings-canvas-show-in-expose = 在 Exposé 中显示
settings-canvas-show-in-expose-detail = 侧边画布保留在 Exposé 右侧。关闭后，Exposé 打开时它会淡出
settings-desk-folder = 文件夹
settings-desk-folder-default = 你的“桌面”文件夹
settings-desk-choose-folder-title = 选择桌面要显示的文件夹
settings-desk-layout = 大小和位置
settings-desk-layout-edit = 编辑…
settings-desk-layout-reset = 重置
settings-desk-layout-fill = 占满屏幕。“编辑”会在桌面上显示手柄，可拖动调整
settings-desk-layout-placed = 已手动放置。“重置”可恢复为占满屏幕
settings-desk-icon-size = 图标大小
settings-desk-arrange = 排列方式
settings-desk-arrange-grid = 有序网格
# Icons stay where they are dragged, snapped to the grid.
settings-desk-arrange-free = 自由排列
settings-desk-arrange-detail = 有序网格让图标保持顺序。自由排列会把每个图标留在你放下的位置，并对齐网格
settings-desk-overflow = 图标放不下时
settings-desk-overflow-scroll = 滚动
settings-desk-overflow-stack = 以浮层显示
settings-desk-overflow-detail = 滚动会移动网格。“以浮层显示”会把多出的图标留在最后一格，并在窗口上方打开

settings-group-pointer-and-icons = 指针与图标
settings-cursor-theme = 光标主题
settings-cursor-size = 光标大小
settings-icon-theme = 图标主题

settings-group-app-menu = 应用程序菜单
settings-show-app-menu = 显示应用程序菜单
settings-show-app-menu-detail = 位于当前应用名称旁边。关闭期间打开的应用会在自己的窗口中保留菜单

settings-group-clock = 时钟
settings-show-clock = 显示日期和时间
settings-show-clock-detail = 位于顶部栏的右端
settings-clock-format = 格式
settings-clock-format-detail = 也可以在配置文件的 [topbar] 中将任意 strftime 格式写为 clock_format
settings-clock-format-automatic = { $preview }（语言默认）

settings-group-window-switcher = 窗口切换器
settings-follow-cursor = 在指针所在的显示器上显示

settings-group-language = 语言
settings-display-language = 显示语言

settings-group-configuration = 配置
settings-configuration-file = 配置文件
# Shown in place of the file's path when the compositor does not answer.
settings-configuration-file-unknown = 未知 —— 合成器没有响应


## Settings — Displays

settings-display-active = 启用
settings-display-active-detail = 停用的显示器仍保留在排列中的位置
settings-display-primary = 用作主显示器
settings-display-primary-detail = Dock 和菜单栏位于主显示器上
settings-display-x-position = X 位置
settings-display-y-position = Y 位置
settings-display-x-position-detail = 桌面坐标空间中的左上角
settings-display-width = 宽度
settings-display-width-detail = 像素。无头输出可以是任意大小
settings-display-height = 高度
settings-display-refresh = 刷新率
settings-display-refresh-detail = Hertz —— 串流每隔多久获得一帧
settings-display-resolution = 分辨率
settings-display-scale = 显示器缩放
settings-display-scale-detail = 下次登录时生效。桌面不会即时重新排布
settings-display-subpixel = 次像素文字
settings-display-subpixel-detail = 让 LCD 屏幕上的文字更清晰。如果字母边缘出现彩色，请试试 BGR。下次登录时生效
settings-display-subpixel-vrgb = 垂直 RGB
settings-display-subpixel-vbgr = 垂直 BGR
settings-display-subpixel-off = 关
settings-renderer = 渲染器
settings-renderer-detail = 适用于从登录界面启动的会话。窗口模式会话始终使用 OpenGL。下次登录时生效。
settings-renderer-no-vulkan-detail = 此处无法使用 Vulkan，Otto 使用 OpenGL 绘制。
settings-renderer-windowed-detail = 窗口模式会话始终使用 OpenGL。可在从登录界面启动的会话中更改。

# Shown when the compositor reports no outputs at all.
settings-display-none = 没有显示器
settings-display-none-detail = 合成器没有驱动任何输出
# Under the display arrangement canvas, explaining what clicking one does.
settings-arrangement-hint = 点按某个显示器以在下方更改其设置

settings-virtual-displays = 虚拟显示器
# $count is how many headless outputs exist. These are streamed to other
# machines rather than shown on a panel.
settings-virtual-displays-detail =
    { $count ->
       *[other] { $count } 个无头输出，通过 PipeWire 串流。移除会去掉选中的那个
    }
# Pill on a row whose setting the compositor cannot apply until it restarts.
# Kept short: it is drawn inside a badge beside the row's label.
settings-restart-required = 需要重新启动


## Settings — Dock

settings-dock-size = 大小
settings-dock-position = 屏幕上的位置
settings-dock-autohide = 自动隐藏
settings-dock-magnification = 放大
settings-group-magnification-and-icons = 放大与图标
settings-dock-magnification-amount = 放大幅度
settings-dock-tint-icons = 图标着色
settings-switcher-colorize-icons = 切换器图标着色
settings-dock-icon-tint = 图标色调
settings-dock-icon-tint-strength = 图标色调强度


## Settings — Tiling

settings-tiling-intro = 平铺的桌面让窗口并排铺满屏幕。以下是默认值；每个桌面都可以覆盖自己的间距。
settings-tiling-decoration = 平铺窗口装饰
settings-group-tiling-gaps = 间距
settings-tiling-inner-gap = 窗口之间
settings-tiling-outer-gap = 窗口四周
settings-tiling-smart-gaps = 只有一个窗口时不留间距
settings-group-tiling-keyboard = 键盘
settings-tiling-resize-step = 调整步长
settings-group-tiling-animation = 动画
settings-tiling-layout-duration = 布局变化
settings-tiling-layout-bounce = 布局回弹
settings-tiling-mode-duration = 进入平铺模式
settings-tiling-mode-bounce = 平铺模式回弹


## Settings — Keyboard

settings-key-repeat-delay = 按键重复延迟
settings-key-repeat-rate = 按键重复速率
settings-press-and-hold-accents = 长按输入重音字母
settings-group-input-source = 输入源
settings-xkb-layout-nth = 布局 { $n }
settings-xkb-layout-default = 系统默认
settings-xkb-layout-remove = 移除此布局
settings-xkb-layouts = 布局
settings-xkb-layouts-detail = 最多四个，按顺序排列。会话从第一个开始。
settings-xkb-variant = 变体
settings-xkb-variant-standard = 标准
settings-xkb-switch = 切换布局的按键
settings-xkb-switch-detail = 用于切换到下一个布局的按键。
settings-xkb-switch-none = 无
settings-xkb-show-in-bar = 在栏中显示
settings-xkb-options = 选项
settings-group-shortcuts = 快捷键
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
key-name-space = 空格
key-name-escape = Esc
key-name-brightness-up = 调亮
key-name-brightness-down = 调暗
key-name-volume-up = 音量加
key-name-volume-down = 音量减
key-name-mute = 静音
key-name-mic-mute = 麦克风静音
key-name-play = 播放
key-name-pause = 暂停
key-name-next-track = 下一曲
key-name-previous-track = 上一曲
key-name-stop = 停止
# The shortcuts table in the Keyboard pane and its New Shortcut sheet.
settings-shortcuts-title = 键盘快捷键
settings-shortcuts-done = 完成
settings-shortcuts-row = 键盘快捷键
settings-shortcuts-row-detail = 用来打开应用、移动窗口等的按键。
settings-shortcuts-customise = 自定义…
settings-shortcuts-search = 搜索快捷键
# Above the shortcuts table: how a shortcut is changed.
# Where a shortcut has no keys. Lower case: it reads as a value.
settings-shortcuts-unset = 无
settings-shortcuts-listening = 请按下按键…
settings-shortcuts-none = 还没有快捷键
settings-shortcuts-no-match = 没有匹配的结果
settings-shortcuts-restore = 恢复默认
# $keys is a combination drawn as symbols, $action the label of the
# shortcut that has it now.
settings-shortcuts-conflict = { $keys } 已用于“{ $action }”。
settings-shortcuts-replace = 替换
settings-shortcuts-name = 名称
settings-shortcuts-kind-run = 运行命令
settings-shortcuts-kind-open = 打开应用
settings-shortcuts-kind-action = Otto 操作
settings-shortcuts-command = 命令
settings-shortcuts-app = 应用
settings-shortcuts-record = 录制
settings-shortcuts-add-line = 添加
settings-shortcuts-edit = 编辑…
settings-shortcuts-choose-action = 选择操作…
settings-shortcuts-draft-conflict = { $keys } 已被“{ $action }”使用。添加后将改用于此快捷键。
# browser, terminal, files and firefox.desktop are literal values: keep them.
# The groups the shortcuts table lists actions under.
settings-shortcuts-group-launch = 启动
settings-shortcuts-group-windows = 窗口
settings-shortcuts-group-tiling = 平铺
settings-shortcuts-group-apps = 应用
settings-shortcuts-group-workspaces = 工作区与 Exposé
settings-shortcuts-group-capture = 截取与语音
settings-shortcuts-group-media = 媒体与亮度
settings-shortcuts-group-system = 系统
settings-shortcuts-group-custom = 自定义
# What each shortcut does, as the shortcuts table lists it.
settings-shortcut-canvas-toggle = 显示或隐藏侧边画布
settings-shortcut-close-window = 关闭窗口
settings-shortcut-maximize-window = 最大化窗口
settings-shortcut-tile-left = 窗口靠左平铺
settings-shortcut-tile-right = 窗口靠右平铺
settings-shortcut-tiling-toggle = 打开或关闭平铺
settings-shortcut-focus-left = 聚焦左侧平铺
settings-shortcut-focus-right = 聚焦右侧平铺
settings-shortcut-focus-up = 聚焦上方平铺
settings-shortcut-focus-down = 聚焦下方平铺
settings-shortcut-move-left = 窗口左移
settings-shortcut-move-right = 窗口右移
settings-shortcut-move-up = 窗口上移
settings-shortcut-move-down = 窗口下移
settings-shortcut-split-horizontal = 下一个窗口左右分屏
settings-shortcut-split-vertical = 下一个窗口上下分屏
settings-shortcut-grow-width = 加宽平铺
settings-shortcut-shrink-width = 收窄平铺
settings-shortcut-grow-height = 加高平铺
settings-shortcut-shrink-height = 降低平铺
settings-shortcut-equalize = 平铺等分
settings-shortcut-floating-toggle = 窗口浮动或平铺
settings-shortcut-focus-mode-toggle = 在浮动窗口与平铺窗口间切换
settings-shortcut-focus-mode-toggle-detail = 将键盘焦点在浮动窗口与平铺窗口之间移动
settings-shortcut-next-app = 下一个应用
settings-shortcut-previous-app = 上一个应用
settings-shortcut-next-window = 此应用的下一个窗口
settings-shortcut-quit-app = 在切换器中退出应用
settings-shortcut-quit-app-detail = 退出应用切换器中高亮的应用
settings-shortcut-show-all = 显示所有窗口
settings-shortcut-show-desktop = 显示桌面
settings-shortcut-brightness-up = 调亮
settings-shortcut-brightness-down = 调暗
settings-shortcut-volume-up = 音量加
settings-shortcut-volume-down = 音量减
settings-shortcut-mute = 静音
settings-shortcut-play-pause = 播放或暂停
settings-shortcut-next-track = 下一曲
settings-shortcut-previous-track = 上一曲
settings-shortcut-stop = 停止播放
settings-shortcut-quit = 退出 Otto
settings-shortcut-lock = 锁定屏幕
settings-shortcut-scale-up = 全部放大
settings-shortcut-scale-down = 全部缩小
settings-shortcut-rotate = 旋转显示器
settings-shortcut-decorations = 切换标题栏由谁绘制
settings-shortcut-decorations-detail = 让每个窗口在自绘标题栏与由 Otto 绘制之间切换
settings-shortcut-scene-snapshot = 保存场景快照
settings-shortcut-skp-snapshot = 保存渲染快照
settings-shortcut-launcher = 打开启动器
settings-shortcut-find-window = 查找窗口
settings-shortcut-emoji = 表情选择器
settings-shortcut-stash-add = 将所选内容加入 Stash
settings-shortcut-stash-region = 将屏幕区域加入 Stash
settings-shortcut-stash-send = 将 Stash 发送到 Ask
settings-shortcut-stash-cancel = 清空 Stash
settings-shortcut-dictate = 听写
settings-shortcut-dictate-ask = 用语音提问
settings-shortcut-open-terminal = 打开终端
settings-shortcut-open-browser = 打开浏览器
settings-shortcut-open-files = 打开文件
# A command or app with no label of its own. $command and $app are
# literal, as the config writes them.
settings-shortcut-run = 运行 { $command }
settings-shortcut-open = 打开 { $app }
# $number counts from 1.
settings-shortcut-workspace = 前往工作区 { $number }
settings-shortcut-screen = 将指针移到屏幕 { $number }


## Settings — Trackpad & Mouse

settings-group-trackpad = 触控板
settings-tap-to-click = 轻点来点按
settings-tap-and-drag = 轻点拖移
settings-drag-lock = 拖移锁定
settings-click-method = 点按方式
settings-ignore-while-typing = 打字时忽略
settings-natural-scrolling = 自然滚动
settings-left-handed = 左手模式
settings-middle-click-emulation = 模拟中键点按
settings-group-pointer = 指针
settings-tracking-speed = 跟踪速度
settings-pointer-acceleration = 加速
settings-scrolling-speed = 滚动速度


## Settings — Sound

settings-interface-sounds = 界面声音
settings-sound-theme = 声音主题
settings-group-sound-output = 输出设备
settings-group-sound-input = 输入设备
settings-sound-output-device = 输出设备
settings-sound-input-device = 输入设备
settings-sound-volume = 音量
settings-sound-mute = 静音
settings-sound-no-outputs = 没有输出设备
settings-sound-no-inputs = 没有输入设备
settings-sound-unavailable = 没有声音服务器响应。声音需要带 pipewire-pulse 的 PipeWire 或 PulseAudio，以及 pactl。
settings-sound-show = 显示
settings-sound-view-playback = 播放
settings-sound-view-recording = 录音
settings-sound-view-configuration = 配置
settings-sound-port = 端口
settings-sound-unplugged = 未插入
settings-sound-default = 设为默认
settings-sound-profile = 配置文件
settings-sound-no-playback = 没有应用正在播放声音
settings-sound-no-recording = 没有应用正在录音
settings-sound-no-cards = 没有声卡


## Settings — Power

settings-manage-lid-switch = 处理合盖开关
settings-manage-lid-switch-detail = 合盖时由 Otto 而不是 logind 进入睡眠
settings-on-lid-close = 合上盖子时
settings-on-lid-close-detail = 睡眠遵循“睡眠方式”。有外接显示器或远程连接时不会睡眠
settings-on-power-button = 电源键


## Settings — Lock & Login

settings-group-lock = 锁定
settings-lock-after = 多久后锁定
settings-lock-screen = 锁屏程序
settings-lock-screen-detail = 下次锁定屏幕时生效
settings-lock-screen-arguments = 锁屏程序参数
settings-lock-on-suspend = 睡眠时锁定
settings-group-login = 登录
settings-greeter = 登录界面
settings-greeter-detail = 下次登录时生效
settings-greeter-arguments = 登录界面参数
settings-group-start-at-login = 登录时启动
settings-startup-bar = 顶栏
settings-startup-bar-detail = 屏幕顶部的栏
settings-startup-islands = 灵动岛
settings-startup-islands-detail = 通知、活动和系统对话框
settings-startup-dictate = 听写
settings-startup-dictate-detail = 在任何文本框中语音转文字
settings-startup-stash = 暂存
settings-startup-stash-detail = 收集你想在“提问”中询问内容的卡片
settings-startup-canvas = 智能体面板
settings-startup-canvas-detail = 从右边缘轻扫调出的侧边画布
settings-startup-add = 添加命令
settings-startup-add-detail = 输入命令并按回车。下次登录时生效
settings-startup-choose-title = 选择应用或程序
settings-startup-filter-apps = 应用程序
settings-startup-filter-all = 所有文件
settings-startup-xdg-detail = ~/.config/autostart 和 /etc/xdg/autostart 中的条目。下次登录时生效
settings-startup-apps = 启动应用
settings-startup-apps-otto = 仅 Otto
settings-startup-apps-xdg = Otto + XDG
settings-startup-list = 登录时启动的应用
settings-startup-menu-app = 应用或程序…
settings-startup-menu-command = 命令…
settings-startup-open-config = 打开配置文件
settings-lock-never = 从不
settings-value-on = 开
settings-value-off = 关
settings-value-empty = 无
settings-locked-by-admin = 由管理员设置
settings-saved-for-everyone = 为这台电脑上的所有人保存，需要管理员密码
settings-overrides-system = 覆盖了系统设置：{ $value }
settings-use-system-setting = 还原
settings-system-wide-row = 这台电脑上的所有人
settings-system-wide-detail = 将这些设为每位用户的初始设置
settings-system-wide-button = 为整个系统保存…
settings-system-wide-title = 为所有人保存“{ $pane }”设置
settings-system-wide-body = 这台电脑上的所有人都会从这些设置开始。除非你锁定，否则他们仍可为自己更改。
settings-system-wide-lock = 不允许其他用户更改
settings-system-wide-save = 为所有人保存
settings-system-wide-waiting = 正在等待管理员密码…
settings-system-wide-cancelled = 没有保存任何内容。
settings-login-background-failed = 无法更改登录界面背景
settings-login-background-not-image = 不是 PNG、JPEG 或 WebP 图片
settings-login-background-too-large = 大于 20 MB
settings-images-filter = 图片
# The auto-lock interval pop-up.
settings-interval-minutes =
    { $count ->
       *[other] { $count } 分钟
    }
settings-interval-hours =
    { $count ->
       *[other] { $count } 小时
    }
settings-interval-seconds =
    { $count ->
       *[other] { $count } 秒
    }


## Settings — Search
##
## The file index Files searches, which LocalSearch keeps. These rows show
## what it is doing and change what it looks at, through the [search] section
## of Otto's configuration.

settings-search-intro = “文件”会在 LocalSearch 于后台持续更新的文件索引中搜索。
# The row showing what the indexer is doing.
settings-search-index = 文件索引
settings-search-checking = 正在检查…
# $files is already written with its digits grouped, such as 48,210.
settings-search-idle = 已是最新 · { $files } 个文件
settings-search-idle-uncounted = 已是最新
# $percent is how far through the indexer is, 0 to 99.
settings-search-indexing = 正在索引… { $percent }%
# $minutes is the indexer's own estimate, rounded up.
settings-search-indexing-minutes = 正在索引… { $percent }% · 约剩 { $minutes } 分钟
settings-search-indexing-hours = 正在索引… { $percent }% · 约剩 { $hours } 小时
settings-search-paused = 已暂停
settings-search-paused-detail = 电池电量或磁盘空间不足时，或有应用请求时，索引器会暂停，之后会自动继续。
# Under a Start button. A search starts the indexer by itself too.
settings-search-stopped = 未运行。搜索时会自动启动，也可以现在启动。
settings-search-start = 启动
settings-search-missing = 未安装
# localsearch is the package name; keep it as is.
settings-search-missing-detail = 文件搜索需要 localsearch 软件包。安装后请重新打开此页面。
# What goes between groups of three digits in a count: 48,210. Written as
# a string so a space survives.
settings-search-digit-separator = { "," }
# The heading over the folders, switches and Re-index.
settings-search-looks-in = 索引范围
settings-search-folders = 文件夹
# The home folder, in the list of folders the index looks in.
settings-search-folder-home = 主文件夹
settings-search-folders-none = 无
# The row under the folders, whose button opens a folder picker.
settings-search-add-folder = 添加文件夹
settings-search-choose = 选择…
settings-search-add-folder-detail = 搜索会查看每个文件夹及其中的全部内容
# $folder is the folder just chosen, named as the list names it.
settings-search-folder-duplicate = { $folder } 已在列表中
# $folder is the folder just chosen; $parent is the listed folder it is in,
# such as Home.
settings-search-folder-covered = { $folder } 已作为 { $parent } 的一部分被搜索
# Under Folders when the list is empty.
settings-search-folders-empty = 没有索引任何内容，因此搜索找不到文件
# The title of the folder picker.
settings-search-choose-folder-title = 选择要搜索的文件夹
settings-search-picker-failed = 无法打开文件夹选择器
# Leaves out folders that hold a .git folder, which is to say code.
settings-search-skip-repos = 跳过代码仓库
settings-search-skip-repos-detail = 不索引其中含有 .git 文件夹的文件夹
settings-search-removable = 搜索可移动驱动器
settings-search-removable-detail = 在 U 盘等驱动器接入时为其建立索引
settings-search-reindex = 重新索引主文件夹
# The button on the Re-index Home row.
settings-search-reindex-button = 重新索引
settings-search-reindex-detail = 搜索结果看起来过时时使用。主文件夹中的所有内容都会重新检查。
settings-search-reindex-asked = 已请求索引器重新检查主文件夹，可能需要一段时间。
settings-search-reindex-failed = 无法连接索引器。它在运行吗？


## Settings — Agents
##
## The agents Ask sends requests to, read from agents.toml. Changes wait for
## Apply, which saves the file and restarts the agent service.

settings-agents-intro = Ask 可以把请求交给这些智能体。权限决定智能体想执行操作时如何处理，它的文件夹就是它能读取的全部内容。
settings-agents-default = 默认智能体
settings-agents-default-detail = 未选择智能体时，请求交给谁
settings-agents-backend = 会话运行于
settings-agents-backend-auto-herdr = 在 herdr 中，因为已安装
settings-agents-backend-auto-acp = 在 Otto 中，因为未安装 herdr
settings-agents-backend-herdr-detail = 每个智能体使用独立终端。仅限 Claude Code、pi 和 opencode
settings-agents-backend-acp-detail = 由 Otto 直接运行所有智能体
settings-agents-backend-auto = 自动
settings-agents-backend-herdr = herdr
settings-agents-backend-acp = Otto
# The row holding the Revert and Apply buttons.
settings-agents-changes = 更改
settings-agents-revert = 还原
settings-agents-apply = 应用
settings-agents-saved = 已全部保存
settings-agents-unsaved = 尚未保存。“应用”会写入 agents.toml 并重启智能体服务。
# $error is the reason, as the system gives it.
settings-agents-failed = 无法保存：{ $error }
# The otto-agents service, which runs the agents; the row shows whether it is
# up, with Start or Restart.
settings-agents-service = 智能体服务
settings-agents-service-checking = 正在检查…
settings-agents-service-running = 正在运行
settings-agents-service-stopped = 已停止。服务启动前，Ask 无法连接任何智能体。
settings-agents-service-failed = 因错误而停止。原因可通过 journalctl --user -u otto-agents 查看。
settings-agents-service-missing = 未安装
# The system has no systemctl, so the app can't tell whether the service runs.
settings-agents-service-unmanaged = 无法确定：此系统没有 systemctl
settings-agents-start = 启动
settings-agents-restart = 重启
# The row that opens agents.toml. Its path is shown under it.
settings-agents-file = 配置文件
settings-agents-none = 尚未设置智能体
settings-agents-none-detail = 添加到 { $path } 即可。Ask 与智能体指南中有说明。
# Titles an agent's section. $id is how agents.toml and the agent's sessions
# know it, such as claude.
settings-agent-id = id：{ $id }
# The field that replaces that row while the agent is being renamed.
settings-agent-name = 名称
settings-agents-rename = 重命名
# The row under the list of agents, holding its Add button.
settings-agents-add = 新建智能体
# What an agent is called until it is renamed.
settings-agents-new-name = 新智能体
# The program an agent runs on: Claude Code, Codex, OpenCode and so on.
settings-agent-harness = 程序
# A harness Settings doesn't recognise, set up by its command alone.
settings-agent-harness-custom = 自定义
settings-agent-command = 命令
# Which agent file the agent runs as: who it is and how it answers.
settings-agent-instructions = 指令
# No instructions from Otto: the harness runs as itself, Claude Code as
# Claude Code and so on.
settings-agent-instructions-default = 默认
settings-agent-instructions-detail = 智能体文件位于 ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file the agent names, which wasn't found.
settings-agent-instructions-missing = 没有名为 { $name } 的智能体文件。请将其放入 ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file; Hermes runs it in a profile of that name, which
# Hermes has to make.
settings-agent-instructions-hermes = Hermes 需要为此创建配置文件：运行 hermes profile create { $name }
# The row that opens the agent file. Its path is shown under it.
settings-agent-instructions-file = 指令文件
settings-agent-permissions = 权限
settings-agent-permissions-deny = 始终拒绝
settings-agent-permissions-ask = 询问我
settings-agent-permissions-allow = 始终允许
settings-agent-model = 模型
settings-agent-folder = 文件夹
# Under an agent's Folder when none is set. $path is Ask's scratch folder,
# such as ~/.local/state/otto/ask.
settings-agent-folder-unset = 未设置：会话从临时文件夹 { $path } 开始
settings-agent-folder-detail = 智能体可以读取其中的所有内容
# The tint of an agent's cards in Ask. None keeps the plain material.
settings-agent-colour = 颜色
settings-agent-colour-none = 无
settings-agent-colour-red = 红色
settings-agent-colour-orange = 橙色
settings-agent-colour-amber = 琥珀色
settings-agent-colour-yellow = 黄色
settings-agent-colour-lime = 青柠色
settings-agent-colour-green = 绿色
settings-agent-colour-teal = 青绿色
settings-agent-colour-cyan = 青色
settings-agent-colour-blue = 蓝色
settings-agent-colour-indigo = 靛蓝色
settings-agent-colour-violet = 紫罗兰色
settings-agent-colour-magenta = 洋红色


## Settings — choices
##
## The options inside pop-up menus. Each belongs to the setting named in its
## key, so the same English word may need different translations in different
## languages depending on what it modifies.

settings-choice-light = 浅色
settings-choice-dark = 深色
settings-choice-controls-left = 左侧
settings-choice-controls-right = 右侧
settings-choice-position-bottom = 底部
settings-choice-position-left = 左侧
settings-choice-position-right = 右侧
settings-choice-clickfinger = 用手指点按
settings-choice-buttonareas = 在角落点按
settings-choice-accel-flat = 无加速
settings-choice-accel-adaptive = 自适应
settings-choice-lid-auto = 睡眠
settings-choice-lid-disable-internal = 保持运行
settings-choice-power-ignore = 不执行任何操作
settings-choice-power-lock = 锁定屏幕
settings-choice-power-suspend = 睡眠
settings-choice-power-shutdown = 关机
settings-choice-widget-none = 无
settings-choice-widget-calendar = 日历
# The next two name pages whose text is in English, so they stay as written.
settings-choice-widget-cross-pad = Cross pad
settings-choice-widget-grid-pad = Grid pad
# How a background image fills the screen.
settings-choice-background-fill = 填充屏幕
settings-choice-background-fit = 适合屏幕
settings-choice-background-stretch = 拉伸以填充
settings-choice-background-center = 居中
settings-choice-background-tile = 拼贴
settings-choice-background-span = 跨越所有显示器
# The automatic option for a theme that follows the system.
settings-choice-auto = 自动


## Settings — readouts
##
## Units shown beside a slider. $value is already formatted as a number.

settings-readout-percent = { $value }%
settings-readout-pixels = { $value } px
settings-readout-milliseconds = { $value } 毫秒
settings-readout-seconds = { $value } 秒
# Key repeats per second.
settings-readout-per-second = { $value } 次/秒


## Files — windows

files-window-title = 文件
# The Get Info panel's own window.
files-info-window-title = 简介


## Files — commands

files-get-info = 显示简介
files-open-with = 打开方式…
files-open-with-window-title = 打开方式
files-open-with-count =
    { $count ->
       *[other] { $count } 个文件
    }
files-open-with-mixed = 多种文件类型
files-open-with-search = 搜索应用程序
files-open-with-default = 默认
files-open-with-other-apps = 其他应用程序
files-open-with-no-match = 没有匹配的应用程序
files-open-with-always = 始终使用此应用程序打开“{ $kind }”
files-open-with-not-remembered = 已打开，但未保存此选择：{ $error }
files-new-folder = 新建文件夹
files-desk-open-in-files = 在文件中打开
# The desk's background menu: how the icons are laid out. Grid keeps them
# sorted; Free leaves each where it was dropped.
files-desk-arrange = 排列方式
files-desk-arrange-grid = 有序网格
files-desk-arrange-free = 自由排列
# Puts every icon on the desk back in sorted order.
files-desk-clean-up = 整理
files-desk-edit-done = 完成
# The desk's overflow tile: the caption under it, and what a screen reader
# says for it. $count is how many items it holds.
files-desk-overflow-caption = 更多项目
files-desk-overflow =
    { $count ->
       *[other] 另外 { $count } 项
    }
files-move-to-trash = 移到废纸篓
# $count is always two or more; the single-item case uses files-move-to-trash.
files-move-count-to-trash =
    { $count ->
       *[other] 将 { $count } 个项目移到废纸篓
    }
files-put-back = 放回原处
files-empty-trash = 清倒废纸篓
files-delete-immediately = 立即删除
# $count 总是两个或更多；单个项目使用 files-delete-immediately。
files-delete-count-immediately =
    { $count ->
       *[other] 立即删除 { $count } 个项目
    }


## Files — sidebar and columns

files-places = 位置
files-recent = 最近使用
files-home = 个人文件夹
files-desktop = 桌面
files-documents = 文稿
files-downloads = 下载
files-music = 音乐
files-pictures = 图片
files-videos = 影片
files-trash = 废纸篓

# The Recent listing's day headings, over the run of files saved in each.
files-recent-today = 今天
files-recent-yesterday = 昨天
files-recent-this-week = 本周早些时候
files-recent-this-month = 本月早些时候
files-recent-earlier = 更早
# 当需要文件夹的命令（重命名、打开、移到废纸篓、快速查看）用在背后没有文件夹的
# 列表上时显示：“最近使用”或搜索结果。
files-synthetic-no-action = 这个列表没有对应的文件夹。
files-recent-grid-only = “最近使用”以网格显示。
files-recent-not-a-folder = “最近使用”是一个列表，不是文件夹。
files-recent-no-location = “最近使用”没有可前往的位置。

# The filter strip between the header and the listing, and what it reports.
files-search-placeholder = 筛选“{ $folder }”
files-search-scope-folder = 当前文件夹
files-search-scope-everywhere = 所有位置
files-search-found =
    { $count ->
       *[other] { $count } 个结果
    }
files-search-none = 未找到任何内容
files-search-no-columns = 结果没有可显示的列。
# Shown in place of a result count when the desktop's file indexer is not
# running. Search and Recent both go through it, so neither can answer without
# it — and an empty listing would read as "no such file" rather than as
# "nothing was able to look".
files-search-unavailable = 文件索引已关闭
files-search-indexing = 仍在建立索引（{ $percent }%），结果可能不完整
files-search-indexing-paused = 索引已暂停，结果可能不完整

files-preview-dimensions = { $width } × { $height }
files-preview-animation = { $width } × { $height } · { $duration }

files-column-name = 名称
files-column-size = 大小
files-column-kind = 种类
files-column-date-modified = 修改日期
# 废纸篓窗口中“种类”列的标题，在那里文件从哪里来比它是什么类型更重要。
files-column-original-location = 原始位置


## Files — kinds
##
## The Kind column. These name what a file is, as a user would say it.

files-kind-folder = 文件夹
attachments-screen-region = 屏幕区域
files-add-to-stash = 添加到收集
files-add-to-sidebar = 添加到边栏
files-remove-from-sidebar = 从边栏移除
files-sidebar-show = 显示“{ $place }”
files-sidebar-save-failed = 无法更新边栏：{ $error }
files-kind-image = 图像
files-kind-movie = 影片
files-kind-audio = 音频
files-kind-text = 文本
files-kind-document = 文稿
files-kind-archive = 归档
files-kind-application = 应用程序


## Files — status
##
## The line under the listing. It reports what just happened; it never
## apologises and never blames.

files-loading = 正在载入…
files-empty = 空
# The idle line: what the folder holds.
files-status-no-items = 没有项目
files-status-items =
    { $count ->
       *[other] { $count } 个项目
    }
# $items is an already-formatted count from files-status-items.
files-status-items-hidden = { $items }，{ $hidden } 个隐藏
files-status-selected = 已选择 { $total } 个中的 { $count } 个
files-status-opening-preview = 正在打开预览…
files-task-copying = 正在拷贝第 { $done } 项，共 { $total } 项
files-task-moving = 正在移动第 { $done } 项，共 { $total } 项
# The status bar's fuller line: $name is the file being handled right now.
files-task-progress = { $name } — 第 { $done } 项，共 { $total } 项
files-task-already-running = 一次只能进行一项操作 — 这一项还在进行
files-nothing-to-undo = 没有可撤销的操作
# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undid = 已撤销{ $label }
files-undo-move = 移动
files-undo-copy = 拷贝
files-undo-link = 创建链接
files-undo-delete = 删除
files-undo-rename = 重命名
files-undo-rotate = 旋转
files-undo-flip = 翻转
files-turn-failed = 无法旋转“{ $name }”：{ $error }
# $name is a file or folder name, already wrapped in quotation marks.
files-renamed-to = 已重命名为“{ $name }”
files-new-folder-created = 新文件夹“{ $name }”
files-gone = “{ $name }”已不在那里
files-no-such-folder = “{ $path }”不存在
files-rename-failed = 无法重命名：{ $error }
files-new-folder-failed = 无法创建文件夹：{ $error }
files-open-failed = 无法打开该文件：{ $error }
files-open-app-broken = 该应用的启动命令有误
files-open-no-app = 没有已安装的应用能打开此类文件
files-new-window-failed = 无法打开新窗口：{ $error }
files-settings-open-failed = 无法打开设置：{ $error }


## Files — the listing

files-folder-empty = 此文件夹是空的。
files-trash-empty = 废纸篓是空的。
# 打开废纸篓里的文件，等于对已经扔掉的东西启动应用程序；这里提供的是先把它
# 放回原处。
files-trash-cant-open = 废纸篓中的项目无法打开。请先放回原处。
files-trash-cant-rename = 废纸篓中的项目无法重命名。
files-folder-denied = 没有查看此文件夹内容的权限。
files-folder-gone = 此文件夹已不存在。
files-folder-open-failed = 无法打开此文件夹：{ $error }


## Files — Get Info
##
## The panel behind Get Info. The left column is a set of field names; keep
## them short, they share a narrow column with the values beside them.

files-info-where = 位置
files-info-kind = 种类
files-info-text = 文字
files-info-text-reading = 正在识别…
files-info-text-words = { $count } 个词
files-info-text-none = 没有文字
files-info-text-unread = 尚未识别
files-info-modified = 修改时间
files-info-created = 创建时间
files-info-accessed = 访问时间
files-info-owner = 所有者
files-info-links-to = 链接到
files-info-permissions = 权限
# Column headers over the permission checkboxes — narrower still.
files-perm-read = 读
files-perm-write = 写
files-perm-exec = 执行
# Row labels: who each set of permissions applies to.
files-perm-owner = 所有者
files-perm-group = 群组
files-perm-everyone = 所有人


## Files — the file picker
##
## Shown to other applications through the desktop portal, so these are the
## first Otto strings many users see.

files-picker-open = 打开
files-picker-save-as = 存储为
files-picker-save-files = 存储文件
files-picker-all-files = 所有文件
# The label beside the name field, so it carries its colon.
files-picker-save-as-field = 存储为：

# Why the Save button is refusing. Each states the situation, not the mistake.
files-save-enter-a-name = 名称不能为空
files-save-name-has-slash = 名称不能包含“/”
files-save-name-reserved = 该名称已被保留
files-save-nowhere = 没有可存储的位置
files-save-permission-denied = 没有在此处存储的权限

# Confirming an overwrite. $name is a file name, already in quotation marks;
# $count is always two or more.
files-replace-one = “{ $name }”已存在。要替换吗？
files-replace-one-detail = 替换会覆盖它现有的内容。
files-replace-many = 其中 { $count } 个文件已存在。要替换吗？
files-replace-many-detail = 替换会覆盖它们现有的内容。
files-delete-forever-one = 要永久删除“{ $name }”吗？
files-delete-forever-many = 要永久删除 { $count } 个项目吗？
files-delete-forever-detail = 此操作无法撤销。
files-empty-trash-confirm = 要清倒废纸篓吗？
files-empty-trash-detail =
    { $count ->
       *[other] { $count } 个项目将被永久删除。此操作无法撤销。
    }


## Files — sizes
##
## Byte units. Otto counts in powers of 1000, so these are the SI units — KB,
## not KiB. Most languages keep the symbols as they are; translate only the
## spelled-out "bytes".

size-bytes =
    { $count ->
       *[other] { $count } 字节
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

files-date-modified = { $year }年{ $month }{ $day }日 { $time }

files-month-jan = 1月
files-month-feb = 2月
files-month-mar = 3月
files-month-apr = 4月
files-month-may = 5月
files-month-jun = 6月
files-month-jul = 7月
files-month-aug = 8月
files-month-sep = 9月
files-month-oct = 10月
files-month-nov = 11月
files-month-dec = 12月


## Files — commands

files-new-folder-with-selection = 用所选项目新建文件夹
# $count is always two or more; the single-item case uses
# files-new-folder-with-selection.
files-new-folder-with-count =
    { $count ->
       *[other] 用 { $count } 个项目新建文件夹
    }


## Files — command palette

# The panel opened with Ctrl+P: type a few letters of a command's name to run it.
files-palette-placeholder = 运行命令
files-palette-no-matches = 没有匹配的命令
files-palette-menu-item = 命令面板…
# $count is how many commands the palette is offering; announced when it opens.
files-palette-opened =
    { $count ->
       *[other] 命令面板，{ $count } 个命令
    }

files-command-group-go = 前往
files-command-group-file = 文件
files-command-group-edit = 编辑
files-command-group-view = 显示

files-command-back = 后退
files-command-forward = 前进
files-command-up = 上一级
files-command-go-to-path = 前往路径
files-command-go-to-place = 前往位置
files-command-undo = 撤销
files-command-select-all = 全选
files-command-select-matching = 选择匹配项
files-command-move-to = 移到文件夹
files-command-change-view = 更改视图
files-command-sort-by = 排序方式
files-command-show-hidden = 显示隐藏文件
files-command-hide-hidden = 不显示隐藏文件
files-command-quick-look = 快速查看
files-command-search = 搜索
files-command-recognise-text = 运行文字识别
files-recognise-no-pictures = 这里没有可识别的文字

# The non-editable prefix the palette's field wears while an argument is being
# typed. A colon and a space are added after it.
files-command-go-to-path-prompt = 前往路径
files-command-go-to-place-prompt = 前往位置
files-command-rename-prompt = 重命名为
files-command-new-folder-prompt = 新文件夹名称
files-command-change-view-prompt = 视图
files-command-sort-by-prompt = 排序方式
files-command-search-prompt = 搜索
files-command-select-matching-prompt = 选择匹配
files-command-move-to-prompt = 移到
files-command-rename-many-prompt = 重命名为

# The one-word name of what a command is asking for, shown dimmed after its
# title in the list.
files-command-arg-path = 路径
files-command-arg-place = 位置
files-command-arg-name = 名称
files-command-arg-view = 视图
files-command-arg-sort = 依据
files-command-arg-query = 文本
files-command-arg-pattern = 模式

files-view-list = 列表
files-view-grid = 网格
files-view-columns = 分栏
# Refused when a name could not belong to a file — empty, or with a slash in it.
files-name-invalid = 这不是文件可以使用的名称
files-no-pattern = 输入一个模式，例如 *.png
files-nothing-matches = 没有与“{ $pattern }”匹配的项目

# Renaming a selection from one pattern — see `rename.rs` for the pattern.
files-rename-many = 重命名 { $count } 个项目
# The dry run's summary line under the palette's rows.
files-rename-preview = 将重命名 { $total } 个中的 { $count } 个
files-rename-preview-unchanged = 不会有任何变化
files-rename-conflicts =
    { $count ->
       *[other] { $count } 个名称已被占用
    }
files-rename-invalid =
    { $count ->
       *[other] { $count } 个名称将为空
    }
files-renamed-count = 已重命名 { $count } 个项目

# Scripts in ~/.config/otto/files-scripts/; see components/otto-files/src/scripts.rs.
files-script-running = 正在运行{ $title }…
files-script-failed-quietly = 脚本失败，未说明原因
files-script-timed-out = 脚本耗时过长
files-nothing-selected = 没有选择任何项目
files-cant-move-into-itself = 文件夹无法移到其自身中
# $count is how many entries a pattern selected.
files-selected-count =
    { $count ->
       *[other] 已选择 { $count } 个项目
    }
files-name-taken = “{ $name }”已存在


## Files — status

files-undo-new-folder-with-selection = 用所选项目新建文件夹


## Bar
##
## The menu bar across the top of the screen.

# The clock's format, as chrono specifiers — NOT prose. Rewrite it to the
# locale's own convention: 24-hour here, 12-hour with %p for en-US, and the
# day before the month everywhere except en-US. Do not add or remove %S:
# whether seconds show is a user setting, and it changes how often the bar
# redraws.
bar-clock-format = %-m月%-d日 %A  %H:%M

## Top bar — battery

bar-battery-percent = 电池 { $percent }%
bar-battery-remaining = 电池 { $percent }% — 剩余 { $time }
bar-battery-charging-time = 电池 { $percent }% — { $time } 后充满
bar-battery-full = 电池 { $percent }% — 已充满
bar-battery-charging = 电池 { $percent }% — 正在充电
bar-battery-plugged = 电池 { $percent }% — 已接通电源，未在充电
bar-cpu-frequency = CPU 平均 { $avg } GHz，峰值 { $max } GHz
bar-cpu-governor = 调速器：{ $governor }
bar-power-saver = 节能
bar-power-balanced = 平衡
bar-power-performance = 性能
bar-power-settings = 电源设置…
bar-keyboard-settings = 键盘设置…
bar-notifications-do-not-disturb = 勿扰模式
bar-notifications-settings = 通知设置…
bar-notifications-label = 通知
bar-notifications-label-dnd = 通知，勿扰模式已开启
bar-keyboard-layout-label = 键盘布局：{ $layout }
bar-otto-menu = Otto
bar-otto-update-available = 有新版本可用…
bar-otto-about = 关于 Otto
bar-otto-settings = 设置…
bar-otto-lock = 锁定屏幕
bar-otto-lock-shortcut = Ctrl+Alt+Esc
bar-otto-log-out = 注销
# The menu under the focused application's name in the top bar.
bar-app-minimize = 最小化
bar-app-quit = 退出 { $app }
bar-logout-title = 现在注销?
bar-logout-body = 会先请各个应用关闭,让未保存的内容有机会保存。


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
settings-not-set = 未设置
# The button that opens the file picker, and the field beside it before a file
# has been chosen.
settings-choose = 选取…
settings-no-file-chosen = 未选取文件
settings-choose-background-image = 选取背景图片

# The settings window's title bar. $pane is the selected pane's name.
settings-window-title = Otto 设置 —— { $pane }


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
schema-screen-scale-label = 显示器缩放
schema-screen-scale-description = 应用于整个桌面的全局缩放系数。
schema-theme-scheme-label = 配色方案
schema-theme-scheme-description = 浅色或深色配色方案。
schema-accent-color-label = 强调色
schema-accent-color-description = 随浅色与深色方案变化的调色板名称，或 #RRGGBB 颜色值。
schema-rounded-corners-label = 圆角
schema-rounded-corners-description = Dock、顶部菜单栏、窗口装饰以及桌面自身的面板。
schema-frosting-label = 磨砂效果
schema-frosting-description = 程序坞、顶栏、启动器和桌面面板背后的半透明模糊材质。
schema-window-controls-side-label = 窗口控件
schema-window-controls-side-description = 关闭、最小化和缩放控件位于窗口标题栏的哪一端。
schema-show-maximize-button-label = 最大化按钮
schema-show-maximize-button-description = 在窗口标题栏中显示缩放控件。默认关闭：双击标题栏同样可以缩放窗口。
schema-font-family-label = 界面字体
schema-font-family-description = Otto 自身界面使用的字体族。
schema-desk-enabled-label = 在桌面上显示文件
schema-desk-enabled-description = “桌面”文件夹中的文件，显示在窗口后面。
schema-canvas-width-label = 侧边画布宽度
schema-canvas-width-description = 侧边画布的宽度，以逻辑点为单位。其中的所有内容都按此宽度绘制。
schema-canvas-show-in-expose-label = 在 Exposé 中显示侧边画布
schema-canvas-show-in-expose-description = 在 Exposé 右侧显示侧边画布。关闭后，Exposé 打开时它会淡出。
schema-desktop-widget-label = 背景小组件
schema-desktop-widget-description = 绘制在壁纸之上、窗口后面的全屏页面。需要 ewwii。
schema-topbar-show-clock-label = 显示日期和时间
schema-topbar-show-clock-description = 顶部栏右端的时钟。
schema-topbar-clock-format-label = 时钟格式
schema-topbar-clock-format-description = 顶部栏显示日期和时间所用的 strftime 格式。留空则跟随语言。
schema-topbar-show-app-menu-label = 显示应用程序菜单
schema-topbar-show-app-menu-description = 当前应用的菜单，显示在顶部栏中其名称旁边。
schema-background-color-label = 背景颜色
schema-background-color-description = 桌面背景颜色，以十六进制字符串表示：没有图片时显示的渐变，以及适合屏幕或居中的图片周围显示的颜色。
schema-background-image-label = 背景图片
schema-background-image-description = 桌面背景图片的路径。留空表示不使用。
schema-background-mode-label = 背景显示方式
schema-background-mode-description = 背景图片如何填满屏幕。
schema-background-position-x-label = 背景水平位置
schema-background-position-x-description = 裁切后的背景图片显示哪一部分，以及较小的图片放在哪里，从 0（左）到 1（右）。
schema-background-position-y-label = 背景垂直位置
schema-background-position-y-description = 裁切后的背景图片显示哪一部分，以及较小的图片放在哪里，从 0（上）到 1（下）。
schema-background-zoom-label = 背景缩放
schema-background-zoom-description = 填充屏幕或跨越显示器的背景图片的放大倍数，从 1（刚好覆盖屏幕）起。
schema-cursor-theme-label = 光标主题
schema-cursor-theme-description = XCursor 主题的名称。
schema-cursor-size-label = 光标大小
schema-cursor-size-description = 光标大小，以逻辑像素计。
schema-icon-theme-label = 图标主题
schema-icon-theme-description = 图标主题的名称。留空则自动检测。
schema-gtk-theme-label = GTK 主题
schema-gtk-theme-description = 交给客户端的 GTK 主题名称。留空则自动检测。
schema-locales-label = 语言环境
schema-locales-description = 首选的语言环境，最优先的在前。

# --- tiling ---
schema-tiling-decoration-label = 平铺窗口装饰
schema-tiling-decoration-description = 窗口平铺时保留多少装饰：一条与文字行等高、带标题和关闭按钮的横栏，或完全不带横栏，此时以细线边框标记当前活动的平铺窗口。
schema-tiling-inner-gap-label = 窗口之间的间距
schema-tiling-inner-gap-description = 两个相邻窗口之间留出的逻辑像素。
schema-tiling-outer-gap-label = 窗口四周的间距
schema-tiling-outer-gap-description = 窗口与屏幕边缘之间留出的逻辑像素。
schema-tiling-smart-gaps-label = 只有一个窗口时不留间距
schema-tiling-smart-gaps-description = 桌面上只有一个窗口时完全不留间距，以免单个窗口无端显得内缩。
schema-tiling-resize-step-label = 调整步长
schema-tiling-resize-step-description = 键盘每调整一步，容器改变多少，以其宽度或高度的比例计。
schema-tiling-layout-duration-label = 布局动画
schema-tiling-layout-duration-description = 一次布局变化所需的秒数：窗口加入或离开树、移动、交换、均分。为零则直接就位。
schema-tiling-layout-bounce-label = 布局回弹
schema-tiling-layout-bounce-description = 布局变化在停稳前越过目标的幅度。为零则不越过直接停稳。
schema-tiling-mode-duration-label = 平铺模式动画
schema-tiling-mode-duration-description = 开启或关闭平铺、每个窗口飞向各自格子时，桌面重新排布所需的秒数。为零则直接就位。
schema-tiling-mode-bounce-label = 平铺模式回弹
schema-tiling-mode-bounce-description = 这次重新排布在停稳前越过目标的幅度。

# --- dock ---
schema-dock-size-label = 大小
schema-dock-size-description = Dock 大小的倍数。
schema-dock-position-label = 屏幕上的位置
schema-dock-position-description = Dock 所处的屏幕边缘。
schema-dock-autohide-label = 自动隐藏
schema-dock-autohide-description = 隐藏 Dock，直到指针到达它所在的屏幕边缘。
schema-dock-magnification-label = 放大
schema-dock-magnification-description = 放大指针下方的图标。
schema-dock-genie-scale-label = 放大幅度
schema-dock-genie-scale-description = 指针下方的图标放大多少。
schema-dock-genie-span-label = 放大范围
schema-dock-genie-span-description = 放大效果波及多少个相邻图标。
schema-dock-colorize-icons-label = 图标着色
schema-dock-colorize-icons-description = 用单一颜色为 Dock 图标着色。
schema-dock-colorize-color-label = 图标色调
schema-dock-colorize-color-description = 用于为 Dock 图标着色的颜色，以十六进制字符串表示。
schema-dock-colorize-intensity-label = 图标色调强度
schema-dock-colorize-intensity-description = 色调施加的强度。

# --- general ---
schema-keyboard-repeat-delay-label = 重复延迟
schema-keyboard-repeat-delay-description = 按住一个键多少毫秒后开始重复。
schema-keyboard-repeat-rate-label = 重复速率
schema-keyboard-repeat-rate-description = 按住一个键时每秒重复的次数。

# --- input ---
schema-input-xkb-layout-label = 键盘布局
schema-input-xkb-layout-description = XKB 布局名称，以逗号分隔，第一个在启动时生效。留空则使用系统默认值。
schema-input-xkb-variant-label = 键盘变体
schema-input-xkb-variant-description = XKB 变体名称，以逗号分隔，每个布局一个。留空则使用各布局的标准变体。
schema-input-xkb-options-label = 键盘选项
schema-input-xkb-options-description = XKB 选项字符串。
schema-input-show-layout-in-bar-label = 在栏中显示布局
schema-input-show-layout-in-bar-description = 有多个布局时，在 otto-bar 中显示当前键盘布局。
schema-input-press-and-hold-accents-label = 长按输入重音字母
schema-input-press-and-hold-accents-description = 长按 e 或 n 等字母时，在文本光标处显示其带重音的形式，而不是重复输入。
schema-input-caps-lock-dictation-label = 用大写锁定键听写
schema-input-caps-lock-dictation-description = 大写锁定键用来开始和停止听写，不再锁定大写；听写收音时，它的指示灯亮起。
schema-input-tap-enabled-label = 轻点来点按
schema-input-tap-enabled-description = 将触控板上的轻点视为点按。
schema-input-tap-drag-enabled-label = 轻点拖移
schema-input-tap-drag-enabled-description = 轻点后按住不放即开始拖移。
schema-input-tap-drag-lock-enabled-label = 拖移锁定
schema-input-tap-drag-lock-enabled-description = 手指短暂抬起时轻点拖移继续保持。
schema-input-touchpad-click-method-label = 点按方式
schema-input-touchpad-click-method-description = 点按取决于手指数量还是按钮区域。
schema-input-touchpad-dwt-enabled-label = 打字时停用
schema-input-touchpad-dwt-enabled-description = 使用键盘期间忽略触控板。
schema-input-touchpad-natural-scroll-enabled-label = 自然滚动
schema-input-touchpad-natural-scroll-enabled-description = 内容跟随手指移动。
schema-input-touchpad-left-handed-label = 左手模式
schema-input-touchpad-left-handed-description = 交换主要按钮和次要按钮。
schema-input-touchpad-middle-emulation-enabled-label = 模拟中键点按
schema-input-touchpad-middle-emulation-enabled-description = 同时按下两个按钮即为中键点按。
schema-input-scroll-speed-label = 滚动速度
schema-input-scroll-speed-description = 施加于滚动事件的软件倍数。
schema-input-pointer-accel-speed-label = 指针速度
schema-input-pointer-accel-speed-description = 指针加速，从 -1（最慢）到 1（最快）。
schema-input-pointer-accel-profile-label = 指针加速
schema-input-pointer-accel-profile-description = 恒定为原始速度；自适应遵循 libinput 的曲线。

# --- audio ---
schema-audio-sound-enabled-label = 界面声音
schema-audio-sound-enabled-description = 为界面事件播放声音反馈。
schema-audio-sound-theme-label = 声音主题
schema-audio-sound-theme-description = XDG 声音主题的名称。留空则自动检测。

# --- power_management ---
schema-power-management-manage-lid-switch-label = 处理合盖开关
schema-power-management-manage-lid-switch-description = 由 Otto 处理合盖，而不是交给 logind。
schema-power-management-on-lid-close-label = 合上盖子时
schema-power-management-on-lid-close-description = 合上笔记本盖子时发生的事。睡眠遵循“睡眠方式”。
schema-power-management-on-power-button-label = 按下电源键时
schema-power-management-on-power-button-description = 按下硬件电源键时发生的事。睡眠遵循“睡眠方式”。

# --- lock ---
schema-lock-locker-command-label = 锁屏命令
schema-lock-locker-command-description = 用于锁定会话的锁屏程序。
schema-lock-locker-args-label = 锁屏程序参数
schema-lock-locker-args-description = 传递给锁屏程序的参数。
schema-lock-on-suspend-label = 电脑睡眠时锁定
schema-lock-on-suspend-description = 在电脑挂起前锁定屏幕，唤醒时显示锁屏。

# --- login ---
schema-login-greeter-command-label = 登录界面命令
schema-login-greeter-command-description = 在登录模式下启动的登录界面程序。
schema-login-greeter-args-label = 登录界面参数
schema-login-greeter-args-description = 传递给登录界面程序的参数。

# --- search ---
schema-search-folders-label = 索引的文件夹
schema-search-folders-description = 文件索引查看的文件夹及其中全部内容。~ 表示你的主文件夹。
schema-search-skip-code-repositories-label = 跳过代码仓库
schema-search-skip-code-repositories-description = 不索引其中含有 .git 文件夹的文件夹。
schema-search-index-removable-drives-label = 搜索可移动驱动器
schema-search-index-removable-drives-description = 在 U 盘等驱动器接入时为其建立索引。

# --- rendering ---
schema-rendering-renderer-label = 渲染器
schema-rendering-renderer-description = Otto 在从登录界面启动的会话中用于绘制的 GPU API。窗口模式会话始终使用 OpenGL。

# --- appswitcher ---
schema-appswitcher-follow-cursor-label = 切换器跟随指针
schema-appswitcher-follow-cursor-description = 在指针所在的输出上显示应用程序切换器。
schema-appswitcher-colorize-icons-label = 切换器图标着色
schema-appswitcher-colorize-icons-description = 让 Dock 的图标色调延伸到应用程序切换器。Dock 的着色关闭时不起作用。


## Late additions

# The auto-detect entry in a theme pop-up, offered when no theme is set.
settings-choice-automatic = 自动
settings-choice-system-language = 系统语言


## Accent colour names
##
## The named accents Otto offers. Colour names, translated the way the
## platform names colours — not invented.

settings-choice-accent-blue = 蓝色
settings-choice-accent-purple = 紫色
settings-choice-accent-pink = 粉色
settings-choice-accent-red = 红色
settings-choice-accent-orange = 橙色
settings-choice-accent-yellow = 黄色
settings-choice-accent-green = 绿色
settings-choice-accent-mint = 薄荷色
settings-choice-accent-teal = 蓝绿色
settings-choice-accent-cyan = 青色
settings-choice-accent-indigo = 靛蓝色
settings-choice-accent-brown = 棕色
settings-choice-accent-graphite = 石墨色
# A workspace nobody has named, in the switcher and expose. `number` counts
# from 1. Follow the platform's own word for a virtual desktop.
workspace-numbered = 桌面 { $number }


## Launcher

# What the search field says when empty. It names the mode, because the
# launcher has three and the field is the only thing that says which is up.
launcher-search-everything = 搜索应用程序和窗口…
launcher-search-apps = 搜索应用程序…
launcher-search-windows = 搜索窗口…
# What is typed matched nothing.
launcher-no-results = 无结果
# Ask mode: what is typed is a request for an AI agent, not a search.
launcher-search-ask = 询问智能体…
# Ask mode, with an agent picked from the list: the empty field says whose
# request it is. { $agent } is the agent's name.
launcher-search-ask-agent = 询问 @{ $agent }…
# Ask mode, once a request has been sent: the empty field takes the next one.
launcher-search-ask-more = 继续提问…
# Agents mode: what is typed narrows the list of agent sessions to pick one
# to open.
launcher-search-agents = 搜索智能体会话…
# Agents mode: a session in the list. Its title, when it has none yet.
launcher-agents-untitled = 未命名会话
# Agents mode: what a session in the list is doing, before its folder.
launcher-agents-idle = 空闲
launcher-agents-done = 已完成
launcher-agents-working = 工作中
launcher-agents-needs-input = 等待回答
launcher-agents-error = 失败
launcher-agents-none = 尚无智能体会话
canvas-sessions-heading = 智能体
stash-drop-invite = 将文件拖放到此处以添加到收集
# Ask mode: the files that go with a request, under it in the log, or above
# the field before it is sent. { $files } is their names, comma-separated.
# Ask mode, while an existing session is being opened to continue it.
launcher-ask-opening = 正在打开会话…
launcher-ask-loading = 正在加载对话…
# The session is going to its terminal window.
launcher-ask-handing-over = 正在终端中继续…
launcher-ask-handing-over-busy = 完成当前工作后在终端中继续…
# The terminal window's title, as the dock shows it.
launcher-ask-window-title = Ask：@{ $agent }：{ $title }
launcher-ask-window-title-agent = Ask：@{ $agent }
launcher-ask-window-title-plain = Ask：{ $title }
launcher-ask-window-title-bare = Ask
# Ask mode: the last line of the log above the field, saying what the agent is
# doing now.
launcher-ask-starting = 正在启动 { $agent }…
launcher-ask-starting-agent = 正在启动智能体…
launcher-ask-thinking = 正在思考…
launcher-ask-writing = 正在撰写…
launcher-ask-running = 正在运行 { $tool }…
launcher-ask-working = 正在工作…
launcher-ask-sending = 正在发送下一条消息…
# The agent asked for permission; its answers are the rows under the field.
launcher-ask-waiting = 正在等待在下方作答
# Ask mode: the line under the status naming the agent and the mode it is in.
# The agent is shown as a handle, like "@Claude"; the mode's name follows in a
# pill of its own, and the hint after it, only when the agent has more than one
# mode. Keep the hint's brackets: they hold it apart from the mode.
launcher-ask-agent = @{ $agent }
launcher-ask-mode-hint = (Shift+Tab 切换)
# Ask mode: a tool call the agent made, in the log. { $tool } is the command or
# file, as the agent names it.
launcher-ask-step-running = ▸ { $tool }
launcher-ask-step-done = ✓ { $tool }
launcher-ask-step-failed = ✗ { $tool }
launcher-ask-step-denied = 已拒绝：{ $tool }
# Ask mode: under a request in the log, what became of it.
launcher-ask-queued = 排队中
launcher-ask-cancelled = 已取消
launcher-ask-failed = 失败：{ $error }
# Ask mode, when the agent service is not running to take a request.
launcher-ask-unreachable = 智能体服务未运行
# Ask mode: the agent asked the person something (a choice, a value, a link to
# open). The rows under the field are the answers; these are their labels.
launcher-input-yes = 是
launcher-input-no = 否
launcher-input-continue = 继续
launcher-input-skip = 跳过此问题
launcher-input-decline = 不回答
launcher-input-open-link = 打开链接
# Sends a request that only asked to open a link.
launcher-input-done = 完成
launcher-input-send = 发送回答
# Beside an option the agent suggests.
launcher-input-suggested = 建议
# What the empty field says while it takes the answer.
launcher-input-type-answer = 回答…
launcher-input-type-number = 数字…
launcher-input-type-other = 或自己回答…
# In the log, above a question when the agent asked several.
launcher-input-progress = 问题 { $current }/{ $total }
# In the log, a question already answered, and its answer.
launcher-input-answer = { $question }：{ $answer }
launcher-input-skipped = 已跳过
# In the log, under a request nobody answered the usual way.
launcher-input-declined = 已拒绝回答
launcher-input-dismissed = 已关闭
launcher-input-unanswered = 未回答
# In the log, under a question, when the answer typed can’t be taken.
launcher-input-error-empty = 此问题需要回答
launcher-input-error-number = 需要是数字
launcher-input-error-integer = 需要是整数
launcher-input-error-min = 不能小于 { $min }
launcher-input-error-max = 不能大于 { $max }
launcher-input-error-short = 至少需要 { $min } 个字符
launcher-input-error-long = 最多 { $max } 个字符
launcher-input-error-pick-min = 至少需要选择 { $min } 项
launcher-input-error-pick-max = 最多可选择 { $max } 项

# The badge on a result row, saying what kind of thing it is. Very short —
# it sits in a small pill beside the result.
launcher-badge-app = 应用
launcher-badge-window = 窗口
launcher-badge-calc = 计算器


## Agent service

## The dialog otto-agents puts up when an agent asks to use a tool. The
## sentence is composed by the service and drawn by the islands.

# { $agent } is the agent's name; { $action } one of the phrases below.
agents-permission-title = { $agent } 请求{ $action }
# What the tool does, by kind. Each completes "{ $agent } wants to …".
agents-permission-read = 读取文件
agents-permission-edit = 编辑文件
agents-permission-delete = 删除文件
agents-permission-move = 移动文件
agents-permission-search = 搜索
agents-permission-execute = 运行命令
agents-permission-fetch = 从网络获取内容
agents-permission-switch-mode = 更改工作方式
agents-permission-tool = 使用工具
# The dialog's body: the session's folder, as ~/… when it is under home.
agents-permission-in-folder = 在 { $folder } 中
# The dialog's own words for the answer buttons, chosen by the option's kind
# rather than the agent's label, which the agent could word misleadingly.
agents-permission-allow = 允许
agents-permission-allow-always = 始终允许
agents-permission-reject = 拒绝
agents-permission-reject-always = 从不允许
# The button that hands the question to the Ask window instead.
agents-permission-open-in-ask = 在 Ask 中打开
# The same button for a session started in Preview about a file: the
# question opens there, beside the file. Use the app's name as in its menu entry.
agents-permission-open-in-preview = 在 Studio 中打开


## Emoji picker

# What the search field says when empty.
emoji-search = 搜索表情符号…
# Shown in the grid when nothing matches what was typed.
emoji-no-results = 未找到表情符号
# The section and tab titles. These are Unicode's own category names, and
# the CLDR translations of them are the reference where one exists.
emoji-group-recent = 最近使用
emoji-group-smileys = 笑脸与情感
emoji-group-people = 人物与身体
emoji-group-nature = 动物与自然
emoji-group-food = 食物与饮料
emoji-group-travel = 旅行与地点
emoji-group-activities = 活动
emoji-group-objects = 物体
emoji-group-symbols = 符号
emoji-group-flags = 旗帜


## Login, lock and authentication
##
## The greeter, the lock screen, and the panel both of them draw. Text that
## arrives from PAM or greetd at runtime is not here: those localise
## themselves, and restating them would be guessing at another program's words.
# Button under the login/lock card, offered only while the fingerprint reader
# is being waited on: it abandons the finger and asks for a password instead.
# The button sizes itself to the text, but it sits on a card 380pt wide — keep
# it to roughly 20 characters so it does not overhang.
auth-enter-password = 输入密码

# Stands in for the person's name above the field when nobody has been
# identified yet — the greeter before a username is typed. Drawn 22pt bold and
# centred on a 380pt card; two or three words at most.
auth-sign-in = 登录

# strftime pattern for the time in the large clock above the login/lock card,
# not prose: only the %-codes and the separators between them are yours.
# Change it where the local convention differs — %-I:%M %p for a 12-hour
# locale. The digits render at 46pt, so keep the result short.
auth-clock-time-format = %H:%M

# strftime pattern for the date under that clock, again not prose. Reorder the
# parts and change the punctuation to suit the locale (German would be
# "%A, %-d. %B"); the weekday and month names are translated by the system, so
# do not spell them out here. Renders at 15pt in a 360pt box.
auth-clock-date-format = %-m月%-d日 %A

### otto-greeter — the login screen shown before any session exists.
### Everything here is drawn on the login card, centred on the wallpaper.
### The card is narrow: prompts sit above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field while the login screen is asking who is logging
# in. One line, above a text field roughly 20 characters wide — keep it to one
# or two words.
greeter-prompt-username = 用户名

# Label above the input field once a password is what is being asked for.
# Replaces the username label in the same place, same width.
greeter-prompt-password = 密码

# Label above the field during the pause between the username being submitted
# and the login service asking its first question. It replaces the prompt, so
# it must fit the same one-line slot. Ends in an ellipsis: work is in progress.
greeter-prompt-authenticating = 正在验证…

# Status line under the field: the login service (greetd) could not be reached
# or stopped responding mid-login. { $error } is the operating system's own
# error text and arrives in English. The line is clipped, not wrapped, so keep
# the part before the error short.
greeter-error-service-unavailable = 登录服务不可用：{ $error }

# Status line under the field: the login service closed the connection while a
# login was in progress. The screen has returned to the username field.
greeter-error-service-gone = 登录服务已断开

# Status line under the field: the session was asked to start and the login
# screen is still here several seconds later, so the session did not launch.
# { $session } is the session's own name from its .desktop file ("Otto",
# "GNOME") and is never translated.
greeter-error-session-did-not-start = { $session } 没有启动

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the session starts. One short line.
greeter-status-authenticated = 已通过验证

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
greeter-status-place-finger = 将手指放在读取器上

# As above, for a swipe reader rather than one you rest a finger on.
greeter-status-swipe-finger = 让手指划过读取器

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names, in the middle of the sentence
# — reorder the line freely, but keep it to the same one clipped line. The
# lock screen says the same thing in lock-status-*-named-finger; the two are
# separate keys because the two screens are separate places.
greeter-status-place-named-finger = 将{ $finger }放在读取器上
greeter-status-swipe-named-finger = 让{ $finger }划过读取器

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
greeter-status-no-match = 未识别出指纹

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
greeter-status-waiting-for-reader = 正在等待指纹读取器…

# Replaces the input field entirely once the login has succeeded and the
# session is being launched. Centred on the card, one short line.
greeter-status-starting-session = 正在启动会话…

# Status line under the field: the system refused the suspend request from the
# login screen (a policy decision, not a failure). One short line.
greeter-power-suspend-denied = 无权进入睡眠

# As above, for the restart request.
greeter-power-restart-denied = 无权重新启动

# As above, for the shut down request.
greeter-power-shutdown-denied = 无权关机

# Status line under the field: the suspend request could not be run at all —
# the system tool behind it is missing or failed to launch. One short line.
greeter-power-suspend-failed = 无法进入睡眠

# As above, for the restart request.
greeter-power-restart-failed = 无法重新启动

# As above, for the shut down request.
greeter-power-shutdown-failed = 无法关机

### otto-lock — the lock screen shown over a running session.
### Everything here is drawn on the unlock card, centred on each screen.
### The card is narrow: the prompt sits above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field on the lock screen. Also the fallback when the
# authentication stack asks a question with no readable text of its own.
# One line, above a field roughly 20 characters wide — one or two words.
lock-prompt-password = 密码

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the screen unlocks. One short line.
lock-status-authenticated = 已通过验证

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
lock-status-place-finger = 将手指放在读取器上

# As above, for a swipe reader rather than one you rest a finger on.
lock-status-swipe-finger = 让手指划过读取器

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names below, in the middle of the
# sentence — reorder the line freely, but keep it to the same one clipped line.
lock-status-place-named-finger = 将{ $finger }放在读取器上
lock-status-swipe-named-finger = 让{ $finger }划过读取器

# The ten fingers a fingerprint reader can ask for by name, as they appear
# inside the two lines above and nowhere else. Lower case, no article: the
# sentence supplies it. If the local grammar needs an article or a possessive
# glued to the name, move it out of the sentence and into these instead.
auth-finger-left-thumb = 左手拇指
auth-finger-left-index = 左手食指
auth-finger-left-middle = 左手中指
auth-finger-left-ring = 左手无名指
auth-finger-left-little = 左手小指
auth-finger-right-thumb = 右手拇指
auth-finger-right-index = 右手食指
auth-finger-right-middle = 右手中指
auth-finger-right-ring = 右手无名指
auth-finger-right-little = 右手小指

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
lock-status-no-match = 未识别出指纹

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
lock-status-waiting-for-reader = 正在等待指纹读取器…

# Status line under the field: the lock screen could not work out whose
# session it is locking, so there is no account to authenticate against.
# Rare, and not recoverable from the lock screen. One line.
lock-error-no-user = 没有可验证的用户

# Status line under the field: the authentication stack stopped answering
# part-way through an attempt. The card offers another try afterwards.
lock-error-service-failed = 验证服务出错

# Status line under the field: the account name of the locked session cannot
# be used for authentication (it contains something the stack rejects).
lock-error-invalid-user = 用户名无效

# Status line under the field: the authentication stack could not be started
# at all, so no password can be checked.
lock-error-unavailable = 验证不可用

# Status line under the field: an attempt failed and the authentication stack
# gave no reason. { $status } is its numeric result code, shown so a support
# request has something to quote; do not translate it.
lock-error-auth-failed = 验证未通过（{ $status }）

# Status line under the field: the system refused the suspend request from the
# lock screen (a policy decision, not a failure). One short line.
lock-power-suspend-denied = 无权进入睡眠

# As above, for the restart request.
lock-power-restart-denied = 无权重新启动

# As above, for the shut down request.
lock-power-shutdown-denied = 无权关机

# Status line under the field: the suspend request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
# The line is clipped, not wrapped, so keep the part before the error short.
lock-power-suspend-failed = 无法进入睡眠：{ $error }

# As above, for the restart request.
lock-power-restart-failed = 无法重新启动：{ $error }

# As above, for the shut down request.
lock-power-shutdown-failed = 无法关机：{ $error }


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
peek-fact-kind = 种类
# Column heading for the file's size on disk. Max ~12 characters.
peek-fact-size = 大小
# Column heading for an image's or a video's pixel dimensions. Max ~12 characters.
peek-fact-dimensions = 尺寸
# Column heading for a video's or an audio track's running time. Max ~12 characters.
peek-fact-duration = 时长
# Column heading for an image's total pixel count, in megapixels. Max ~12 characters.
peek-fact-pixels = 像素
# Column heading for a PDF's page count. Max ~12 characters.
peek-fact-pages = 页数
# Column heading for a PDF's document title, taken from the document itself.
# Max ~12 characters.
peek-fact-title = 标题
# Column heading for a song's performer, from its ID3 tags. Max ~12 characters.
peek-fact-artist = 表演者
# Column heading for a song's album, from its ID3 tags. Max ~12 characters.
peek-fact-album = 专辑
# Column heading for a song's year of release, from its ID3 tags. Max ~12 characters.
peek-fact-year = 年份

# Subtitle of the card for a file that is zero bytes long. Shown under the
# file's name in place of its type.
peek-empty-file = 空文件
# Subtitle for an image with too many pixels to decode safely. Its real
# dimensions are still listed below it.
peek-image-too-large = 过大，无法预览
# The value beside "Pixels" on that card. $count is a whole number of
# megapixels.
peek-megapixels = { $count } 百万像素
# Subtitle for a PDF when no page rasteriser is installed. $packages is a
# comma-separated list of package names — pdftoppm's package and so on — and
# is not translated. Wraps to two lines if it has to.
peek-pdf-install-rasteriser = 安装其中之一即可看到页面：{ $packages }
# Which page of a PDF the panel is showing, in the corner of its title strip.
# $page and $pages are whole numbers. Very little room — keep it to a few
# characters, and drop the word for "page" if the language can.
peek-page-of = { $page } / { $pages }


## Preview — chat

# The chat field beside a file in Preview, before anything is typed.
# $name is the file's name.
preview-chat-placeholder = 询问关于 { $name }
# Shown in the empty chat beside a file, until something is asked.
preview-chat-empty = 向代理询问此文件，或让它修改文件。
# Over the chat field in Preview, when marks drawn on the file will go with
# the next message. $marks lists their numbers ("1, 2"); $count is how many.
preview-chat-marks = { $count ->
   *[other] 标记 { $marks } 会随消息一起发送
}


## Peek — listings
##
## A folder or an archive is previewed as a list of what is inside, with one
## summary line under it.

# Summary line for a folder with nothing in it.
peek-empty-folder = 空文件夹
# Summary line for a folder or archive: how many entries it holds. Hidden
# entries are counted.
peek-item-count =
    { $count ->
       *[other] { $count } 个项目
    }
# Summary line for an archive, joining the entry count to the archive's own
# size on disk. $items is peek-item-count, $size is a formatted byte
# count. The dash is an em dash.
peek-archive-summary = { $items } —— { $size }


## Peek — nothing to show
##
## Each of these fills the card in place of a preview, so a person reads it
## instead of seeing the file. They state what happened and stop. Lower case,
## no full stop: they are shown as a sentence fragment.
##
## $error is an operating-system message, which arrives in whatever language
## the system libraries produce and is usually English. Keep it at the end.

# The file is a pipe, socket or device — opening it could block forever.
peek-error-not-previewable = 这不是可以预览的文件
# The file's metadata could not be read.
peek-error-stat-file = 无法读取文件信息：{ $error }
# The file's bytes could not be read. Also used by the text previewer.
peek-error-read-file = 无法读取文件：{ $error }
# The file cannot be rewound, so it cannot be identified and then read.
peek-error-not-seekable = 该文件不支持定位
# The worker refused to parse the file because it could not confine itself
# first. Parsing an untrusted file uncontained is not something Otto does.
peek-error-sandbox = 无法将预览程序放入沙盒：{ $error }

# Image previewer.
peek-error-read-image = 无法读取图像：{ $error }
# The bytes are an image format this build has no decoder for.
peek-error-image-unsupported = 此版本无法解码的图像
peek-error-image-no-size = 图像没有报告尺寸
peek-error-image-decode = 图像没有解码成功：{ $error }
peek-error-image-readback = 无法回读解码后的图像

# SVG previewer. "the drawing" means the SVG, as distinct from a photograph.
peek-error-read-drawing = 无法读取图形：{ $error }
peek-error-drawing-parse = 无法解析该图形
peek-error-drawing-surface = 没有可供绘制的表面
peek-error-drawing-readback = 无法回读该图形

# Text previewer: the bytes are not text in UTF-8 or in Latin-1.
peek-error-not-text = 此文件不是 Otto 能读取的任何编码的文本

# PDF previewer.
peek-error-read-document = 无法读取文稿：{ $error }
peek-error-page-readback = 无法读取渲染后的页面

# Folder listing.
peek-error-read-folder = 无法读取文件夹

## The worker process itself failed. "the previewer" is the separate program
## that parses the file; a person never sees it by name anywhere else, so
## describing it as "the previewer" rather than naming it is deliberate.

peek-error-previewer-missing = 找不到预览程序：{ $error }
peek-error-previewer-start = 无法启动预览程序：{ $error }
peek-error-previewer-no-output = 预览程序没有产生输出
peek-error-previewer-unreadable = 预览程序产生了无法读取的内容
peek-error-previewer-failed = 预览程序出错：{ $error }
# The worker was still going after the deadline and was killed.
peek-error-timeout = 此文件预览耗时过长

## Islands
##
## The dynamic island: the small dark bubble at the top of the screen that
## grows into a notification card, and the permission dialogs the portal
## raises through it. Space is very tight — a card is about 320 px wide and
## 64 px tall, drawn at 9–13 px.


## Islands — notification card

islands-music-elsewhere = 正在其他设备上播放
islands-dictation = 正在聆听…
islands-dictation-sending = 正在发送…
islands-dictation-needs-model = 听写需要一个模型
islands-dictation-needs-model-body = 点击以在设置中下载

# The button that dismisses a notification card. Drawn inside a fixed 40 px
# column at 9 px, so it must fit in roughly 7 characters — a shorter word is
# better than a truer one here.
islands-close = 关闭

# Age of a notification, shown at the bottom right of its card. Under a
# minute old.
islands-elapsed-just-now = 刚刚
# Age of a notification between one minute and an hour old. $count is whole
# minutes. English abbreviates hard ("5m ago") because there is no room for
# more; keep it to about 7 characters.
islands-elapsed-minutes = { $count } 分钟前
# Age of a notification an hour or more old. $count is whole hours. Same
# width constraint as above.
islands-elapsed-hours = { $count } 小时前


## Islands — permission dialogs
##
## Default button labels for a dialog raised by the desktop portal — screen
## sharing, file access. An application may supply its own labels instead, in
## which case these are not used. Buttons are side by side and narrow: one
## word each.

# Grants the request outright, when the dialog asks nothing else.
islands-dialog-allow = 允许
# Grants the request when the dialog also asks the person to choose something
# — which screen to share, for instance — so it carries them onward rather
# than simply consenting.
islands-dialog-continue = 继续
# Refuses the request.
islands-dialog-deny = 拒绝


## Islands — agents' questions
##
## An agent (Claude, say) asking the person something: one question a page,
## with the options as rows beneath it. The dialog owns these words, not the
## agent — only the question and its options come from the agent itself.
## Buttons sit side by side and narrow: one word each.

# Sends the answers back to the agent, on the last (or only) question.
islands-dialog-answer = 回答
# Leaves every question unanswered and lets the agent carry on without them.
islands-dialog-skip = 跳过
# Goes on to the next question, keeping what has been picked so far. Shown in
# the place of "Answer" until the last question.
islands-dialog-next = 下一步
# Goes back to the question before. A small button at the top-left corner; the
# chevron pointing back is drawn, so the word alone belongs here.
islands-dialog-back = 上一步
# Which question of how many this is: a caption on its own line between the
# options and the buttons, shown whenever there is more than one question.
islands-dialog-page = { $current } / { $total }
# Under a question that takes any number of answers, where the rows are
# toggles rather than a single choice. No full stop: it is a hint, not a
# sentence of instructions.
islands-dialog-multi-hint = 可多选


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
a11y-app-running = 正在运行
a11y-app-not-running = 未在运行
# The panel that appears while the switch-application keys are held.
a11y-app-switcher = 应用程序切换器
# The list of open windows shown by the overview.
a11y-windows = 窗口
# The strip of workspaces shown by the overview.
a11y-workspaces = 桌面
# A window that reports no title of its own.
a11y-untitled-window = 无标题窗口
# The bar across the top of the screen.
a11y-menu-bar = 菜单栏
# The right-hand end of the bar, holding the clock and the tray icons.
a11y-status = 状态
# A tray icon whose application gave it no name of its own. $number
# counts from 1, left to right.
a11y-tray-item = 托盘项目 { $number }
# The stack of notification islands.
a11y-notifications = 通知
# The sidebar of Settings, listing its panes.
a11y-categories = 类别
a11y-search-settings = 搜索设置
# The launcher's list of matches for what has been typed.
a11y-results = 结果
# Names the Settings pane when no pane is selected.
a11y-settings = 设置
# Quick Look's contents, when it is showing something with no pages.
a11y-preview = 预览
a11y-preview-page = 预览，第 { $page } 页，共 { $pages } 页
a11y-preview-pages = 预览，共 { $pages } 页
# Said of a preview that shows only the beginning of a long file.
a11y-preview-shortened = 预览，已截短

## The Photos view

files-view-photos = 照片
files-photos-day = { $month }{ $day }日 { $weekday }
files-photos-day-year = { $year }年{ $month }{ $day }日 { $weekday }
files-photos-undated = 无日期
files-photos-other = 其他文件
files-photos-summary = { $images }，{ $folders }
files-photos-images =
    { $count ->
       *[other] { $count } 张图片
    }
files-photos-folders =
    { $count ->
       *[other] { $count } 个文件夹
    }

files-weekday-sun = 星期日
files-weekday-mon = 星期一
files-weekday-tue = 星期二
files-weekday-wed = 星期三
files-weekday-thu = 星期四
files-weekday-fri = 星期五
files-weekday-sat = 星期六

files-month-long-jan = 1月
files-month-long-feb = 2月
files-month-long-mar = 3月
files-month-long-apr = 4月
files-month-long-may = 5月
files-month-long-jun = 6月
files-month-long-jul = 7月
files-month-long-aug = 8月
files-month-long-sep = 9月
files-month-long-oct = 10月
files-month-long-nov = 11月
files-month-long-dec = 12月
files-photos-month = { $year }年{ $month }
files-photos-folders-title = 文件夹
files-photos-group-day = 按天分组
files-photos-group-month = 按月分组
files-photos-group-none = 不分组
files-photos-info-kind = { $format } 图像
files-photos-info-copied = 已拷贝
files-photos-info-dimensions = 尺寸
files-photos-info-modified = 修改时间
files-photos-info-taken = 拍摄时间
files-photos-info-where = 位置
files-photos-info-camera = 相机
files-photos-info-lens = 镜头
files-photos-info-exposure = 曝光
files-photos-info-location = 拍摄地点
files-photos-info-many =
    { $count ->
       *[other] { $count } 项
    }


## otto-authorize — the panel that asks for the password before a sensitive setting changes.
## The reason line is composed by Otto from the setting and the value asked for; { $value } is the program or options, quoted.

authorize-cancel = 取消
authorize-error-failed = 认证失败
authorize-path-in = { $name }（位于 { $dir }）
polkit-unknown-program = 未知程序

## Settings › Privacy: what apps were allowed, read from xdg-permission-store.

settings-pane-notifications = 通知
notifications-do-not-disturb = 勿扰模式
notifications-do-not-disturb-detail = 新通知直接进入堆叠，不会弹出，紧急通知除外
notifications-show-in-top-bar = 在顶栏显示
notifications-show-in-top-bar-detail = 一个铃铛，带有开关勿扰模式的菜单
notifications-group-apps = 应用
notifications-apps-none = 还没有应用发送过通知
notifications-delivery-banners = 横幅
notifications-delivery-stack-only = 仅堆叠
notifications-delivery-off = 关闭

privacy-applies-to-unsandboxed = 适用于所有沙盒外的应用
privacy-app-unsandboxed = 沙盒外的应用
privacy-decision-allow = 允许
privacy-decision-ask = 询问
privacy-decision-deny = 不允许
privacy-forget = 忘记
privacy-group-screen = 屏幕共享
privacy-reading = 正在读取…
privacy-remembered-by = 由 { $desktop } 记住
privacy-remote-desktop = 控制鼠标和键盘并查看屏幕
privacy-reset = 重置
privacy-screencast = 录制你的屏幕
privacy-screencast-monitor = 录制屏幕 { $screen }
privacy-screencast-window = 录制一个窗口
privacy-screen-none = 没有应用被记住可以共享你的屏幕
privacy-screenshot = 截屏
privacy-screenshot-allowed = 无需询问即可截屏
privacy-screenshot-denied = 不允许截屏
privacy-store-unavailable = 无法读取应用获得的许可
privacy-store-unavailable-detail = 权限存储（xdg-desktop-portal 中的 xdg-permission-store）不可用
settings-pane-privacy = 隐私

screencast-picker-remember = 为 { $app } 记住

## Users pane

settings-pane-account = 用户
settings-account-picture = 头像
settings-account-picture-detail = 显示在登录和锁屏界面上
settings-account-choose-picture = 选择头像
settings-account-picture-unreadable = 该文件不是 Otto 能读取的图像
settings-account-full-name = 全名
settings-account-name = 账户名
settings-account-type = 账户类型
settings-account-type-administrator = 管理员
settings-account-type-standard = 标准
settings-account-no-accountsservice = 无法在此更改：AccountsService 未运行
settings-account-not-permitted = 系统不允许此更改
settings-group-password = 密码
settings-account-current-password = 当前密码
settings-account-new-password = 新密码
settings-account-confirm-password = 确认新密码
settings-account-change-password = 更改密码
settings-account-change-password-ellipsis = 更改密码…
settings-account-password-detail = 用于登录、解锁屏幕和批准更改
settings-account-password-changing = 正在更改密码…
settings-account-password-changed = 密码已更改
settings-account-password-missing = 请输入当前密码和新密码
settings-account-password-mismatch = 两次输入的新密码不一致
settings-account-password-same = 新密码与当前密码相同
settings-account-password-wrong-current = 当前密码错误
settings-account-password-failed = 无法更改密码
settings-account-reset-password-ellipsis = 重置密码…
settings-account-reset-detail = 为此账户设置新密码
settings-account-working = 正在等待系统…
settings-users-you = { $kind } · 你
settings-users-reset-title = 重置 { $name } 的密码
settings-users-reset-action = 重置密码
settings-users-add-title = 添加用户
settings-users-add-action = 添加用户
settings-users-delete-title = 删除 { $name }？
settings-users-delete-body = 该用户将无法再登录。其个人文件夹会保留。
settings-users-delete-action = 删除用户
settings-users-invalid-name = 账户名须以小写字母开头，且只能包含 a–z、0–9、- 和 _
settings-users-name-taken = 已存在同名账户
settings-users-password-missing = 请为该账户输入密码

## 设置 › 听写

settings-pane-dictation = 听写
settings-dictation-intro = 语音在本机识别后输入到文本框中。在启动器中按 Ctrl+D 听写，在其他应用中按 Ctrl+Alt+M。没有聚焦的文本框时，内容会发送给 Ask。
settings-dictation-model = 模型
settings-dictation-model-missing = { $name } 尚未下载（{ $size }）。下载后即可开始听写。
settings-dictation-models = 模型
settings-dictation-models-checking = 正在检查…
settings-dictation-models-unavailable = 语音服务 otto-stt 未安装或未能启动。
settings-dictation-download = 下载
settings-dictation-cancel = 取消
settings-dictation-use = 使用
settings-dictation-remove = 移除
settings-dictation-show = 显示
settings-dictation-hide = 隐藏
settings-dictation-more-models = 另外 { $count } 个模型
settings-dictation-fewer-models = 收起模型
settings-dictation-more-models-detail = 适用于其他语言，或更大更准确的模型。
settings-dictation-in-use = 使用中
settings-dictation-downloading = 正在下载… { $done } / { $total }
settings-dictation-download-failed = 下载未完成：{ $error }
settings-dictation-language = 语言
settings-dictation-language-auto = 自动
settings-dictation-language-detail = 所说的语言。支持多种语言的模型在“自动”下会自行识别。
settings-dictation-sounds = 声音
settings-dictation-sounds-detail = 麦克风打开时和关闭时各播放一个提示音
settings-dictation-caps-lock = 用大写锁定键听写
settings-dictation-caps-lock-detail = 大写锁定键用来开始和停止听写，不再锁定大写。听写收音时，它的指示灯亮起
settings-dictation-caps-lock-remapped = 你的键盘选项已为大写锁定键指定了其他用途，将保持不变
settings-dictation-autostart = 登录时启动听写
settings-dictation-autostart-detail = 像顶栏一样随会话启动 otto-dictate，下次登录时生效

## Studio — menus and the keyboard shortcuts sheet

studio-menu-file = 文件
studio-menu-edit = 编辑
studio-menu-marks = 标记
studio-menu-view = 显示
studio-menu-help = 帮助
studio-close = 关闭窗口
studio-undo = 撤销
studio-redo = 重做
studio-copy = 拷贝
studio-select-all = 全选
studio-pen = 指给智能体看
studio-show-marks = 显示标记
studio-delete-mark = 删除最后一个标记
studio-zoom-in = 放大
studio-zoom-out = 缩小
studio-zoom-fit = 缩放至窗口大小
studio-previous-page = 上一页
studio-next-page = 下一页
studio-sidebar = 显示页面
studio-chat = 显示聊天
studio-shortcuts = 键盘快捷键
studio-sheet-document = 文档
studio-sheet-chat = 聊天
studio-sheet-scroll = 滚动
studio-sheet-page = 下一屏
studio-sheet-ends = 开头和结尾
studio-sheet-zoom-pointer = 在指针处缩放
studio-sheet-stop = 放下画笔
studio-sheet-send = 发送
studio-sheet-dictate = 听写
studio-sheet-stop-agent = 停止代理
studio-sheet-to-document = 返回文档
studio-sheet-cmd = Cmd 在任何 Ctrl 可用的地方都可用
# Toggle: the strip of tools that fill in and mark up a PDF, written into
# the file itself.
studio-markup = 标记工具
# Writes a PDF's form and markup changes over the file.
studio-save = 存储
# Saves the PDF under another name or in another folder, and carries on with that file.
studio-save-as = 存储为…
# The save dialog's title.
studio-save-as-title = 存储副本
studio-open-title = 在 Studio 中打开
studio-open-filter-all = 图片和文档
studio-open-filter-pictures = 图片
studio-pick-hint = 选择要打开的文件
# The line under the file's name in the header: how many pages it has.
studio-subtitle-pages = { $count } 页
# The same line, while the file holds changes not yet saved.
studio-subtitle-edited = 已编辑
# Asked when a window with unsaved changes is closed. $name is the file's name.
studio-close-title = 要存储对“{ $name }”的更改吗？
studio-close-body = 如果不存储，你的更改将会丢失。
studio-close-discard = 不存储
studio-close-cancel = 取消
# Asked when saving would replace changes made to the file by another app
# since it was opened. $name is the file's name.
studio-changed-title = “{ $name }”已在磁盘上更改
studio-changed-body = 存储会替换在别处所做的更改。
# Saves over the file anyway, replacing the changes made elsewhere.
studio-changed-overwrite = 仍然存储
# Shown when a PDF's changes couldn't be written; the reason follows on its
# own line. $name is the file's name.
studio-save-failed-title = 无法存储“{ $name }”
studio-save-failed-body = 将副本存储到别处以保留你的更改。
# Deletes the highlight, drawing, text or signature selected on the page.
studio-delete-selection = 删除所选内容
studio-sheet-next-field = 下一个表单字段
# The card a signature is drawn on, once, before it is placed on a PDF.
studio-signature-title = 绘制签名
studio-signature-hint = 在线上方签名
studio-signature-clear = 清除
studio-signature-cancel = 取消
studio-signature-done = 完成
studio-menu-markup = 标记
studio-markup-select = 选择
studio-markup-highlight = 高亮
studio-markup-underline = 下划线
studio-markup-strike-out = 删除线
studio-markup-draw = 绘制
studio-markup-text = 文本
studio-markup-signature = 签名
studio-new-signature = 绘制新签名…
studio-signature-from-photo = 拍照…
studio-manage-signatures = 管理签名…
studio-signature-row = 签名 { $number }
studio-photo-title = 从照片获取签名
studio-photo-hint = 在白纸上签名，然后对着摄像头。
studio-photo-asking = 正在请求使用摄像头…
studio-photo-starting = 正在启动摄像头…
studio-photo-no-camera = 未找到摄像头
studio-photo-refused = Studio 无权使用摄像头
studio-photo-failed = 摄像头已停止工作
studio-photo-picture-failed = 无法打开该图片
studio-photo-result-empty = 你的签名会显示在这里
studio-photo-contrast = 对比度
studio-photo-choose = 选择图片…
studio-photo-use = 使用
studio-photo-open-title = 选择签名图片
studio-manage-title = 你的签名
studio-manage-empty = 还没有签名
studio-manage-delete = 删除

## Network: the top bar's indicator, its password dialog, and the Settings pane

settings-pane-network = 网络
settings-network-reading = 正在读取网络…
settings-network-unavailable = NetworkManager 未运行
settings-network-unavailable-detail = Otto 通过 NetworkManager 显示和更改网络。请启动它，或使用你的网络服务自带的工具。
settings-network-wifi = Wi-Fi
settings-network-wifi-hard-blocked = 已被电脑上的无线开关关闭
settings-network-wifi-soft-blocked = 已被飞行模式关闭。打开 Wi-Fi 即可解除。
settings-network-current = 网络
settings-network-not-connected = 未连接
settings-show-network = 在顶部栏显示网络状态
settings-show-sound = 在顶部栏显示声音
settings-group-network-status = 状态
settings-group-network-known = 已知网络
settings-network-kind-wifi = Wi-Fi
settings-network-kind-ethernet = 以太网
settings-network-kind-vpn = VPN
settings-network-state-connected = 已连接
settings-network-state-connecting = 正在连接…
settings-network-state-disconnecting = 正在断开…
settings-network-state-disconnected = 未连接
settings-network-state-unplugged = 网线未插入
settings-network-state-off = 关闭
settings-network-state-failed = 未能连接
settings-network-ipv4 = IPv4 地址
settings-network-router = 路由器
settings-network-dns = DNS 服务器
settings-network-ipv6 = IPv6 地址
settings-network-hardware-address = 硬件地址
settings-network-limited = 已连接，但无法访问互联网。浏览器中可能有登录页面在等待。
settings-network-known-none = 没有已存储的网络
settings-network-known-detail = 自动加入
settings-network-known-in-use = 使用中 · 自动加入
settings-network-forget = 忘记
settings-group-network-connection = 连接
settings-network-signal = 信号
settings-network-signal-weak = 弱
settings-network-signal-fair = 一般
settings-network-signal-good = 良好
settings-network-signal-excellent = 极佳
settings-network-band = 频段
settings-network-band-value = { $band }，信道 { $channel }
settings-network-link-rate = 连接速率
settings-network-security = 安全性
settings-network-security-open = 无
settings-network-security-wpa2 = WPA2 个人级
settings-network-security-wpa3 = WPA3 个人级
settings-network-security-enterprise = WPA 企业级
settings-network-bssid = 接入点
settings-group-network-tcpip = TCP/IP — { $name }
settings-group-network-options = 选项 — { $name }
settings-network-mac-wifi = 私有 Wi-Fi 地址
settings-network-mac-wired = 私有地址
settings-network-mac-off = 关闭
settings-network-mac-stable = 此网络固定
settings-network-mac-random = 定期更换
settings-network-mac-unset = 默认
settings-network-mac-preserve = 保持设备原样
settings-network-mac-detail = 下次连接时生效
settings-network-metered = 按流量计费的连接
settings-network-metered-detail = 会检查此项的应用将暂缓大型下载
settings-network-metered-auto = 自动
settings-network-metered-on = 开
settings-network-metered-off = 关
settings-network-metered-now = 按流量计费
settings-network-metered-yes = 是
settings-network-metered-guessed = 是 (推测)
settings-network-password = 密码
settings-network-password-show = 显示…
settings-network-password-detail = 查看，或用二维码分享
settings-network-password-reading = 正在读取密码…
settings-network-password-not-stored = 此网络未保存密码，因此无法显示
settings-network-password-enterprise = 此网络使用账户登录，没有可分享的密码
settings-network-password-denied = 无权读取此网络的密码
settings-network-share-body = 用手机相机对准二维码即可加入此网络。
settings-network-share-open = 此网络没有密码。用手机相机对准二维码即可加入。
settings-network-share-too-long = 名称和密码太长，无法放入二维码。
settings-network-share-done = 完成
settings-network-settings-for = 设置对象
settings-network-configure-ipv4 = 配置 IPv4
settings-network-configure-ipv6 = 配置 IPv6
settings-network-method-dhcp = 自动（DHCP）
settings-network-method-auto = 自动
settings-network-method-dhcp-only = 自动，仅 DHCP
settings-network-method-manual = 手动
settings-network-method-link-local = 仅本地链接
settings-network-method-shared = 共享此连接
settings-network-method-off = 关闭
settings-network-router-v6 = IPv6 路由器
settings-network-address-detail-v4 = 带前缀，例如 192.168.1.20/24
settings-network-address-detail-v6 = 带前缀，例如 fd00::20/64
settings-group-network-dns = DNS
settings-network-dns-auto = 自动 DNS
settings-network-dns-auto-detail = 同时询问网络提供的服务器
settings-network-dns-detail = 优先询问。多个用逗号分隔。
settings-network-dns-search = 搜索域
settings-network-dns-search-detail = 添加到不含点的名称。~域名仅用于路由。
settings-network-dns-in-use = 正在使用的服务器
settings-network-changes = 更改
settings-network-revert = 复原
settings-network-apply = 应用
settings-network-unsaved = 尚未应用
settings-network-applying = 正在应用…
settings-network-apply-failed = NetworkManager 拒绝了更改：{ $reason }
settings-network-error-no-address = { $family } 设为“手动”，但没有地址。
settings-network-error-bad-address = { $family }：“{ $value }”不是带前缀的地址。
settings-network-error-bad-router = { $family }：“{ $value }”不是路由器地址。
settings-network-error-address-v4 = 有一个 IPv4 地址尚未填完。
settings-network-error-address-v6 = 有一个 IPv6 地址尚未填完。
settings-network-error-bad-dns = “{ $value }”不是 DNS 服务器地址。
settings-network-error-bad-domain = “{ $value }”不是域名。
settings-network-ethernet-no-profile = 尚未存储有线连接。插入网线后，NetworkManager 会创建一个。
settings-group-network-vpn = VPN
settings-network-vpn-none = 没有 VPN 连接
settings-network-vpn-add = 添加 VPN
settings-network-vpn-add-detail = WireGuard 的 .conf 或 OpenVPN 的 .ovpn 文件
settings-network-vpn-import = 导入…
settings-network-vpn-import-title = 导入 VPN
settings-network-vpn-import-filter = VPN 配置
settings-network-vpn-import-unknown = 只能导入 WireGuard 的 .conf 和 OpenVPN 的 .ovpn 文件
settings-network-vpn-import-failed = 未导入：{ $reason }
settings-network-vpn-import-no-nmcli = 未导入：未安装 nmcli
bar-network-wifi = Wi-Fi
bar-network-wifi-hard-blocked = Wi-Fi — 已被无线开关关闭
bar-network-wifi-soft-blocked = 已被飞行模式关闭
bar-network-connecting = { $name } — 正在连接…
bar-network-secured = 已加密
bar-network-joining = 正在连接…
bar-network-join-failed = 无法加入
bar-network-none-found = 未找到网络
bar-network-other = 其他网络
bar-network-ethernet-connected = 以太网 — 已连接
bar-network-ethernet-connecting = 以太网 — 正在连接…
bar-network-ethernet-unplugged = 以太网 — 网线未插入
bar-network-ethernet-disconnected = 以太网 — 未连接
bar-network-disconnect = 断开与“{ $name }”的连接
bar-network-settings = 网络设置…
bar-network-join-other = 加入其他网络…
bar-network-ethernet-connected-speed = 以太网 — 已连接，{ $speed }
bar-network-channel = 信道 { $channel }

## Top bar — sound
##
## The speaker in the top bar and the menu under it.

# Captions over the menu's groups: where sound plays, where it is recorded
# from, and the apps playing.
bar-sound-output = 输出
bar-sound-input = 输入
bar-sound-apps = 应用
# Screen-reader names of the sliders. $app is an app's name, e.g. Firefox.
bar-sound-output-volume = 输出音量
bar-sound-input-volume = 输入音量
bar-sound-app-volume = { $app } 音量
# Screen-reader names of the round mute buttons beside the sliders.
bar-sound-mute-output = 将输出静音
bar-sound-mute-input = 将输入静音
bar-sound-mute-app = 将 { $app } 静音
bar-sound-app-output-default = 默认
bar-sound-app-follow-default = 跟随默认设备
bar-sound-app-output = { $app } 的输出
# Beside each output and input, in the shortcut column: what kind of device
# it is. Virtual is one made in software, such as a mix or an effect.
bar-sound-kind-bluetooth = 蓝牙
bar-sound-kind-usb = USB
bar-sound-kind-hdmi = HDMI
bar-sound-kind-virtual = 虚拟
bar-sound-kind-built-in = 内置
bar-sound-kind-airplay = AirPlay
# The menu's last row, which opens the Mixer app.
bar-sound-open-mixer = 打开混音器…
bar-sound-recording = 正在录音
bar-sound-recording-stop-dictation = 停止听写
bar-sound-recording-dictation-settings = 听写设置…
# What a screen reader calls the indicator. $percent is a whole number and
# $device the output's name.
bar-sound-label = 声音，{ $percent }%，{ $device }
bar-sound-label-muted = 声音已静音，{ $device }
bar-sound-label-none = 声音，无输出
bar-sound-label-recording = 正在使用麦克风：{ $apps }
bar-join-title = 加入“{ $name }”
bar-join-body = 输入此 Wi-Fi 网络的密码。
bar-join-body-wep = 输入此 Wi-Fi 网络的 WEP 密钥。
bar-join-body-retry = 密码未被接受。请再次输入。
bar-join-hidden-title = 加入隐藏网络
bar-join-hidden-body = 输入网络名称及其安全类型。
bar-join-name = 网络名称
bar-join-password = 密码
bar-join-show-password = 显示密码
bar-join-security-none = 无
bar-join-cancel = 取消
bar-join-join = 加入
bar-network-label-disconnected = 网络：未连接
bar-network-label-off = 网络：Wi-Fi 已关闭
bar-network-label-hard-blocked = 网络：Wi-Fi 已被无线开关关闭
bar-network-label-connecting = 网络：正在连接
bar-network-label-wired = 网络：有线，已连接
bar-network-label-wifi = Wi-Fi：已连接到 { $name }，信号{ $signal }
bar-network-label-limited = { $state }，无互联网
bar-network-signal-weak = 弱
bar-network-signal-fair = 一般
bar-network-signal-good = 良好
bar-network-signal-excellent = 极佳
schema-topbar-show-network-label = 显示网络状态
schema-topbar-show-network-description = 顶部栏中的 Wi-Fi 和有线网络指示器，附带用于加入网络的菜单。在运行 NetworkManager 的系统上显示。
schema-topbar-show-sound-label = 显示声音
schema-topbar-show-sound-description = 顶部栏中的扬声器，附带用于调节音量、输出和输入以及正在播放的应用的菜单。在运行 PipeWire 的系统上显示。
schema-topbar-show-notifications-label = 显示通知
schema-topbar-show-notifications-description = 顶栏中的铃铛，带有勿扰模式和通知设置的菜单。
schema-notifications-do-not-disturb-label = 勿扰模式
schema-notifications-do-not-disturb-description = 新通知直接进入堆叠，不会弹出，紧急通知除外。

## otto-mixer: the PipeWire graph as a patchbay (Graph), and the sound
## server's rate and buffer size (Engine). A card is about 220 px wide; the
## toolbar and the banner share one line with their buttons.

audio-title = 混音器
audio-window-title = Otto 混音器 —— { $pane }
audio-pane-graph = 连接图
audio-pane-engine = 引擎
audio-no-server-title = 声音服务器未运行
audio-no-server-body = PipeWire 启动后，混音器会立即连接。
audio-no-server-start = 启动 PipeWire
audio-graph-empty = 在这些过滤条件下没有可显示的内容
audio-filter-audio = 音频
audio-filter-midi = MIDI
audio-filter-video = 视频
# Zooms the canvas so every card is in view.
audio-fit = 适合
# The toolbar's key to the wires: solid ones are kept by the audio service.
audio-legend-saved = 已存储
audio-legend-unsaved = 未存储
# Headings over the canvas's default columns.
audio-column-sources = 来源
audio-column-between = 效果和虚拟设备
audio-column-destinations = 目标
audio-column-midi-video = MIDI 和视频
# The title bar's readout of the engine, e.g. "48 kHz · 256 · 5.3 ms".
audio-readout = { $rate } · { $frames } · { $ms } ms
# Saves every link on the canvas so the audio service puts them back.
audio-save-routing = 存储路由
# On the selected wire.
audio-save-link = 存储连接
audio-forget-link = 忘记
audio-remove-link = 移除
audio-service-down = 音频服务关闭时，已存储的连接不会保留。
audio-service-start = 启动服务
# The sidebar's foot: whether the audio service is keeping saved links.
audio-service-on = 音频服务正在运行
audio-service-off = 音频服务已关闭
# What a card stands for, under its name.
audio-role-playing = 播放声音
audio-role-recording = 录音
audio-role-output-device = 输出设备
audio-role-input-device = 输入设备
audio-role-virtual-output = 虚拟输出
audio-role-virtual-input = 虚拟输入
audio-role-airplay = AirPlay 扬声器
audio-role-duplex = 输入和输出
audio-role-midi = MIDI
audio-role-video = 视频
audio-role-other = 其他
# A folded row with more channels than fit, e.g. "8 channels".
audio-channels = { $count } 个声道
# A sink's monitor ports folded into one row, e.g. "Monitor FL FR".
audio-monitor = 监听 { $channels }
audio-state-running = 运行中
audio-state-idle = 空闲
audio-state-suspended = 已挂起
audio-state-error = 错误
audio-state-creating = 正在启动
audio-detail-app = 应用
audio-detail-class = 媒体类别
audio-detail-state = 状态
# How saved links name this node across plugs and restarts.
audio-detail-identity = 存储为
# Over the details panel's name.
audio-detail-selected = 已选中
audio-detail-format = 格式
audio-detail-latency = 延迟
audio-detail-delay = 滞后
# A channel count in the format, e.g. "F32 · 48 kHz · 2 ch".
audio-detail-channels = { $count } 声道
audio-detail-links = 连接
audio-detail-no-links = 没有连接
# A connection the audio service keeps.
audio-detail-saved = 已存储
# Saves one connection, from the details panel.
audio-save = 存储
# Connections past the ones listed, e.g. "3 more".
audio-detail-more-links = 还有 { $count } 个
# The node's raw PipeWire properties, folded away, e.g. "Properties (42)".
audio-detail-properties-count = 属性（{ $count }）
audio-engine-title = 引擎
audio-engine-rate = 采样率
audio-engine-rate-auto = { $rate }，由引擎选择
audio-engine-rate-forced = { $rate }，在此设定
# Lets the engine pick the value itself.
audio-engine-auto = 自动
# A sample rate, e.g. "48 kHz" or "44.1 kHz".
audio-khz = { $value } kHz
audio-engine-quantum = 缓冲区大小
# Under the buffer tiles, e.g. "Default 1024, from 32 to 2048 frames".
audio-engine-quantum-range-short = 默认 { $default }，范围 { $min } 至 { $max } 帧
audio-engine-intro = 声音服务器运行的频率，以及每次处理的声音量。
audio-engine-latency-now = 当前延迟
# e.g. "256 frames at 48000 Hz"
audio-engine-frames-at = { $rate } Hz 下 { $frames } 帧
# A value forced in this app rather than left to the engine.
audio-engine-set-here = 在此设定
audio-engine-rate-note = 其他采样率的音频流会被重新采样。
# Milliseconds, alone after a large number, and with one.
audio-ms = ms
audio-ms-value = { $ms } ms
# A rate in a tight control, e.g. "48k" or "44.1k".
audio-khz-short = { $value }k
audio-engine-reset = 重置
audio-engine-note = 更改立即生效。声音服务器重启时，音频服务会恢复这些设置。
audio-pane-devices = 设备
audio-devices-title = 设备
audio-devices-intro = 更改立即生效，声音服务器会记住它们。
audio-devices-empty = 没有声音设备
# Row labels on a device's card.
audio-devices-profile = 配置
audio-devices-codec = 编解码器
audio-devices-output-port = 输出端口
audio-devices-input-port = 输入端口
# Where the device's volume is set: on its own hardware mixer, or in software.
audio-devices-volume = 音量控制
audio-devices-volume-hardware = 硬件
audio-devices-volume-software = 软件
# When output and input differ, e.g. "Output: Hardware · Input: Software".
audio-devices-volume-output = 输出：{ $control }
audio-devices-volume-input = 输入：{ $control }
# A port with nothing plugged in, e.g. "Headphones (unplugged)".
audio-devices-unplugged = { $port }（未插入）
# Under a Bluetooth device's codecs.
audio-devices-codec-note = 切换编解码器会让声音短暂中断。
# Beside a device's name: the channels it records and plays now, e.g. "2 in · 2 out".
audio-devices-inputs = 输入 { $count }
audio-devices-outputs = 输出 { $count }
# Beside a device's name when its profile is Off.
audio-devices-off = 关闭
# What a device is, under its name.
audio-devices-kind-bluetooth = 蓝牙设备
audio-devices-kind-bluetooth-headphones = 蓝牙耳机
audio-devices-kind-bluetooth-headset = 蓝牙耳麦
audio-devices-kind-bluetooth-speaker = 蓝牙扬声器
audio-devices-kind-usb = USB 音频
audio-devices-kind-built-in = 内置音频
audio-devices-kind-other = 声卡

# The AirPlay speakers card under the device cards: a switch that has the
# audio service look for AirPlay speakers on the network.
audio-airplay-title = AirPlay 扬声器
audio-airplay-intro = 在网络中的 AirPlay 扬声器和接收器上播放。
audio-airplay-service-down = AirPlay 扬声器只在音频服务运行时显示。
# { $package } is a package name, such as pipewire-zeroconf.
audio-airplay-missing-module = AirPlay 需要 { $package }，但它未安装。
# The command is typed as is; keep it untranslated.
audio-airplay-missing-avahi = AirPlay 需要 Avahi 才能找到扬声器。启用命令：systemctl enable --now avahi-daemon
audio-airplay-searching = 正在网络中查找扬声器…
# Beside a speaker that's playing now; the others say audio-airplay-tag.
audio-airplay-playing = 正在播放
audio-airplay-tag = AirPlay
audio-airplay-delay = AirPlay 扬声器的声音会滞后约 2 秒，因此无法与视频保持同步。
# The value of the Delay fact in the Graph's details panel.
audio-airplay-delay-short = 约 2 秒，经由网络

## otto-mixer — Virtual devices: outputs, inputs and loopbacks the audio
## service makes. The cards are about 260 px wide; the form's labels sit in a
## column of about 78 px.

audio-pane-virtual = 虚拟设备
audio-virtual-title = 虚拟设备
audio-virtual-intro = 音频服务创建的输出、输入和回环。应用看到的它们与其他设备无异。
audio-virtual-service-down = 虚拟设备只在音频服务运行时存在。
audio-virtual-new-heading = 新建虚拟设备
audio-virtual-name = 名称
# Greyed out in the empty name field.
audio-virtual-name-placeholder = 直播混音、通话输入…
audio-virtual-kind = 类型
audio-virtual-channels = 声道
audio-virtual-add = 添加
audio-virtual-kind-output = 输出
audio-virtual-kind-input = 输入
# Plays what reaches its input straight out of its output.
audio-virtual-kind-loopback = 回环
audio-virtual-about-output = 应用像向扬声器一样向它播放。播放的内容从它的监听端口输出，可供其他应用录制。
audio-virtual-about-input = 应用像从麦克风一样从它录音。可在连接图中把任何内容连接到它。
audio-virtual-about-loopback = 把输入直接传到输出。初始时未连接：两端都在连接图中连接。
# Channel layouts. 5.1 and 7.1 are surround layouts; keep the numbers.
audio-virtual-mono = 单声道
audio-virtual-stereo = 立体声
audio-virtual-quad = 四声道
audio-virtual-surround-51 = 5.1
audio-virtual-surround-71 = 7.1
audio-virtual-made-heading = 设备
audio-virtual-none = 还没有虚拟设备
# Under a device's name, e.g. "Output · Stereo".
audio-virtual-card-kind = { $kind } · { $channels }
# The service runs but the device has not appeared yet.
audio-virtual-state-waiting = 正在创建
audio-virtual-state-no-service = 音频服务启动时创建
audio-virtual-rename = 重命名
audio-virtual-remove = 移除
audio-virtual-save-name = 存储
audio-virtual-cancel = 取消
# Example devices the offscreen preview shows when none are saved.
audio-virtual-sample-output = 直播混音
audio-virtual-sample-input = 通话输入
audio-virtual-sample-loopback = 麦克风监听

# The Graph section's view switch, in its toolbar: cards and wires, a grid
# of sources against destinations, or one row per path the sound takes.
audio-view-patchbay = 跳线盘
audio-view-matrix = 矩阵
audio-view-lanes = 泳道
# The matrix's top-left corner: rows are where sound comes from, columns
# where it goes.
audio-matrix-corner = 从 ↓ · 到 →
# Over the Lanes view, which shows links but does not make them.
audio-lanes-note = 每条泳道跟随声音从起点走到终点。连接请在跳线盘或矩阵中进行。
audio-lanes-empty = 在这些过滤条件下没有连接
## otto-mixer — Effects: equalisers, limiters, compressors and noise
## suppression the audio service hosts, each sitting on a device. The list
## beside the editor is about 230 px wide; band cards are about 130 px wide.

audio-pane-effects = 效果
audio-effects-service-down = 效果只在音频服务运行时存在。
# List headings, shown in small capitals.
audio-effects-outputs = 输出效果
audio-effects-inputs = 输入效果
audio-effects-none = 暂无
audio-effects-new = 新建效果
# Under an effect's name in the list, e.g. "Equaliser · Headphones".
audio-effects-caption = { $kind } · { $place }
# The list caption of an effect that is switched off.
audio-effects-caption-off = { $caption } · 关闭
# Where an effect that sits on another effect is, e.g. "after Headphone EQ".
audio-effects-after = 位于 { $name } 之后
audio-effects-kind-equaliser = 均衡器
audio-effects-kind-limiter = 限制器
audio-effects-kind-compressor = 压缩器
audio-effects-kind-noise = 降噪
audio-effects-about-equaliser = 用最多十个频段，或来自 AutoEQ 的耳机配置文件来塑造声音。
audio-effects-about-limiter = 把峰值压在上限之下，声音不会超过你设定的响度。
audio-effects-about-compressor = 平衡响亮与轻柔的段落，让聆听更平稳。
audio-effects-about-noise = 去除人声中的背景噪音。适用于麦克风。
audio-effects-kind-voice = 语音清理
audio-effects-about-voice = 去除扬声器播放的声音，让对方听不到自己的回声；还可按需去除持续噪音、键盘敲击声、低频嗡声并平衡音量。适用于麦克风。
audio-effects-kind-speaker = 扬声器校正
audio-effects-about-speaker = 用脉冲响应文件调校扬声器，就像笔记本厂商自带的扬声器调校。也可以先切除低频。
# A kind whose plugin is missing, in the new effect form. $package is a
# distribution package name; keep it as it is.
audio-effects-missing = 需要 { $package }，但尚未安装
# Over an effect whose plugin is missing.
audio-effects-missing-made = 此效果需要 { $package }，但它尚未安装，因此音频服务无法创建此效果。
audio-effects-new-heading = 新建效果
# Whether the effect is for what plays (output) or what is recorded (input).
audio-effects-side = 用于
audio-effects-side-output = 输出
audio-effects-side-input = 输入
# The device the new effect sits on.
audio-effects-device = 设备
audio-effects-no-device = 无设备
audio-effects-add = 添加效果
audio-effects-cancel = 取消
# Beside the switch that turns the effect on and off.
audio-effects-on = 开启
audio-effects-remove = 移除
audio-effects-import = 导入
# The equaliser's preset pop-up, showing the preset last applied.
audio-effects-preset-custom = 自定义
audio-effects-preset-flat = 平直
audio-effects-preset-import = 导入 AutoEQ 文件…
# A preset imported from an AutoEQ file named after the headphones.
audio-effects-preset-autoeq = { $name } (AutoEQ)
audio-effects-import-title = 导入 AutoEQ 配置文件
# File dialog filters.
audio-effects-import-filter = AutoEQ 配置文件 (ParametricEQ.txt)
audio-effects-import-all = 所有文件
audio-effects-imported = 已导入 { $count } 个频段。
audio-effects-imported-skipped = 已导入 { $count } 个频段；{ $skipped } 个滤波器未导入。
audio-effects-import-failed = 该文件不是 AutoEQ ParametricEQ 配置文件。
audio-effects-import-unreadable = 无法读取该文件。
# The first step of the chain line when nothing plays through the effect.
audio-effects-chain-no-apps = 无应用
# Heading of the frequency response curve, in small capitals.
audio-effects-response = 频率响应
# The gain applied before the bands.
audio-effects-preamp = 前级放大
audio-effects-band = 频段 { $number }
audio-effects-band-low-shelf = 低架
audio-effects-band-peak = 峰值
audio-effects-band-high-shelf = 高架
audio-effects-band-low-pass = 低通
audio-effects-band-high-pass = 高通
# Band card rows: frequency, gain and Q (the band's width). Keep them short.
audio-effects-freq = 频率
audio-effects-gain = 增益
audio-effects-q = Q
audio-effects-add-band = 添加频段
audio-effects-hint = 拖移曲线上的点可移动频段；在点上滚动可更改其宽度。左右拖移数值可更改数值。每次更改都能立即听到。
# Units. $value is already formatted, with its sign.
audio-effects-db = { $value } dB
audio-effects-hz = { $value } Hz
audio-effects-khz = { $value } kHz
audio-effects-seconds = { $value } s
# A compression ratio, e.g. "4.0:1".
audio-effects-ratio = { $value }:1
audio-effects-percent = { $value } %
audio-effects-param-input-gain = 输入增益
audio-effects-param-limit = 上限
audio-effects-param-release = 释放
audio-effects-param-threshold = 阈值
audio-effects-param-ratio = 比率
audio-effects-param-attack = 起音
audio-effects-param-knee = 拐点
audio-effects-param-makeup = 补偿增益
# How sure noise suppression must be that it hears a voice before it lets
# sound through.
audio-effects-param-voice-threshold = 人声阈值
# How long sound keeps going through after the voice stops.
audio-effects-param-grace = 保持
audio-effects-param-strength = 强度
audio-effects-param-rumble = 去除嗡声
audio-effects-param-auto-gain = 平衡音量
audio-effects-param-clicks = 键盘敲击声
audio-effects-level-in = 麦克风
audio-effects-level-out = 处理后
audio-effects-listen = 试听
audio-effects-listen-hint = 请使用耳机，否则麦克风会录到自己的声音
# Noise suppression's Cleaned row: whether it lets the mic through.
audio-effects-gate-open = 麦克风已开
audio-effects-gate-closed = 已静音
# Tips under the noise suppression and voice cleanup controls.
audio-effects-hint-strength = 如果声音听起来处理过度，调低它可以留回一些房间里的声音。
audio-effects-hint-threshold = 要多确定你在说话才打开麦克风。保持安静并调高，直到“处理后”显示“已静音”；如果开头的字被切掉，就调低。
audio-effects-hint-grace = 停止说话后麦克风继续打开多久。如果字尾被切掉，就调高。
audio-effects-hint-cleaned = 灰色部分就是被去掉的声音。
# Example effects the offscreen preview shows when none are saved.
audio-effects-sample-eq = 耳机均衡
audio-effects-sample-mic = 麦克风降噪
audio-effects-sample-preset = WH-1000XM5 (AutoEQ)
# Speaker correction: the impulse response file it plays through, and
# Choose File… to pick one.
audio-effects-impulse = 脉冲响应
audio-effects-impulse-none = 暂无，声音原样通过
audio-effects-choose-file = 选取文件…
audio-effects-impulse-title = 选择脉冲响应
# File dialog filter.
audio-effects-impulse-filter = 脉冲响应 (.irs, .wav, .flac)
audio-effects-impulse-failed = 无法复制该脉冲响应。
# $file is the impulse response's file name.
audio-effects-impulse-gone = Otto 的数据文件夹中缺少 { $file }，因此音频服务无法创建此效果。请重新选择该文件。
# A switch and a frequency slider: sound below the frequency is cut.
audio-effects-param-highpass = 低切
audio-effects-param-output-gain = 输出增益
# Importing an EasyEffects output preset into a speaker correction.
audio-effects-import-easyeffects = 导入 EasyEffects 预设…
audio-effects-easyeffects-title = 导入 EasyEffects 预设
# File dialog filter.
audio-effects-easyeffects-filter = EasyEffects 预设 (.json)
audio-effects-easyeffects-failed = 该文件不是带卷积器的 EasyEffects 输出预设。
# $file is the impulse response the preset names.
audio-effects-easyeffects-find-kernel = 预设所需的脉冲响应 { $file } 不在同一位置。选择它即可完成导入。
audio-effects-easyeffects-stopped = 导入已停止：预设需要其脉冲响应。
audio-effects-easyeffects-imported = 已导入预设（使用 { $file }）。
audio-effects-easyeffects-imported-limiter = 已导入预设（使用 { $file }），并在其后添加了限制器。
# $imported is one of the two lines above; $skipped lists the preset's
# effects this one doesn't do, from the names below.
audio-effects-easyeffects-skipped = { $imported }已跳过：{ $skipped }。
audio-effects-ee-bass-enhancer = 低音增强
audio-effects-ee-multiband-compressor = 多段压缩器
audio-effects-ee-stereo-tools = 立体声工具
audio-effects-ee-limiter = 限制器
audio-effects-ee-filter = 滤波器

audio-pane-mixer = 混音器
audio-pane-status = 状态
audio-sidebar-advanced = 高级
audio-status-line-on = 音频服务已开启
audio-status-line-off = 音频服务已关闭
audio-status-short-device-missing = { $device } 未连接
audio-status-short-no-output = { $app } 没有输出设备
audio-status-short-dropouts = { $device } 出现断音
audio-status-short-clipping = { $name } 出现削波
audio-status-line-more = { $first } +{ $count }
audio-kind-hdmi = HDMI
audio-kind-virtual = 虚拟
audio-mixer-title = 混音器
audio-mixer-intro = 声音在哪里播放、音量多大，以及哪些应用在使用。
audio-mixer-service-down = 应用规则和通话时调低其他应用，只在音频服务运行时有效。
audio-mixer-outputs = 输出
audio-mixer-apps = 正在播放的应用
audio-mixer-inputs = 输入
audio-mixer-calls-heading = 通话时
audio-mixer-no-tuning = 无调音
audio-mixer-tuning-off = { $name }（关）
audio-mixer-used-by = 使用中：{ $apps }
audio-mixer-not-used = 没有应用从这里录音
audio-mixer-no-outputs = 没有找到输出
audio-mixer-no-inputs = 没有找到输入
audio-mixer-nothing-playing = 现在没有播放任何内容。
audio-mixer-follow-default = 跟随默认
audio-mixer-default-output = 默认（{ $name }）
audio-mixer-always-here = 总是在这里播放 { $app }
audio-mixer-calls-lower = 有应用使用麦克风时，把其他应用调低到
audio-status-title = 状态
audio-effects-not-in-use = 未使用
audio-devices-details = 配置、编解码器和端口
audio-devices-sound = 声音
audio-devices-sound-intro = 这个输出的声音，对在上面播放的每个应用都有效。
audio-devices-tuning = 调音
audio-devices-compare = 对比
audio-devices-loudness = 响度
audio-devices-protect = 防止削波
audio-devices-tuning-none = 无
audio-devices-tuning-edit = 编辑…
audio-devices-tuning-new = 新建均衡器
audio-devices-tuning-new-name = { $device } EQ
audio-devices-compare-off = 关
audio-devices-compare-on = 已调音
audio-devices-bt-title = 最佳音质还是麦克风
audio-devices-bt-about = 通过蓝牙，耳机只有在麦克风关闭时才有最佳音质。耳麦配置会打开麦克风，但音质会降到通话水平。
audio-devices-bt-best = 最佳音质
audio-devices-bt-headset = 带麦克风的耳麦
audio-devices-bt-switch = 通话需要麦克风时切换到耳麦，结束后切回
audio-status-intro = 需要你留意的事情，以及现在声音的去向。
audio-status-worth-a-look = 值得一看
audio-status-nothing = 没有需要留意的事情。
audio-status-playing = 正在播放
audio-status-facts = 概况
audio-status-service-off = 音频服务已关闭，规则、效果和已保存的连接都不会保持。
audio-status-rule-missing = { $app } 设置为在 { $device } 上播放，但它没有连接。
audio-status-stream-missing = { $app } 被发送到一个没有连接的设备。
audio-status-dropouts = 过去 10 分钟内 { $device } 中断了 { $count } 次。
audio-status-raise-buffer = 使用 { $frames } 帧
audio-status-boost = { $name } 最多提升 { $db } dB，响亮的部分可能会削波。
audio-status-lower-preamp = 前级降低 { $db } dB
audio-status-not-playing-anywhere = 尚未连接
audio-status-fact-dropouts = 中断（过去 10 分钟）
audio-status-dropouts-count = { $count }
audio-status-fact-delay = 延迟
audio-status-delay = { $ms } ms（{ $rate } 下 { $frames } 帧）
audio-status-fact-service = 音频服务
audio-status-service-is-on = 运行中
audio-status-service-is-off = 已关闭
audio-status-fact-airplay = AirPlay
audio-status-airplay-off = 关
audio-status-airplay-no-module = 已开启，但未安装 PipeWire 的 AirPlay 模块
audio-status-airplay-no-avahi = 已开启，但 Avahi 没有运行
audio-status-airplay-found =
    { $count ->
        [0] 已开启，正在寻找扬声器
       *[other] 已开启，找到 { $count } 个扬声器
    }
audio-virtual-recording-mix = 录音混音
audio-virtual-recording-mix-add = 录音混音
audio-virtual-hears-none = 还没有听到任何内容。应用播放时会显示在这里。
audio-engine-low-latency = 低延迟


## Sleep, hibernate, restart and shut down

settings-sleep = 睡眠方式
settings-sleep-detail = 用于闲置时、合盖、电源键和菜单中的睡眠项
settings-sleep-detail-hibernate = 用于闲置时、合盖、电源键和菜单中的睡眠项。睡眠 { $duration } 后休眠
settings-sleep-detail-hibernate-unknown = 用于闲置时、合盖、电源键和菜单中的睡眠项。睡眠一段时间后休眠，时长由系统设定
settings-sleep-detail-no-hibernate = 这台电脑无法休眠，因此会挂起
settings-group-plugged-in = 使用电源适配器时
settings-group-on-battery = 使用电池时
settings-group-sleep = 睡眠
settings-screen-off-after = 多久后关闭屏幕
settings-sleep-after = 多久后睡眠
settings-hibernate-after = 多久后休眠
settings-choice-sleep-suspend = 挂起
settings-choice-sleep-suspend-then-hibernate = 先挂起，再休眠
settings-choice-sleep-hibernate = 休眠
bar-otto-sleep = 睡眠
bar-otto-hibernate = 休眠
bar-otto-restart = 重新启动…
bar-otto-shut-down = 关机…
bar-restart-title = 现在重新启动？
bar-restart-body = 应用中未保存的内容将会丢失。
bar-restart-grant = 重新启动
bar-shutdown-title = 现在关机？
bar-shutdown-body = 应用中未保存的内容将会丢失。
bar-shutdown-grant = 关机
schema-power-management-sleep-label = 睡眠方式
schema-power-management-sleep-description = 电脑的睡眠方式：闲置时、合盖时、按电源键时和点睡眠按钮时。在睡眠按钮上按住 Cmd 则休眠；若此处选的是休眠，则改为挂起。
schema-power-management-hibernate-delay-label = 多久后休眠
schema-power-management-hibernate-delay-description = “睡眠方式”为先挂起再休眠时，电脑睡眠多久后休眠。
schema-power-management-ac-lock-label = 多久后锁定
schema-power-management-ac-lock-description = 使用电源适配器时，锁定会话前的闲置秒数。0 表示从不锁定。
schema-power-management-ac-screen-off-label = 多久后关闭屏幕
schema-power-management-ac-screen-off-description = 使用电源适配器时，关闭显示器前的闲置秒数。0 表示从不。
schema-power-management-ac-sleep-label = 多久后睡眠
schema-power-management-ac-sleep-description = 使用电源适配器时，电脑按“睡眠方式”睡眠前的闲置秒数。0 表示从不。
schema-power-management-battery-lock-label = 多久后锁定
schema-power-management-battery-lock-description = 使用电池时，锁定会话前的闲置秒数。0 表示从不锁定。
schema-power-management-battery-screen-off-label = 多久后关闭屏幕
schema-power-management-battery-screen-off-description = 使用电池时，关闭显示器前的闲置秒数。0 表示从不。
schema-power-management-battery-sleep-label = 多久后睡眠
schema-power-management-battery-sleep-description = 使用电池时，电脑按“睡眠方式”睡眠前的闲置秒数。0 表示从不。
greeter-power-hibernate-denied = 不允许休眠
greeter-power-hibernate-failed = 无法休眠
lock-power-hibernate-denied = 不允许休眠
lock-power-hibernate-failed = 无法休眠：{ $error }
