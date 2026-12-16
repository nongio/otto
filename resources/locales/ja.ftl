# Otto — Japanese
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

common-open = 開く
common-save = 保存
common-cancel = キャンセル
common-add = 追加
common-remove = 取り除く
common-quit = 終了
common-cut = カット
common-copy = コピー
common-paste = ペースト
common-rename = 名称変更
common-delete = 削除
common-replace = 置き換える
common-move = 移動


## Dock
##
## The dock's context menus. "Dock" is a product noun and stays untranslated.
## A tick prefixes the label when the setting is on; it is part of the string
## so the tick and the text can be reordered together if a language needs it.

dock-auto-hide = 自動的に隠す
dock-auto-hide-on = ✓ 自動的に隠す
dock-magnification = 拡大
dock-magnification-on = ✓ 拡大
dock-position-bottom = 下
dock-position-bottom-on = ✓ 下
dock-position-left = 左
dock-position-left-on = ✓ 左
dock-position-right = 右
dock-position-right-on = ✓ 右

# Shown on an app's icon when the app is not running.
dock-open = 開く
# Pins an application to the dock so it stays after it quits.
dock-keep-in-dock = Dockに保持
dock-keep-in-dock-on = ✓ Dockに保持
dock-quit = 終了


## Settings — pane names
##
## The sidebar of the settings application. These are short by necessity: the
## sidebar does not grow to fit them.

settings-pane-general = 一般
settings-pane-appearance = 外観
settings-pane-displays = ディスプレイ
settings-pane-dock = Dock
settings-pane-top-bar = 上部バー
settings-pane-tiling = タイル表示
settings-pane-keyboard = キーボード
settings-pane-pointing = トラックパッドとマウス
settings-pane-sound = サウンド
settings-pane-power = 電源
settings-pane-lock-and-login = ロックとログイン
settings-pane-search = 検索
settings-pane-agents = エージェント
settings-pane-about = 情報
settings-sidebar-search = 検索
settings-sidebar-search-none = 「{ $query }」に一致する設定はありません
settings-group-about-machine = このコンピュータについて
settings-about-version-line = バージョン { $version }
settings-about-computer-name = コンピュータ名
settings-about-os = オペレーティングシステム
settings-about-kernel = カーネル
settings-about-processor = プロセッサ
settings-about-memory = メモリ
settings-about-memory-gb = { $size } GB


## Settings — General

settings-group-appearance = 外観
settings-colour-scheme = 配色
settings-accent-colour = アクセントカラー
settings-rounded-corners = 角丸
settings-frosting = すりガラス効果
settings-frosting-detail = Dock、バー、デスクトップのパネルの背後にある半透明でぼかした素材
settings-window-controls = ウインドウボタン
settings-maximize-button = ズームボタン
settings-maximize-button-detail = ズームドットを表示します。タイトルバーをダブルクリックするとどちらでもズームします
settings-font = システムフォント
settings-gtk-theme = GTKテーマ

settings-group-desktop = デスクトップ
settings-background-colour = 背景色
settings-background-image = 背景画像
settings-background-image-detail = デスクトップポータルのファイル選択画面から選びます
settings-background-layout = 表示方法
settings-background-zoom = ズーム
settings-background-position-x = 横位置
settings-background-position-y = 縦位置
settings-background-position-detail = または、表示しておきたい部分を画像上でクリックします
settings-desktop-widget = 背景ウィジェット
settings-desktop-widget-needs-ewwii = ewwii が必要ですが、インストールされていません
# { $folder } is a path such as ~/.config/otto/widgets/ewwii.
settings-desktop-widget-detail = ewwii で描画されます。独自のウィジェットは { $folder } に追加します
settings-background-image-unavailable = 表示できません
settings-show-desk = デスクトップにファイルを表示
settings-show-desk-detail = 「デスクトップ」フォルダのファイルをウインドウの背後に表示

settings-group-desk = デスク
settings-group-side-canvas = サイドキャンバス
settings-canvas-show-in-expose = Exposé に表示
settings-canvas-show-in-expose-detail = サイドキャンバスを Exposé の右側に残します。オフにすると、Exposé を開いている間は消えます
settings-desk-folder = フォルダ
settings-desk-folder-default = 「デスクトップ」フォルダ
settings-desk-choose-folder-title = デスクに表示するフォルダを選択
settings-desk-layout = サイズと位置
settings-desk-layout-edit = 編集…
settings-desk-layout-reset = リセット
settings-desk-layout-fill = 画面全体に表示。「編集」でデスクにハンドルが表示され、ドラッグで配置できます
settings-desk-layout-placed = 手動で配置済み。「リセット」で画面全体に戻ります
settings-desk-icon-size = アイコンのサイズ
settings-desk-arrange = 配置
settings-desk-arrange-grid = 整列グリッド
# Icons stay where they are dragged, snapped to the grid.
settings-desk-arrange-free = 自由配置
settings-desk-arrange-detail = 整列グリッドはアイコンを順番どおりに並べます。自由配置はアイコンをドロップした場所に残し、グリッドに揃えます
settings-desk-overflow = アイコンが収まらないとき
settings-desk-overflow-scroll = スクロール
settings-desk-overflow-stack = オーバーレイで表示
settings-desk-overflow-detail = スクロールはグリッドを動かします。オーバーレイで表示は残りを最後のマスに置き、ウィンドウの上で開きます

settings-group-pointer-and-icons = ポインタとアイコン
settings-cursor-theme = カーソルテーマ
settings-cursor-size = カーソルサイズ
settings-icon-theme = アイコンテーマ

settings-group-app-menu = アプリケーションメニュー
settings-show-app-menu = アプリケーションメニューを表示
settings-show-app-menu-detail = 使用中のアプリ名の横に表示。オフの間に開いたアプリは自分のウインドウにメニューを表示します

settings-group-clock = 時計
settings-show-clock = 日付と時刻を表示
settings-show-clock-detail = 上部バーの右端に表示
settings-clock-format = 表示形式
settings-clock-format-detail = 設定ファイルの [topbar] に clock_format として任意の strftime 形式も書けます
settings-clock-format-automatic = { $preview }（言語の既定）

settings-group-window-switcher = ウインドウスイッチャー
settings-follow-cursor = ポインタのあるディスプレイに表示

settings-group-language = 言語
settings-display-language = 表示言語

settings-group-configuration = 構成
settings-configuration-file = 設定ファイル
# Shown in place of the file's path when the compositor does not answer.
settings-configuration-file-unknown = 不明 — コンポジタが応答していません


## Settings — Displays

settings-display-active = 有効
settings-display-active-detail = 無効なディスプレイも配置内の位置は保たれます
settings-display-primary = 主ディスプレイとして使用
settings-display-primary-detail = Dockとバーは主ディスプレイに表示されます
settings-display-x-position = X位置
settings-display-y-position = Y位置
settings-display-x-position-detail = デスクトップ座標空間での左上隅
settings-display-width = 幅
settings-display-width-detail = ピクセル。ヘッドレス出力は任意のサイズにできます
settings-display-height = 高さ
settings-display-refresh = リフレッシュレート
settings-display-refresh-detail = Hertz — ストリームにフレームが送られる頻度
settings-display-resolution = 解像度
settings-display-scale = ディスプレイスケール
settings-display-scale-detail = 次回のログインから適用されます。デスクトップはその場では組み直されません
settings-display-subpixel = サブピクセル文字
settings-display-subpixel-detail = 液晶パネルで文字をくっきり表示します。文字の縁に色がにじむ場合は BGR を試してください。次回のログインから適用されます
settings-display-subpixel-vrgb = 縦 RGB
settings-display-subpixel-vbgr = 縦 BGR
settings-display-subpixel-off = オフ
settings-renderer = レンダラー
settings-renderer-detail = ログイン画面から開始したセッションが対象です。ウインドウ内のセッションでは常にOpenGLを使用します。次回のログインから適用されます。
settings-renderer-no-vulkan-detail = ここではVulkanを利用できないため、OttoはOpenGLで描画します。
settings-renderer-windowed-detail = ウインドウ内のセッションでは常にOpenGLを使用します。変更はログイン画面から開始したセッションで行えます。

# Shown when the compositor reports no outputs at all.
settings-display-none = ディスプレイなし
settings-display-none-detail = コンポジタはどの出力も駆動していません
# Under the display arrangement canvas, explaining what clicking one does.
settings-arrangement-hint = ディスプレイを選ぶと、その設定を下で変更できます

settings-virtual-displays = 仮想ディスプレイ
# $count is how many headless outputs exist. These are streamed to other
# machines rather than shown on a panel.
settings-virtual-displays-detail =
    { $count ->
       *[other] PipeWireでストリーミングされるヘッドレス出力が { $count } 個。取り除くと選択中のものが外れます
    }
# Pill on a row whose setting the compositor cannot apply until it restarts.
# Kept short: it is drawn inside a badge beside the row's label.
settings-restart-required = 再起動が必要


## Settings — Dock

settings-dock-size = サイズ
settings-dock-position = 画面上の位置
settings-dock-autohide = 自動的に隠す
settings-dock-magnification = 拡大
settings-group-magnification-and-icons = 拡大とアイコン
settings-dock-magnification-amount = 拡大率
settings-dock-tint-icons = アイコンに色を付ける
settings-switcher-colorize-icons = スイッチャーのアイコンに色を付ける
settings-dock-icon-tint = アイコンの色
settings-dock-icon-tint-strength = 色の強さ


## Settings — Tiling

settings-tiling-intro = タイル表示のワークスペースは、ウインドウを並べて画面いっぱいに敷き詰めます。ここに示すのは初期値で、間隔はワークスペースごとに上書きできます。
settings-tiling-decoration = タイル表示中のウインドウの装飾
settings-group-tiling-gaps = 間隔
settings-tiling-inner-gap = タイルの間
settings-tiling-outer-gap = タイルの周囲
settings-tiling-smart-gaps = タイルが1つのときは間隔をなくす
settings-group-tiling-keyboard = キーボード
settings-tiling-resize-step = サイズ変更の刻み
settings-group-tiling-animation = アニメーション
settings-tiling-layout-duration = レイアウトの変化
settings-tiling-layout-bounce = レイアウトのバウンス
settings-tiling-mode-duration = タイル表示への切り替え
settings-tiling-mode-bounce = タイル表示のバウンス


## Settings — Keyboard

settings-key-repeat-delay = リピート開始までの時間
settings-key-repeat-rate = リピート速度
settings-press-and-hold-accents = 長押しでアクセント
settings-group-input-source = 入力ソース
settings-xkb-layout-nth = レイアウト { $n }
settings-xkb-layout-default = システムの既定
settings-xkb-layout-remove = このレイアウトを削除
settings-xkb-layouts = レイアウト
settings-xkb-layouts-detail = 最大4つまで、順番どおりに使われます。最初のものでセッションが始まります。
settings-xkb-variant = バリアント
settings-xkb-variant-standard = 標準
settings-xkb-switch = レイアウトを切り替えるキー
settings-xkb-switch-detail = 次のレイアウトに切り替えるキーです。
settings-xkb-switch-none = なし
settings-xkb-show-in-bar = バーに表示
settings-xkb-options = オプション
settings-group-shortcuts = ショートカット
# Names of keys in a shortcut, shown after the modifier symbols.
key-name-ctrl = Ctrl
key-name-alt = Alt
key-name-shift = Shift
key-name-super = Super
key-name-return = Enter
key-name-tab = Tab
key-name-page-up = PageUp
key-name-page-down = PageDown
key-name-backspace = Backspace
key-name-delete = Delete
key-name-home = Home
key-name-end = End
key-name-space = スペース
key-name-escape = Esc
key-name-brightness-up = 明るく
key-name-brightness-down = 暗く
key-name-volume-up = 音量を上げる
key-name-volume-down = 音量を下げる
key-name-mute = 消音
key-name-mic-mute = マイク消音
key-name-play = 再生
key-name-pause = 一時停止
key-name-next-track = 次のトラック
key-name-previous-track = 前のトラック
key-name-stop = 停止
# The shortcuts table in the Keyboard pane and its New Shortcut sheet.
settings-shortcuts-title = キーボードショートカット
settings-shortcuts-done = 完了
settings-shortcuts-row = キーボードショートカット
settings-shortcuts-row-detail = アプリの起動やウインドウの移動などに使うキー。
settings-shortcuts-customise = カスタマイズ…
settings-shortcuts-search = ショートカットを検索
# Above the shortcuts table: how a shortcut is changed.
# Where a shortcut has no keys. Lower case: it reads as a value.
settings-shortcuts-unset = なし
settings-shortcuts-listening = キーを押してください…
settings-shortcuts-none = ショートカットはまだありません
settings-shortcuts-no-match = 一致するものはありません
settings-shortcuts-restore = デフォルトに戻す
# $keys is a combination drawn as symbols, $action the label of the
# shortcut that has it now.
settings-shortcuts-conflict = { $keys } は「{ $action }」で使用中です。
settings-shortcuts-replace = 置き換える
settings-shortcuts-name = 名前
settings-shortcuts-kind-run = コマンドを実行
settings-shortcuts-kind-open = アプリを開く
settings-shortcuts-kind-action = Otto のアクション
settings-shortcuts-command = コマンド
settings-shortcuts-app = アプリ
settings-shortcuts-record = 記録
settings-shortcuts-add-line = 追加
settings-shortcuts-edit = 編集…
settings-shortcuts-choose-action = アクションを選択…
settings-shortcuts-draft-conflict = { $keys } は「{ $action }」で使われています。追加するとこちらに移ります。
# browser, terminal, files and firefox.desktop are literal values: keep them.
# The groups the shortcuts table lists actions under.
settings-shortcuts-group-launch = 起動
settings-shortcuts-group-windows = ウインドウ
settings-shortcuts-group-tiling = タイル配置
settings-shortcuts-group-apps = アプリ
settings-shortcuts-group-workspaces = ワークスペースと Exposé
settings-shortcuts-group-capture = キャプチャと音声
settings-shortcuts-group-media = メディアと明るさ
settings-shortcuts-group-system = システム
settings-shortcuts-group-custom = カスタム
# What each shortcut does, as the shortcuts table lists it.
settings-shortcut-canvas-toggle = サイドキャンバスを表示/非表示
settings-shortcut-close-window = ウインドウを閉じる
settings-shortcut-maximize-window = ウインドウを最大化
settings-shortcut-tile-left = ウインドウを左に並べる
settings-shortcut-tile-right = ウインドウを右に並べる
settings-shortcut-tiling-toggle = タイル表示をオン/オフ
settings-shortcut-focus-left = 左のタイルにフォーカス
settings-shortcut-focus-right = 右のタイルにフォーカス
settings-shortcut-focus-up = 上のタイルにフォーカス
settings-shortcut-focus-down = 下のタイルにフォーカス
settings-shortcut-move-left = ウインドウを左へ移動
settings-shortcut-move-right = ウインドウを右へ移動
settings-shortcut-move-up = ウインドウを上へ移動
settings-shortcut-move-down = ウインドウを下へ移動
settings-shortcut-split-horizontal = 次のウインドウを左右に分割
settings-shortcut-split-vertical = 次のウインドウを上下に分割
settings-shortcut-grow-width = タイルを広く
settings-shortcut-shrink-width = タイルを狭く
settings-shortcut-grow-height = タイルを高く
settings-shortcut-shrink-height = タイルを低く
settings-shortcut-equalize = タイルを同じサイズに
settings-shortcut-floating-toggle = ウインドウをフロート/タイル
settings-shortcut-focus-mode-toggle = フロートとタイルを切り替える
settings-shortcut-focus-mode-toggle-detail = キーボードの操作先をフロートのウインドウとタイルのウインドウの間で移します
settings-shortcut-next-app = 次のアプリ
settings-shortcut-previous-app = 前のアプリ
settings-shortcut-next-window = このアプリの次のウインドウ
settings-shortcut-quit-app = スイッチャーでアプリを終了
settings-shortcut-quit-app-detail = アプリスイッチャーで選択中のアプリを終了します
settings-shortcut-show-all = すべてのウインドウを表示
settings-shortcut-show-desktop = デスクトップを表示
settings-shortcut-brightness-up = 明るく
settings-shortcut-brightness-down = 暗く
settings-shortcut-volume-up = 音量を上げる
settings-shortcut-volume-down = 音量を下げる
settings-shortcut-mute = 消音
settings-shortcut-play-pause = 再生/一時停止
settings-shortcut-next-track = 次のトラック
settings-shortcut-previous-track = 前のトラック
settings-shortcut-stop = 再生を停止
settings-shortcut-quit = Otto を終了
settings-shortcut-lock = 画面をロック
settings-shortcut-scale-up = すべてを大きく
settings-shortcut-scale-down = すべてを小さく
settings-shortcut-rotate = 画面を回転
settings-shortcut-decorations = タイトルバーの描画を切り替える
settings-shortcut-decorations-detail = 各ウインドウのタイトルバーを、ウインドウ自身の描画と Otto の描画で切り替えます
settings-shortcut-scene-snapshot = シーンのスナップショットを保存
settings-shortcut-skp-snapshot = 描画のスナップショットを保存
settings-shortcut-launcher = ランチャーを開く
settings-shortcut-find-window = ウインドウを探す
settings-shortcut-emoji = 絵文字ピッカー
settings-shortcut-stash-add = 選択範囲を Stash に追加
settings-shortcut-stash-region = 画面の範囲を Stash に追加
settings-shortcut-stash-send = Stash を Ask に送る
settings-shortcut-stash-cancel = Stash を空にする
settings-shortcut-dictate = 音声入力
settings-shortcut-dictate-ask = 声で Ask に質問
settings-shortcut-open-terminal = ターミナルを開く
settings-shortcut-open-browser = ブラウザを開く
settings-shortcut-open-files = ファイルを開く
# A command or app with no label of its own. $command and $app are
# literal, as the config writes them.
settings-shortcut-run = { $command } を実行
settings-shortcut-open = { $app } を開く
# $number counts from 1.
settings-shortcut-workspace = ワークスペース { $number } へ移動
settings-shortcut-screen = ポインタを画面 { $number } へ


## Settings — Trackpad & Mouse

settings-group-trackpad = トラックパッド
settings-tap-to-click = タップでクリック
settings-tap-and-drag = タップでドラッグ
settings-drag-lock = ドラッグロック
settings-click-method = クリック方法
settings-ignore-while-typing = 入力中は無視
settings-natural-scrolling = ナチュラルなスクロール
settings-left-handed = 左利き用
settings-middle-click-emulation = 中クリックのエミュレーション
settings-group-pointer = ポインタ
settings-tracking-speed = 軌跡の速さ
settings-pointer-acceleration = 加速
settings-scrolling-speed = スクロールの速さ


## Settings — Sound

settings-interface-sounds = インターフェイスのサウンド
settings-sound-theme = サウンドテーマ
settings-group-sound-output = 出力装置
settings-group-sound-input = 入力装置
settings-sound-output-device = 出力装置
settings-sound-input-device = 入力装置
settings-sound-volume = 音量
settings-sound-mute = 消音
settings-sound-no-outputs = 出力装置がありません
settings-sound-no-inputs = 入力装置がありません
settings-sound-unavailable = サウンドサーバーが応答しません。サウンドには pipewire-pulse を備えた PipeWire または PulseAudio と、pactl が必要です。
settings-sound-show = 表示
settings-sound-view-playback = 再生
settings-sound-view-recording = 録音
settings-sound-view-configuration = 構成
settings-sound-port = ポート
settings-sound-unplugged = 未接続
settings-sound-default = デフォルトとして使用
settings-sound-profile = プロファイル
settings-sound-no-playback = サウンドを再生中のアプリはありません
settings-sound-no-recording = サウンドを録音中のアプリはありません
settings-sound-no-cards = サウンドカードがありません


## Settings — Power

settings-manage-lid-switch = ふたの開閉を管理
settings-manage-lid-switch-detail = ふたを閉じたとき、logindではなくOttoがスリープさせます
settings-on-lid-close = ふたを閉じたとき
settings-on-lid-close-detail = スリープは「スリープの方法」に従います。外部ディスプレイやリモート接続があるときはスリープしません
settings-on-power-button = 電源ボタン


## Settings — Lock & Login

settings-group-lock = ロック
settings-lock-after = ロックするまでの時間
settings-lock-screen = ロック画面
settings-lock-screen-detail = 次に画面がロックされるときから適用されます
settings-lock-screen-arguments = ロック画面の引数
settings-lock-on-suspend = スリープ時にロック
settings-group-login = ログイン
settings-greeter = グリーター
settings-greeter-detail = 次回のログインから適用されます
settings-greeter-arguments = グリーターの引数
settings-group-start-at-login = ログイン時に起動
settings-startup-bar = トップバー
settings-startup-bar-detail = 画面上部のバー
settings-startup-islands = ダイナミックアイランド
settings-startup-islands-detail = 通知、アクティビティ、システムダイアログ
settings-startup-dictate = 音声入力
settings-startup-dictate-detail = どのテキスト欄でも音声をテキストに
settings-startup-stash = 収集
settings-startup-stash-detail = 「質問」で尋ねたいものを集めるカード
settings-startup-canvas = エージェントパネル
settings-startup-canvas-detail = 右端からスワイプすると現れるサイドキャンバス
settings-startup-add = コマンドを追加
settings-startup-add-detail = コマンドを入力して Return キーを押します。次回ログイン時に反映されます
settings-startup-choose-title = アプリまたはプログラムを選択
settings-startup-filter-apps = アプリケーション
settings-startup-filter-all = すべてのファイル
settings-startup-xdg-detail = ~/.config/autostart と /etc/xdg/autostart のエントリ。次回ログイン時に反映されます
settings-startup-apps = 起動時のアプリ
settings-startup-apps-otto = Otto のみ
settings-startup-apps-xdg = Otto + XDG
settings-startup-list = ログイン時に起動するアプリ
settings-startup-menu-app = アプリまたはプログラム…
settings-startup-menu-command = コマンド…
settings-startup-open-config = 設定ファイルを開く
settings-lock-never = しない
settings-value-on = オン
settings-value-off = オフ
settings-value-empty = なし
settings-locked-by-admin = 管理者が設定しています
settings-saved-for-everyone = このコンピュータの全員に保存されます（管理者のパスワードが必要です）
settings-overrides-system = システム全体の設定を上書きしています：{ $value }
settings-use-system-setting = リセット
settings-system-wide-row = このコンピュータの全員
settings-system-wide-detail = これらをすべてのユーザーの初期設定にします
settings-system-wide-button = システム全体に保存…
settings-system-wide-title = { $pane }の設定を全員に保存
settings-system-wide-body = このコンピュータの全員がこの設定から始めます。ロックしない限り、各自で変更できます。
settings-system-wide-lock = ほかのユーザーに変更させない
settings-system-wide-save = 全員に保存
settings-system-wide-waiting = 管理者のパスワードを待っています…
settings-system-wide-cancelled = 何も保存されませんでした。
settings-login-background-failed = ログイン画面の背景を変更できませんでした
settings-login-background-not-image = PNG、JPEG、WebP 画像ではありません
settings-login-background-too-large = 20 MB を超えています
settings-images-filter = 画像
# The auto-lock interval pop-up.
settings-interval-minutes =
    { $count ->
       *[other] { $count } 分
    }
settings-interval-hours =
    { $count ->
       *[other] { $count } 時間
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

settings-search-intro = ファイルは、LocalSearch がバックグラウンドで最新に保つファイルのインデックスを検索します。
# The row showing what the indexer is doing.
settings-search-index = ファイルインデックス
settings-search-checking = 確認中…
# $files is already written with its digits grouped, such as 48,210.
settings-search-idle = 最新 · { $files } 個のファイル
settings-search-idle-uncounted = 最新
# $percent is how far through the indexer is, 0 to 99.
settings-search-indexing = インデックス作成中… { $percent }%
# $minutes is the indexer's own estimate, rounded up.
settings-search-indexing-minutes = インデックス作成中… { $percent }% · 残り約 { $minutes } 分
settings-search-indexing-hours = インデックス作成中… { $percent }% · 残り約 { $hours } 時間
settings-search-paused = 一時停止中
settings-search-paused-detail = バッテリーやディスクの空きが少ないときや、アプリから頼まれたときは一時停止します。その後は自動で再開します。
# Under a Start button. A search starts the indexer by itself too.
settings-search-stopped = 停止中。検索すると起動します。今すぐ起動することもできます。
settings-search-start = 起動
settings-search-missing = 未インストール
# localsearch is the package name; keep it as is.
settings-search-missing-detail = ファイル検索には localsearch パッケージが必要です。インストールしてから、このページを開き直してください。
# What goes between groups of three digits in a count: 48,210. Written as
# a string so a space survives.
settings-search-digit-separator = { "," }
# The heading over the folders, switches and Re-index.
settings-search-looks-in = インデックスの対象
settings-search-folders = フォルダ
# The home folder, in the list of folders the index looks in.
settings-search-folder-home = ホーム
settings-search-folders-none = なし
# The row under the folders, whose button opens a folder picker.
settings-search-add-folder = フォルダを追加
settings-search-choose = 選択…
settings-search-add-folder-detail = 各フォルダとその中のすべてを検索します
# $folder is the folder just chosen, named as the list names it.
settings-search-folder-duplicate = { $folder } はすでにリストにあります
# $folder is the folder just chosen; $parent is the listed folder it is in,
# such as Home.
settings-search-folder-covered = { $folder } は { $parent } の一部としてすでに検索対象です
# Under Folders when the list is empty.
settings-search-folders-empty = 何もインデックスされていないため、検索でファイルは見つかりません
# The title of the folder picker.
settings-search-choose-folder-title = 検索するフォルダを選択
settings-search-picker-failed = フォルダの選択画面を開けませんでした
# Leaves out folders that hold a .git folder, which is to say code.
settings-search-skip-repos = コードリポジトリを除外
settings-search-skip-repos-detail = 中に .git フォルダがあるフォルダを除外します
settings-search-removable = リムーバブルドライブを検索
settings-search-removable-detail = USB メモリなどのドライブを、接続中はインデックスに含めます
settings-search-reindex = ホームを再インデックス
# The button on the Re-index Home row.
settings-search-reindex-button = 再インデックス
settings-search-reindex-detail = 結果が古いと感じたときに。ホームフォルダ内のすべてをもう一度確認します。
settings-search-reindex-asked = ホームフォルダの再確認を依頼しました。しばらくかかることがあります。
settings-search-reindex-failed = インデクサーに接続できません。起動していますか？


## Settings — Agents
##
## The agents Ask sends requests to, read from agents.toml. Changes wait for
## Apply, which saves the file and restarts the agent service.

settings-agents-intro = Ask がリクエストを渡せるエージェント。権限は、エージェントが何かをしようとしたときの扱いを決め、フォルダはエージェントが読めるもののすべてです。
settings-agents-default = デフォルトのエージェント
settings-agents-default-detail = エージェントを選ばなかったときにリクエストを受け取るエージェント
settings-agents-backend = セッションの実行先
settings-agents-backend-auto-herdr = herdr（インストール済みのため）
settings-agents-backend-auto-acp = Otto（herdr が未インストールのため）
settings-agents-backend-herdr-detail = エージェントごとに専用のターミナル。Claude Code、pi、opencode のみ
settings-agents-backend-acp-detail = Otto がすべてのエージェントを直接実行
settings-agents-backend-auto = 自動
settings-agents-backend-herdr = herdr
settings-agents-backend-acp = Otto
# The row holding the Revert and Apply buttons.
settings-agents-changes = 変更
settings-agents-revert = 元に戻す
settings-agents-apply = 適用
settings-agents-saved = すべて保存済み
settings-agents-unsaved = まだ保存されていません。「適用」で agents.toml に書き込み、エージェントサービスを再起動します。
# $error is the reason, as the system gives it.
settings-agents-failed = 保存できませんでした：{ $error }
# The otto-agents service, which runs the agents; the row shows whether it is
# up, with Start or Restart.
settings-agents-service = エージェントサービス
settings-agents-service-checking = 確認中…
settings-agents-service-running = 実行中
settings-agents-service-stopped = 停止中。起動するまで、Ask はどのエージェントにも接続できません。
settings-agents-service-failed = エラーで停止しました。理由は journalctl --user -u otto-agents で確認できます。
settings-agents-service-missing = 未インストール
# The system has no systemctl, so the app can't tell whether the service runs.
settings-agents-service-unmanaged = 不明：このシステムには systemctl がありません
settings-agents-start = 起動
settings-agents-restart = 再起動
# The row that opens agents.toml. Its path is shown under it.
settings-agents-file = 設定ファイル
settings-agents-none = エージェントが設定されていません
settings-agents-none-detail = { $path } に追加します。方法は Ask とエージェントのガイドにあります。
# Titles an agent's section. $id is how agents.toml and the agent's sessions
# know it, such as claude.
settings-agent-id = id：{ $id }
# The field that replaces that row while the agent is being renamed.
settings-agent-name = 名前
settings-agents-rename = 名前を変更
# The row under the list of agents, holding its Add button.
settings-agents-add = 新規エージェント
# What an agent is called until it is renamed.
settings-agents-new-name = 新規エージェント
# The program an agent runs on: Claude Code, Codex, OpenCode and so on.
settings-agent-harness = プログラム
# A harness Settings doesn't recognise, set up by its command alone.
settings-agent-harness-custom = カスタム
settings-agent-command = コマンド
# Which agent file the agent runs as: who it is and how it answers.
settings-agent-instructions = 指示
# No instructions from Otto: the harness runs as itself, Claude Code as
# Claude Code and so on.
settings-agent-instructions-default = デフォルト
settings-agent-instructions-detail = エージェントファイルは ~/.local/share/otto/plugins/<plugin>/agents/ にあります
# $name is the agent file the agent names, which wasn't found.
settings-agent-instructions-missing = { $name } という名前のエージェントファイルはありません。~/.local/share/otto/plugins/<plugin>/agents/ に置いてください
# $name is the agent file; Hermes runs it in a profile of that name, which
# Hermes has to make.
settings-agent-instructions-hermes = Hermes にはこのためのプロファイルが必要です：hermes profile create { $name } を実行してください
# The row that opens the agent file. Its path is shown under it.
settings-agent-instructions-file = 指示ファイル
settings-agent-permissions = 権限
settings-agent-permissions-deny = 常に拒否
settings-agent-permissions-ask = 毎回確認
settings-agent-permissions-allow = 常に許可
settings-agent-model = モデル
settings-agent-folder = フォルダ
# Under an agent's Folder when none is set. $path is Ask's scratch folder,
# such as ~/.local/state/otto/ask.
settings-agent-folder-unset = 未設定：セッションは一時フォルダ { $path } で開始します
settings-agent-folder-detail = エージェントはこの中のすべてを読み取れます
# The tint of an agent's cards in Ask. None keeps the plain material.
settings-agent-colour = 色
settings-agent-colour-none = なし
settings-agent-colour-red = レッド
settings-agent-colour-orange = オレンジ
settings-agent-colour-amber = アンバー
settings-agent-colour-yellow = イエロー
settings-agent-colour-lime = ライム
settings-agent-colour-green = グリーン
settings-agent-colour-teal = ティール
settings-agent-colour-cyan = シアン
settings-agent-colour-blue = ブルー
settings-agent-colour-indigo = インディゴ
settings-agent-colour-violet = バイオレット
settings-agent-colour-magenta = マゼンタ


## Settings — choices
##
## The options inside pop-up menus. Each belongs to the setting named in its
## key, so the same English word may need different translations in different
## languages depending on what it modifies.

settings-choice-light = ライト
settings-choice-dark = ダーク
settings-choice-controls-left = 左
settings-choice-controls-right = 右
settings-choice-position-bottom = 下
settings-choice-position-left = 左
settings-choice-position-right = 右
settings-choice-clickfinger = 指の本数でクリック
settings-choice-buttonareas = 隅の領域でクリック
settings-choice-accel-flat = 一定の速度
settings-choice-accel-adaptive = 動きに応じた速度
settings-choice-lid-auto = スリープ
settings-choice-lid-disable-internal = 動作を続ける
settings-choice-power-ignore = 何もしない
settings-choice-power-lock = 画面をロック
settings-choice-power-suspend = スリープ
settings-choice-power-shutdown = システム終了
settings-choice-widget-none = なし
settings-choice-widget-calendar = カレンダー
# The next two name pages whose text is in English, so they stay as written.
settings-choice-widget-cross-pad = Cross pad
settings-choice-widget-grid-pad = Grid pad
# How a background image fills the screen.
settings-choice-background-fill = 画面全体に表示
settings-choice-background-fit = 画面に合わせる
settings-choice-background-stretch = 引き伸ばして表示
settings-choice-background-center = 中央に表示
settings-choice-background-tile = 並べて表示
settings-choice-background-span = 複数のディスプレイにまたがる
# The automatic option for a theme that follows the system.
settings-choice-auto = 自動


## Settings — readouts
##
## Units shown beside a slider. $value is already formatted as a number.

settings-readout-percent = { $value }%
settings-readout-pixels = { $value } px
settings-readout-milliseconds = { $value } ミリ秒
settings-readout-seconds = { $value } 秒
# Key repeats per second.
settings-readout-per-second = { $value } 回/秒


## Files — windows

files-window-title = ファイル
# The Get Info panel's own window.
files-info-window-title = 情報


## Files — commands

files-get-info = 情報を見る
files-open-with = このアプリケーションで開く…
files-open-with-window-title = このアプリケーションで開く
files-open-with-count =
    { $count ->
       *[other] { $count } 個のファイル
    }
files-open-with-mixed = 異なる種類のファイル
files-open-with-search = Appを検索
files-open-with-default = デフォルト
files-open-with-other-apps = その他のApp
files-open-with-no-match = 一致するAppはありません
files-open-with-always = 「{ $kind }」には常にこのAppを使用
files-open-with-not-remembered = 開きましたが、選択を保存できませんでした：{ $error }
files-new-folder = 新規フォルダ
files-desk-open-in-files = ファイルで開く
# The desk's background menu: how the icons are laid out. Grid keeps them
# sorted; Free leaves each where it was dropped.
files-desk-arrange = 配置
files-desk-arrange-grid = 整列グリッド
files-desk-arrange-free = 自由配置
# Puts every icon on the desk back in sorted order.
files-desk-clean-up = 整頓
files-desk-edit-done = 完了
# The desk's overflow tile: the caption under it, and what a screen reader
# says for it. $count is how many items it holds.
files-desk-overflow-caption = その他
files-desk-overflow =
    { $count ->
       *[other] ほか { $count } 項目
    }
files-move-to-trash = ゴミ箱に入れる
# $count is always two or more; the single-item case uses files-move-to-trash.
files-move-count-to-trash =
    { $count ->
       *[other] { $count } 項目をゴミ箱に入れる
    }
files-put-back = 戻す
files-empty-trash = ゴミ箱を空にする
files-delete-immediately = すぐに削除
# $count is always two or more; the single-item case uses files-delete-immediately.
files-delete-count-immediately =
    { $count ->
       *[other] { $count } 項目をすぐに削除
    }


## Files — sidebar and columns

files-places = 場所
files-recent = 最近の項目
files-home = ホーム
files-desktop = デスクトップ
files-documents = 書類
files-downloads = ダウンロード
files-music = ミュージック
files-pictures = ピクチャ
files-videos = ビデオ
files-trash = ゴミ箱

# The Recent listing's day headings, over the run of files saved in each.
files-recent-today = 今日
files-recent-yesterday = 昨日
files-recent-this-week = 今週
files-recent-this-month = 今月
files-recent-earlier = それ以前
# フォルダを必要とするコマンド（名称変更、開く、ゴミ箱に入れる、プレビュー）を、
# 対応するフォルダのないリスト（「最近の項目」や検索結果）に使ったときに表示されます。
files-synthetic-no-action = このリストに対応するフォルダはありません。
files-recent-grid-only = 「最近の項目」はグリッドで表示されます。
files-recent-not-a-folder = 「最近の項目」はリストであり、フォルダではありません。
files-recent-no-location = 「最近の項目」には移動先の場所がありません。

# The filter strip between the header and the listing, and what it reports.
files-search-placeholder = 「{ $folder }」を絞り込む
files-search-scope-folder = このフォルダ
files-search-scope-everywhere = すべて
files-search-found =
    { $count ->
       *[other] { $count } 件の結果
    }
files-search-none = 見つかりません
files-search-no-columns = 結果に表示できる列はありません。
# Shown in place of a result count when the desktop's file indexer is not
# running. Search and Recent both go through it, so neither can answer without
# it — and an empty listing would read as "no such file" rather than as
# "nothing was able to look".
files-search-unavailable = ファイルのインデックス作成はオフです
files-search-indexing = インデックス作成中（{ $percent }%）。結果が不完全な可能性があります
files-search-indexing-paused = インデックス作成は一時停止中です。結果が不完全な可能性があります

files-preview-dimensions = { $width } × { $height }
files-preview-animation = { $width } × { $height } · { $duration }

files-column-name = 名前
files-column-size = サイズ
files-column-kind = 種類
files-column-date-modified = 変更日
# The Kind column's heading in the Trash window, where where a file came from
# matters more than what kind of file it is.
files-column-original-location = 元の場所


## Files — kinds
##
## The Kind column. These name what a file is, as a user would say it.

files-kind-folder = フォルダ
attachments-screen-region = 画面の領域
files-add-to-stash = 収集に追加
files-add-to-sidebar = サイドバーに追加
files-remove-from-sidebar = サイドバーから削除
files-sidebar-show = 「{ $place }」を表示
files-sidebar-save-failed = サイドバーを更新できませんでした: { $error }
files-kind-image = イメージ
files-kind-movie = ムービー
files-kind-audio = オーディオ
files-kind-text = テキスト
files-kind-document = 書類
files-kind-archive = アーカイブ
files-kind-application = アプリケーション


## Files — status
##
## The line under the listing. It reports what just happened; it never
## apologises and never blames.

files-loading = 読み込み中…
files-empty = 空
# The idle line: what the folder holds.
files-status-no-items = 項目なし
files-status-items =
    { $count ->
       *[other] { $count } 項目
    }
# $items is an already-formatted count from files-status-items.
files-status-items-hidden = { $items }、非表示 { $hidden } 項目
files-status-selected = { $total } 項目中 { $count } 項目を選択
files-status-opening-preview = プレビューを開いています…
files-task-copying = { $total } 件中 { $done } 件をコピー中
files-task-moving = { $total } 件中 { $done } 件を移動中
# The status bar's fuller line: $name is the file being handled right now.
files-task-progress = { $name } — { $total } 件中 { $done } 件
files-task-already-running = 操作は一度にひとつだけです — これはまだ実行中です
files-nothing-to-undo = 取り消せる操作はありません
# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undid = { $label }を取り消しました
files-undo-move = 移動
files-undo-copy = コピー
files-undo-link = リンクの作成
files-undo-delete = 削除
files-undo-rename = 名称変更
files-undo-rotate = 回転
files-undo-flip = 反転
files-turn-failed = 「{ $name }」を回転できませんでした: { $error }
# $name is a file or folder name, already wrapped in quotation marks.
files-renamed-to = 「{ $name }」に名称変更しました
files-new-folder-created = 新規フォルダ「{ $name }」
files-gone = 「{ $name }」はもうありません
files-no-such-folder = 「{ $path }」はありません
files-rename-failed = 名称変更できません：{ $error }
files-new-folder-failed = フォルダを作成できません：{ $error }
files-open-failed = そのファイルを開けません：{ $error }
files-open-app-broken = アプリの起動コマンドが正しくありません
files-open-no-app = この種類のファイルを開けるアプリがインストールされていません
files-new-window-failed = 新しいウインドウを開けません：{ $error }
files-settings-open-failed = 設定を開けません：{ $error }


## Files — the listing

files-folder-empty = このフォルダは空です。
files-trash-empty = ゴミ箱は空です。
# Opening a trashed file would launch an application on a file the user has
# thrown away; the offer is to put it back first.
files-trash-cant-open = ゴミ箱の中の項目は開けません。先に戻す必要があります。
files-trash-cant-rename = ゴミ箱の中の項目は名称変更できません。
files-folder-denied = このフォルダの中身を見る権限がありません。
files-folder-gone = このフォルダはもう存在しません。
files-folder-open-failed = このフォルダを開けませんでした：{ $error }


## Files — Get Info
##
## The panel behind Get Info. The left column is a set of field names; keep
## them short, they share a narrow column with the values beside them.

files-info-where = 場所
files-info-kind = 種類
files-info-text = テキスト
files-info-text-reading = 読み取り中…
files-info-text-words = { $count } 語
files-info-text-none = テキストなし
files-info-text-unread = 未読み取り
files-info-modified = 変更日
files-info-created = 作成日
files-info-accessed = アクセス日
files-info-owner = 所有者
files-info-links-to = リンク先
files-info-permissions = アクセス権
# Column headers over the permission checkboxes — narrower still.
files-perm-read = 読み
files-perm-write = 書き
files-perm-exec = 実行
# Row labels: who each set of permissions applies to.
files-perm-owner = 所有者
files-perm-group = グループ
files-perm-everyone = 全員


## Files — the file picker
##
## Shown to other applications through the desktop portal, so these are the
## first Otto strings many users see.

files-picker-open = 開く
files-picker-save-as = 別名で保存
files-picker-save-files = ファイルを保存
files-picker-all-files = すべてのファイル
# The label beside the name field, so it carries its colon.
files-picker-save-as-field = 名前：

# Why the Save button is refusing. Each states the situation, not the mistake.
files-save-enter-a-name = 名前を入力
files-save-name-has-slash = 名前に「/」は使えません
files-save-name-reserved = その名前は予約されています
files-save-nowhere = 保存先がありません
files-save-permission-denied = ここに保存する権限がありません

# Confirming an overwrite. $name is a file name, already in quotation marks;
# $count is always two or more.
files-replace-one = 「{ $name }」はすでに存在します。置き換えますか？
files-replace-one-detail = 置き換えると現在の内容は上書きされます。
files-replace-many = これらのファイルのうち { $count } 個はすでに存在します。置き換えますか？
files-replace-many-detail = 置き換えると現在の内容は上書きされます。
files-delete-forever-one = 「{ $name }」を完全に削除しますか？
files-delete-forever-many = { $count } 項目を完全に削除しますか？
files-delete-forever-detail = この操作は取り消せません。
files-empty-trash-confirm = ゴミ箱を空にしますか？
files-empty-trash-detail =
    { $count ->
       *[other] { $count } 項目が完全に削除されます。この操作は取り消せません。
    }


## Files — sizes
##
## Byte units. Otto counts in powers of 1000, so these are the SI units — KB,
## not KiB. Most languages keep the symbols as they are; translate only the
## spelled-out "bytes".

size-bytes =
    { $count ->
       *[other] { $count } バイト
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

files-new-folder-with-selection = 選択項目から新規フォルダ
# $count is always two or more; the single-item case uses
# files-new-folder-with-selection.
files-new-folder-with-count =
    { $count ->
       *[other] { $count } 項目から新規フォルダ
    }


## Files — command palette

# The panel opened with Ctrl+P: type a few letters of a command's name to run it.
files-palette-placeholder = コマンドを実行
files-palette-no-matches = 一致するコマンドはありません
files-palette-menu-item = コマンドパレット…
# $count is how many commands the palette is offering; announced when it opens.
files-palette-opened =
    { $count ->
       *[other] コマンドパレット、{ $count } 個のコマンド
    }

files-command-group-go = 移動
files-command-group-file = ファイル
files-command-group-edit = 編集
files-command-group-view = 表示

files-command-back = 戻る
files-command-forward = 進む
files-command-up = 上へ
files-command-go-to-path = パスへ移動
files-command-go-to-place = 場所へ移動
files-command-undo = 取り消す
files-command-select-all = すべてを選択
files-command-select-matching = 一致する項目を選択
files-command-move-to = フォルダへ移動
files-command-change-view = 表示を変更
files-command-sort-by = 並べ替え
files-command-show-hidden = 隠しファイルを表示
files-command-hide-hidden = 隠しファイルを非表示
files-command-quick-look = クイックルック
files-command-search = 検索
files-command-recognise-text = テキスト認識を実行
files-recognise-no-pictures = 読み取るテキストがありません

# The non-editable prefix the palette's field wears while an argument is being
# typed. A colon and a space are added after it.
files-command-go-to-path-prompt = パスへ移動
files-command-go-to-place-prompt = 場所へ移動
files-command-rename-prompt = 新しい名前
files-command-new-folder-prompt = 新規フォルダ名
files-command-change-view-prompt = 表示
files-command-sort-by-prompt = 並べ替え
files-command-search-prompt = 検索
files-command-select-matching-prompt = 一致する項目
files-command-move-to-prompt = 移動先
files-command-rename-many-prompt = 新しい名前

# The one-word name of what a command is asking for, shown dimmed after its
# title in the list.
files-command-arg-path = パス
files-command-arg-place = 場所
files-command-arg-name = 名前
files-command-arg-view = 表示
files-command-arg-sort = 基準
files-command-arg-query = テキスト
files-command-arg-pattern = パターン

files-view-list = リスト
files-view-grid = グリッド
files-view-columns = カラム
# Refused when a name could not belong to a file — empty, or with a slash in it.
files-name-invalid = ファイルに使える名前ではありません
files-no-pattern = パターンを入力（例：*.png）
files-nothing-matches = 「{ $pattern }」に一致する項目はありません

# Renaming a selection from one pattern — see `rename.rs` for the pattern.
files-rename-many = { $count } 項目を名称変更
# The dry run's summary line under the palette's rows.
files-rename-preview = { $total } 項目中 { $count } 項目を名称変更
files-rename-preview-unchanged = 変更はありません
files-rename-conflicts = { $count ->
   *[other] { $count } 個の名前はすでに使われています
}
files-rename-invalid = { $count ->
   *[other] { $count } 個の名前が空になります
}
files-renamed-count = { $count } 項目を名称変更しました

# Scripts in ~/.config/otto/files-scripts/; see components/otto-files/src/scripts.rs.
files-script-running = { $title }を実行中…
files-script-failed-quietly = スクリプトは理由を示さずに失敗しました
files-script-timed-out = スクリプトに時間がかかりすぎました
files-nothing-selected = 何も選択されていません
files-cant-move-into-itself = フォルダを自分自身の中には移動できません
# $count is how many entries a pattern selected.
files-selected-count =
    { $count ->
       *[other] { $count } 項目を選択
    }
files-name-taken = 「{ $name }」はすでにあります


## Files — status

files-undo-new-folder-with-selection = 選択項目から新規フォルダ


## Bar
##
## The menu bar across the top of the screen.

# The clock's format, as chrono specifiers — NOT prose. Rewrite it to the
# locale's own convention: 24-hour here, 12-hour with %p for en-US, and the
# day before the month everywhere except en-US. Do not add or remove %S:
# whether seconds show is a user setting, and it changes how often the bar
# redraws.
bar-clock-format = %-m月%-d日(%a)  %H:%M

## Top bar — battery

bar-battery-percent = バッテリー { $percent }%
bar-battery-remaining = バッテリー { $percent }% — 残り { $time }
bar-battery-charging-time = バッテリー { $percent }% — 満充電まで { $time }
bar-battery-full = バッテリー { $percent }% — 充電完了
bar-battery-charging = バッテリー { $percent }% — 充電中
bar-battery-plugged = バッテリー { $percent }% — 電源接続中、充電していません
bar-cpu-frequency = CPU 平均 { $avg } GHz、最大 { $max } GHz
bar-cpu-governor = ガバナー: { $governor }
bar-power-saver = 省電力
bar-power-balanced = バランス
bar-power-performance = パフォーマンス
bar-power-settings = 電源設定…
bar-keyboard-settings = キーボード設定…
bar-notifications-do-not-disturb = おやすみモード
bar-notifications-settings = 通知の設定…
bar-notifications-label = 通知
bar-notifications-label-dnd = 通知、おやすみモード オン
bar-keyboard-layout-label = キーボードレイアウト: { $layout }
bar-otto-menu = Otto
bar-otto-update-available = 新しいバージョンがあります…
bar-otto-about = Otto について
bar-otto-settings = 設定…
bar-otto-lock = 画面をロック
bar-otto-lock-shortcut = Ctrl+Alt+Esc
bar-otto-log-out = ログアウト
# The menu under the focused application's name in the top bar.
bar-app-minimize = 最小化
bar-app-quit = { $app } を終了
bar-logout-title = 今すぐログアウトしますか?
bar-logout-body = 先にアプリに終了を求めるので、保存していない内容を保存できます。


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
settings-not-set = 未設定
# The button that opens the file picker, and the field beside it before a file
# has been chosen.
settings-choose = 選択…
settings-no-file-chosen = ファイル未選択
settings-choose-background-image = 背景画像を選択

# The settings window's title bar. $pane is the selected pane's name.
settings-window-title = Otto 設定 — { $pane }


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
schema-screen-scale-label = ディスプレイスケール
schema-screen-scale-description = デスクトップ全体に適用される拡大率。
schema-theme-scheme-label = 配色
schema-theme-scheme-description = ライトまたはダークの配色。
schema-accent-color-label = アクセントカラー
schema-accent-color-description = ライトとダークの配色に追従するパレット名、または #RRGGBB のカラー。
schema-rounded-corners-label = 角丸
schema-rounded-corners-description = Dock、上部バー、ウインドウの装飾、デスクトップ自身のパネルに適用されます。
schema-frosting-label = すりガラス効果
schema-frosting-description = Dock、トップバー、ランチャー、デスクトップのパネルの背後にある半透明でぼかした素材。
schema-window-controls-side-label = ウインドウボタン
schema-window-controls-side-description = 閉じる・しまう・ズームのボタンをタイトルバーのどちら側に置くか。
schema-show-maximize-button-label = ズームボタン
schema-show-maximize-button-description = ウインドウのタイトルバーにズームボタンを表示します。デフォルトはオフで、タイトルバーをダブルクリックすればどちらでもズームします。
schema-font-family-label = インターフェイスフォント
schema-font-family-description = Otto自身のインターフェイスが使うフォントファミリー。
schema-desk-enabled-label = デスクトップにファイルを表示
schema-desk-enabled-description = 「デスクトップ」フォルダのファイルをウインドウの背後に表示。
schema-canvas-width-label = サイドキャンバスの幅
schema-canvas-width-description = サイドキャンバスの幅（論理ポイント）。中のものはすべてこの幅で描画されます。
schema-canvas-show-in-expose-label = Exposé にサイドキャンバスを表示
schema-canvas-show-in-expose-description = Exposé の右側にサイドキャンバスを表示します。オフにすると、Exposé を開いている間は消えます。
schema-desktop-widget-label = 背景ウィジェット
schema-desktop-widget-description = 壁紙の上、ウインドウの背後に描く全画面のページ。ewwii が必要です。
schema-topbar-show-clock-label = 日付と時刻を表示
schema-topbar-show-clock-description = 上部バーの右端の時計。
schema-topbar-clock-format-label = 時計の表示形式
schema-topbar-clock-format-description = 上部バーに表示する日付と時刻の strftime 形式。空なら言語に従います。
schema-topbar-show-app-menu-label = アプリケーションメニューを表示
schema-topbar-show-app-menu-description = 使用中のアプリのメニューを、上部バーのアプリ名の横に表示します。
schema-background-color-label = 背景色
schema-background-color-description = デスクトップの背景色。16進文字列で指定します。画像がないときのグラデーションと、画面に合わせた画像や中央に表示した画像の周囲に使われます。
schema-background-image-label = 背景画像
schema-background-image-description = デスクトップの背景画像のパス。空なら画像なし。
schema-background-mode-label = 背景の表示方法
schema-background-mode-description = 背景画像を画面にどう表示するか。
schema-background-position-x-label = 背景の横位置
schema-background-position-x-description = 切り取られた背景画像のどの部分を表示するか、小さい画像をどこに置くか。0（左）から1（右）まで。
schema-background-position-y-label = 背景の縦位置
schema-background-position-y-description = 切り取られた背景画像のどの部分を表示するか、小さい画像をどこに置くか。0（上）から1（下）まで。
schema-background-zoom-label = 背景のズーム
schema-background-zoom-description = 画面全体に表示する、または複数のディスプレイにまたがる背景画像の拡大率。1（画面をちょうど覆う）から。
schema-cursor-theme-label = カーソルテーマ
schema-cursor-theme-description = XCursorテーマの名前。
schema-cursor-size-label = カーソルサイズ
schema-cursor-size-description = 論理ピクセル単位のカーソルサイズ。
schema-icon-theme-label = アイコンテーマ
schema-icon-theme-description = アイコンテーマの名前。空なら自動検出します。
schema-gtk-theme-label = GTKテーマ
schema-gtk-theme-description = クライアントに渡すGTKテーマの名前。空なら自動検出します。
schema-locales-label = ロケール
schema-locales-description = 優先するロケール。優先度の高い順に並べます。

# --- tiling ---
schema-tiling-decoration-label = タイル表示中のウインドウの装飾
schema-tiling-decoration-description = タイル表示中のウインドウが保つ装飾の量。フロート時と同じタイトルバー、タイトルと閉じるボタンだけの文字1行分の高さのバー、あるいはバーをなくし、選択中のタイルを細い枠線で示すかを選べます。
schema-tiling-inner-gap-label = タイルの間の間隔
schema-tiling-inner-gap-description = 隣り合うタイルの間に空ける論理ピクセル。
schema-tiling-outer-gap-label = タイルの周囲の間隔
schema-tiling-outer-gap-description = タイルと画面の端の間に空ける論理ピクセル。
schema-tiling-smart-gaps-label = タイルが1つのときは間隔をなくす
schema-tiling-smart-gaps-description = タイルが1つだけのワークスペースでは間隔をまったく空けず、ウインドウが理由もなく内側に寄って見えないようにします。
schema-tiling-resize-step-label = サイズ変更の刻み
schema-tiling-resize-step-description = キーボードでの1回のサイズ変更でコンテナがどれだけ動くか。幅または高さに対する割合です。
schema-tiling-layout-duration-label = レイアウトのアニメーション
schema-tiling-layout-duration-description = レイアウトの変化にかかる秒数。ウインドウのツリーへの追加や離脱、移動、入れ替え、均等化が対象です。0なら瞬時に切り替わります。
schema-tiling-layout-bounce-label = レイアウトのバウンス
schema-tiling-layout-bounce-description = レイアウトの変化が落ち着くまでにどれだけ行き過ぎるか。0なら行き過ぎずに落ち着きます。
schema-tiling-mode-duration-label = タイル表示のアニメーション
schema-tiling-mode-duration-description = タイル表示を切り替えて各ウインドウがそれぞれのセルへ飛ぶとき、ワークスペースの並べ直しにかかる秒数。0なら瞬時に切り替わります。
schema-tiling-mode-bounce-label = タイル表示のバウンス
schema-tiling-mode-bounce-description = その並べ直しが落ち着くまでにどれだけ行き過ぎるか。

# --- dock ---
schema-dock-size-label = サイズ
schema-dock-size-description = Dockのサイズの倍率。
schema-dock-position-label = 画面上の位置
schema-dock-position-description = Dockを置く画面の端。
schema-dock-autohide-label = 自動的に隠す
schema-dock-autohide-description = ポインタが画面の端に届くまでDockを隠します。
schema-dock-magnification-label = 拡大
schema-dock-magnification-description = ポインタの下のアイコンを大きくします。
schema-dock-genie-scale-label = 拡大率
schema-dock-genie-scale-description = ポインタの下のアイコンをどれだけ大きくするか。
schema-dock-genie-span-label = 拡大の広がり
schema-dock-genie-span-description = 拡大が隣のアイコンいくつまで及ぶか。
schema-dock-colorize-icons-label = アイコンに色を付ける
schema-dock-colorize-icons-description = Dockのアイコンを単一の色で染めます。
schema-dock-colorize-color-label = アイコンの色
schema-dock-colorize-color-description = Dockのアイコンを染める色。16進文字列で指定します。
schema-dock-colorize-intensity-label = 色の強さ
schema-dock-colorize-intensity-description = 色をどれだけ強く適用するか。

# --- general ---
schema-keyboard-repeat-delay-label = リピート開始までの時間
schema-keyboard-repeat-delay-description = キーを押し続けてからリピートが始まるまでのミリ秒。
schema-keyboard-repeat-rate-label = リピート速度
schema-keyboard-repeat-rate-description = キーを押し続けている間の1秒あたりのリピート回数。

# --- input ---
schema-input-xkb-layout-label = キーボードレイアウト
schema-input-xkb-layout-description = XKBレイアウトの名前をカンマ区切りで指定します。最初の一つが開始時に有効です。空ならシステムのデフォルトを使います。
schema-input-xkb-variant-label = キーボードバリアント
schema-input-xkb-variant-description = XKBバリアントの名前をカンマ区切りで指定します。レイアウトごとに一つです。空なら各レイアウトの標準バリアントを使います。
schema-input-xkb-options-label = キーボードオプション
schema-input-xkb-options-description = XKBのオプション文字列。
schema-input-show-layout-in-bar-label = バーにレイアウトを表示
schema-input-show-layout-in-bar-description = レイアウトが複数あるとき、使用中のキーボードレイアウトを otto-bar に表示します。
schema-input-press-and-hold-accents-label = 長押しでアクセント
schema-input-press-and-hold-accents-description = e や n などの文字を長押しすると、繰り返す代わりにテキストカーソルの位置にアクセント付きの文字を表示します。
schema-input-caps-lock-dictation-label = Caps Lock で音声入力
schema-input-caps-lock-dictation-description = Caps Lock で大文字を固定する代わりに音声入力を開始・停止し、聞き取っている間はランプが点灯します。
schema-input-tap-enabled-label = タップでクリック
schema-input-tap-enabled-description = トラックパッドのタップをクリックとして扱います。
schema-input-tap-drag-enabled-label = タップでドラッグ
schema-input-tap-drag-enabled-description = タップに続けて指を置いたままにするとドラッグを始めます。
schema-input-tap-drag-lock-enabled-label = ドラッグロック
schema-input-tap-drag-lock-enabled-description = 指を一瞬離してもタップドラッグを続けます。
schema-input-touchpad-click-method-label = クリック方法
schema-input-touchpad-click-method-description = クリックを指の本数で決めるか、ボタンの領域で決めるか。
schema-input-touchpad-dwt-enabled-label = 入力中は無効
schema-input-touchpad-dwt-enabled-description = キーボードを使っている間はトラックパッドを無視します。
schema-input-touchpad-natural-scroll-enabled-label = ナチュラルなスクロール
schema-input-touchpad-natural-scroll-enabled-description = 内容が指に追従します。
schema-input-touchpad-left-handed-label = 左利き用
schema-input-touchpad-left-handed-description = 主ボタンと副ボタンを入れ替えます。
schema-input-touchpad-middle-emulation-enabled-label = 中クリックのエミュレーション
schema-input-touchpad-middle-emulation-enabled-description = 両方のボタンを同時に押すと中クリックになります。
schema-input-scroll-speed-label = スクロールの速さ
schema-input-scroll-speed-description = スクロールイベントに適用されるソフトウェア側の倍率。
schema-input-pointer-accel-speed-label = ポインタの速さ
schema-input-pointer-accel-speed-description = ポインタの加速。-1（最も遅い）から1（最も速い）まで。
schema-input-pointer-accel-profile-label = ポインタの加速
schema-input-pointer-accel-profile-description = 一定は生の速度、適応型はlibinputのカーブに従います。

# --- audio ---
schema-audio-sound-enabled-label = インターフェイスのサウンド
schema-audio-sound-enabled-description = インターフェイスの操作に音のフィードバックを鳴らします。
schema-audio-sound-theme-label = サウンドテーマ
schema-audio-sound-theme-description = XDGサウンドテーマの名前。空なら自動検出します。

# --- power_management ---
schema-power-management-manage-lid-switch-label = ふたの開閉を管理
schema-power-management-manage-lid-switch-description = ふたの扱いをlogindに任せず、Ottoが受け持ちます。
schema-power-management-on-lid-close-label = ふたを閉じたとき
schema-power-management-on-lid-close-description = ノートブックのふたを閉じたときの動作。スリープは「スリープの方法」に従います。
schema-power-management-on-power-button-label = 電源ボタンを押したとき
schema-power-management-on-power-button-description = ハードウェアの電源ボタンを押したときの動作。スリープは「スリープの方法」に従います。

# --- lock ---
schema-lock-locker-command-label = ロック画面のコマンド
schema-lock-locker-command-description = セッションをロックするために起動するロッカー。
schema-lock-locker-args-label = ロック画面の引数
schema-lock-locker-args-description = ロッカーに渡す引数。
schema-lock-on-suspend-label = スリープ時にロック
schema-lock-on-suspend-description = コンピュータがサスペンドする前に画面をロックし、復帰時にロック画面が表示されるようにします。

# --- login ---
schema-login-greeter-command-label = グリーターのコマンド
schema-login-greeter-command-description = ログインモードで起動するグリーター。
schema-login-greeter-args-label = グリーターの引数
schema-login-greeter-args-description = グリーターに渡す引数。

# --- search ---
schema-search-folders-label = インデックス対象のフォルダ
schema-search-folders-description = ファイルインデックスが中身ごと調べるフォルダ。~ はホームフォルダです。
schema-search-skip-code-repositories-label = コードリポジトリを除外
schema-search-skip-code-repositories-description = 中に .git フォルダがあるフォルダを除外します。
schema-search-index-removable-drives-label = リムーバブルドライブを検索
schema-search-index-removable-drives-description = USB メモリなどのドライブを、接続中はインデックスに含めます。

# --- rendering ---
schema-rendering-renderer-label = レンダラー
schema-rendering-renderer-description = ログイン画面から開始したセッションでOttoが描画に使うGPU API。ウインドウ内のセッションでは常にOpenGLを使用します。

# --- appswitcher ---
schema-appswitcher-follow-cursor-label = スイッチャーがポインタに追従
schema-appswitcher-follow-cursor-description = ポインタのある出力にAppスイッチャーを表示します。
schema-appswitcher-colorize-icons-label = スイッチャーのアイコンに色を付ける
schema-appswitcher-colorize-icons-description = Dockのアイコンの色をAppスイッチャーにも及ぼします。Dockの色付けがオフのあいだは何もしません。


## Late additions

# The auto-detect entry in a theme pop-up, offered when no theme is set.
settings-choice-automatic = 自動
settings-choice-system-language = システムの言語


## Accent colour names
##
## The named accents Otto offers. Colour names, translated the way the
## platform names colours — not invented.

settings-choice-accent-blue = ブルー
settings-choice-accent-purple = パープル
settings-choice-accent-pink = ピンク
settings-choice-accent-red = レッド
settings-choice-accent-orange = オレンジ
settings-choice-accent-yellow = イエロー
settings-choice-accent-green = グリーン
settings-choice-accent-mint = ミント
settings-choice-accent-teal = ティール
settings-choice-accent-cyan = シアン
settings-choice-accent-indigo = インディゴ
settings-choice-accent-brown = ブラウン
settings-choice-accent-graphite = グラファイト
# A workspace nobody has named, in the switcher and expose. `number` counts
# from 1. Follow the platform's own word for a virtual desktop.
workspace-numbered = ワークスペース { $number }


## Launcher

# What the search field says when empty. It names the mode, because the
# launcher has three and the field is the only thing that says which is up.
launcher-search-everything = Appとウインドウを検索…
launcher-search-apps = Appを検索…
launcher-search-windows = ウインドウを検索…
# What is typed matched nothing.
launcher-no-results = 結果なし
# Ask mode: what is typed is a request for an AI agent, not a search.
launcher-search-ask = エージェントに質問…
# Ask mode, with an agent picked from the list: the empty field says whose
# request it is. { $agent } is the agent's name.
launcher-search-ask-agent = @{ $agent } に質問…
# Ask mode, once a request has been sent: the empty field takes the next one.
launcher-search-ask-more = 続けて質問…
# Agents mode: what is typed narrows the list of agent sessions to pick one
# to open.
launcher-search-agents = エージェントセッションを検索…
# Agents mode: a session in the list. Its title, when it has none yet.
launcher-agents-untitled = 名称未設定のセッション
# Agents mode: what a session in the list is doing, before its folder.
launcher-agents-idle = 待機中
launcher-agents-done = 完了
launcher-agents-working = 作業中
launcher-agents-needs-input = 回答待ち
launcher-agents-error = 失敗
launcher-agents-none = エージェントセッションはまだありません
canvas-sessions-heading = エージェント
stash-drop-invite = ここにファイルをドロップして収集に追加
# Ask mode: the files that go with a request, under it in the log, or above
# the field before it is sent. { $files } is their names, comma-separated.
# Ask mode, while an existing session is being opened to continue it.
launcher-ask-opening = セッションを開いています…
launcher-ask-loading = 会話を読み込んでいます…
# The session is going to its terminal window.
launcher-ask-handing-over = ターミナルで続けます…
launcher-ask-handing-over-busy = 実行中の処理を終えてから、ターミナルで続けます…
# The terminal window's title, as the dock shows it.
launcher-ask-window-title = Ask：@{ $agent }：{ $title }
launcher-ask-window-title-agent = Ask：@{ $agent }
launcher-ask-window-title-plain = Ask：{ $title }
launcher-ask-window-title-bare = Ask
# Ask mode: the last line of the log above the field, saying what the agent is
# doing now.
launcher-ask-starting = { $agent } を起動しています…
launcher-ask-starting-agent = エージェントを起動しています…
launcher-ask-thinking = 考えています…
launcher-ask-writing = 書いています…
launcher-ask-running = { $tool } を実行しています…
launcher-ask-working = 作業しています…
launcher-ask-sending = 次のメッセージを送信しています…
# The agent asked for permission; its answers are the rows under the field.
launcher-ask-waiting = 下での回答を待っています
# Ask mode: the line under the status naming the agent and the mode it is in.
# The agent is shown as a handle, like "@Claude"; the mode's name follows in a
# pill of its own, and the hint after it, only when the agent has more than one
# mode. Keep the hint's brackets: they hold it apart from the mode.
launcher-ask-agent = @{ $agent }
launcher-ask-mode-hint = (Shift+Tab で切り替え)
# Ask mode: a tool call the agent made, in the log. { $tool } is the command or
# file, as the agent names it.
launcher-ask-step-running = ▸ { $tool }
launcher-ask-step-done = ✓ { $tool }
launcher-ask-step-failed = ✗ { $tool }
launcher-ask-step-denied = 拒否：{ $tool }
# Ask mode: under a request in the log, what became of it.
launcher-ask-queued = 順番待ち
launcher-ask-cancelled = キャンセル済み
launcher-ask-failed = 失敗：{ $error }
# Ask mode, when the agent service is not running to take a request.
launcher-ask-unreachable = エージェントサービスが実行されていません
# Ask mode: the agent asked the person something (a choice, a value, a link to
# open). The rows under the field are the answers; these are their labels.
launcher-input-yes = はい
launcher-input-no = いいえ
launcher-input-continue = 続ける
launcher-input-skip = この質問をスキップ
launcher-input-decline = 回答しない
launcher-input-open-link = リンクを開く
# Sends a request that only asked to open a link.
launcher-input-done = 完了
launcher-input-send = 回答を送信
# Beside an option the agent suggests.
launcher-input-suggested = おすすめ
# What the empty field says while it takes the answer.
launcher-input-type-answer = 回答…
launcher-input-type-number = 数値…
launcher-input-type-other = または自分で回答…
# In the log, above a question when the agent asked several.
launcher-input-progress = 質問 { $current }/{ $total }
# In the log, a question already answered, and its answer.
launcher-input-answer = { $question }：{ $answer }
launcher-input-skipped = スキップ済み
# In the log, under a request nobody answered the usual way.
launcher-input-declined = 回答を辞退
launcher-input-dismissed = 閉じられました
launcher-input-unanswered = 未回答
# In the log, under a question, when the answer typed can’t be taken.
launcher-input-error-empty = 回答が必要です
launcher-input-error-number = 数値である必要があります
launcher-input-error-integer = 整数である必要があります
launcher-input-error-min = { $min } 以上である必要があります
launcher-input-error-max = { $max } 以下である必要があります
launcher-input-error-short = { $min } 文字以上必要です
launcher-input-error-long = { $max } 文字までです
launcher-input-error-pick-min = { $min } 個以上の選択が必要です
launcher-input-error-pick-max = 選択できるのは { $max } 個までです

# The badge on a result row, saying what kind of thing it is. Very short —
# it sits in a small pill beside the result.
launcher-badge-app = App
launcher-badge-window = ウインドウ
launcher-badge-calc = 計算


## Agent service

## The dialog otto-agents puts up when an agent asks to use a tool. The
## sentence is composed by the service and drawn by the islands.

# { $agent } is the agent's name; { $action } one of the phrases below.
agents-permission-title = { $agent } が{ $action }を求めています
# What the tool does, by kind. Each completes "{ $agent } wants to …".
agents-permission-read = ファイルの読み取り
agents-permission-edit = ファイルの編集
agents-permission-delete = ファイルの削除
agents-permission-move = ファイルの移動
agents-permission-search = 検索
agents-permission-execute = コマンドの実行
agents-permission-fetch = ウェブからの取得
agents-permission-switch-mode = 動作の変更
agents-permission-tool = ツールの使用
# The dialog's body: the session's folder, as ~/… when it is under home.
agents-permission-in-folder = { $folder } 内
# The dialog's own words for the answer buttons, chosen by the option's kind
# rather than the agent's label, which the agent could word misleadingly.
agents-permission-allow = 許可
agents-permission-allow-always = 常に許可
agents-permission-reject = 拒否
agents-permission-reject-always = 許可しない
# The button that hands the question to the Ask window instead.
agents-permission-open-in-ask = Ask で開く
# The same button for a session started in Preview about a file: the
# question opens there, beside the file. Use the app's name as in its menu entry.
agents-permission-open-in-preview = Studio で開く


## Emoji picker

# What the search field says when empty.
emoji-search = 絵文字を検索…
# Shown in the grid when nothing matches what was typed.
emoji-no-results = 絵文字が見つかりません
# The section and tab titles. These are Unicode's own category names, and
# the CLDR translations of them are the reference where one exists.
emoji-group-recent = 最近使った項目
emoji-group-smileys = スマイリーと感情
emoji-group-people = 人と身体
emoji-group-nature = 動物と自然
emoji-group-food = 食べ物と飲み物
emoji-group-travel = 旅行と場所
emoji-group-activities = アクティビティ
emoji-group-objects = オブジェクト
emoji-group-symbols = 記号
emoji-group-flags = 旗


## Login, lock and authentication
##
## The greeter, the lock screen, and the panel both of them draw. Text that
## arrives from PAM or greetd at runtime is not here: those localise
## themselves, and restating them would be guessing at another program's words.
# Button under the login/lock card, offered only while the fingerprint reader
# is being waited on: it abandons the finger and asks for a password instead.
# The button sizes itself to the text, but it sits on a card 380pt wide — keep
# it to roughly 20 characters so it does not overhang.
auth-enter-password = パスワードを入力

# Stands in for the person's name above the field when nobody has been
# identified yet — the greeter before a username is typed. Drawn 22pt bold and
# centred on a 380pt card; two or three words at most.
auth-sign-in = サインイン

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
greeter-prompt-username = ユーザ名

# Label above the input field once a password is what is being asked for.
# Replaces the username label in the same place, same width.
greeter-prompt-password = パスワード

# Label above the field during the pause between the username being submitted
# and the login service asking its first question. It replaces the prompt, so
# it must fit the same one-line slot. Ends in an ellipsis: work is in progress.
greeter-prompt-authenticating = 認証中…

# Status line under the field: the login service (greetd) could not be reached
# or stopped responding mid-login. { $error } is the operating system's own
# error text and arrives in English. The line is clipped, not wrapped, so keep
# the part before the error short.
greeter-error-service-unavailable = ログインサービスを利用できません：{ $error }

# Status line under the field: the login service closed the connection while a
# login was in progress. The screen has returned to the username field.
greeter-error-service-gone = ログインサービスがいなくなりました

# Status line under the field: the session was asked to start and the login
# screen is still here several seconds later, so the session did not launch.
# { $session } is the session's own name from its .desktop file ("Otto",
# "GNOME") and is never translated.
greeter-error-session-did-not-start = { $session } は起動しませんでした

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the session starts. One short line.
greeter-status-authenticated = 認証されました

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
greeter-status-place-finger = リーダーに指を置いてください

# As above, for a swipe reader rather than one you rest a finger on.
greeter-status-swipe-finger = リーダーで指をスライドしてください

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names, in the middle of the sentence
# — reorder the line freely, but keep it to the same one clipped line. The
# lock screen says the same thing in lock-status-*-named-finger; the two are
# separate keys because the two screens are separate places.
greeter-status-place-named-finger = リーダーに{ $finger }を置いてください
greeter-status-swipe-named-finger = リーダーで{ $finger }をスライドしてください

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
greeter-status-no-match = 指紋を認識できませんでした

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
greeter-status-waiting-for-reader = 指紋リーダーを待っています…

# Replaces the input field entirely once the login has succeeded and the
# session is being launched. Centred on the card, one short line.
greeter-status-starting-session = セッションを開始しています…

# Status line under the field: the system refused the suspend request from the
# login screen (a policy decision, not a failure). One short line.
greeter-power-suspend-denied = スリープは許可されていません

# As above, for the restart request.
greeter-power-restart-denied = 再起動は許可されていません

# As above, for the shut down request.
greeter-power-shutdown-denied = システム終了は許可されていません

# Status line under the field: the suspend request could not be run at all —
# the system tool behind it is missing or failed to launch. One short line.
greeter-power-suspend-failed = スリープできませんでした

# As above, for the restart request.
greeter-power-restart-failed = 再起動できませんでした

# As above, for the shut down request.
greeter-power-shutdown-failed = システム終了できませんでした

### otto-lock — the lock screen shown over a running session.
### Everything here is drawn on the unlock card, centred on each screen.
### The card is narrow: the prompt sits above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field on the lock screen. Also the fallback when the
# authentication stack asks a question with no readable text of its own.
# One line, above a field roughly 20 characters wide — one or two words.
lock-prompt-password = パスワード

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the screen unlocks. One short line.
lock-status-authenticated = 認証されました

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
lock-status-place-finger = リーダーに指を置いてください

# As above, for a swipe reader rather than one you rest a finger on.
lock-status-swipe-finger = リーダーで指をスライドしてください

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names below, in the middle of the
# sentence — reorder the line freely, but keep it to the same one clipped line.
lock-status-place-named-finger = リーダーに{ $finger }を置いてください
lock-status-swipe-named-finger = リーダーで{ $finger }をスライドしてください

# The ten fingers a fingerprint reader can ask for by name, as they appear
# inside the two lines above and nowhere else. Lower case, no article: the
# sentence supplies it. If the local grammar needs an article or a possessive
# glued to the name, move it out of the sentence and into these instead.
auth-finger-left-thumb = 左の親指
auth-finger-left-index = 左の人差し指
auth-finger-left-middle = 左の中指
auth-finger-left-ring = 左の薬指
auth-finger-left-little = 左の小指
auth-finger-right-thumb = 右の親指
auth-finger-right-index = 右の人差し指
auth-finger-right-middle = 右の中指
auth-finger-right-ring = 右の薬指
auth-finger-right-little = 右の小指

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
lock-status-no-match = 指紋を認識できませんでした

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
lock-status-waiting-for-reader = 指紋リーダーを待っています…

# Status line under the field: the lock screen could not work out whose
# session it is locking, so there is no account to authenticate against.
# Rare, and not recoverable from the lock screen. One line.
lock-error-no-user = 認証するユーザがいません

# Status line under the field: the authentication stack stopped answering
# part-way through an attempt. The card offers another try afterwards.
lock-error-service-failed = 認証サービスが応答しませんでした

# Status line under the field: the account name of the locked session cannot
# be used for authentication (it contains something the stack rejects).
lock-error-invalid-user = ユーザ名が無効です

# Status line under the field: the authentication stack could not be started
# at all, so no password can be checked.
lock-error-unavailable = 認証を利用できません

# Status line under the field: an attempt failed and the authentication stack
# gave no reason. { $status } is its numeric result code, shown so a support
# request has something to quote; do not translate it.
lock-error-auth-failed = 認証されませんでした（{ $status }）

# Status line under the field: the system refused the suspend request from the
# lock screen (a policy decision, not a failure). One short line.
lock-power-suspend-denied = スリープは許可されていません

# As above, for the restart request.
lock-power-restart-denied = 再起動は許可されていません

# As above, for the shut down request.
lock-power-shutdown-denied = システム終了は許可されていません

# Status line under the field: the suspend request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
# The line is clipped, not wrapped, so keep the part before the error short.
lock-power-suspend-failed = スリープできません：{ $error }

# As above, for the restart request.
lock-power-restart-failed = 再起動できません：{ $error }

# As above, for the shut down request.
lock-power-shutdown-failed = システム終了できません：{ $error }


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
peek-fact-kind = 種類
# Column heading for the file's size on disk. Max ~12 characters.
peek-fact-size = サイズ
# Column heading for an image's or a video's pixel dimensions. Max ~12 characters.
peek-fact-dimensions = 寸法
# Column heading for a video's or an audio track's running time. Max ~12 characters.
peek-fact-duration = 長さ
# Column heading for an image's total pixel count, in megapixels. Max ~12 characters.
peek-fact-pixels = 画素数
# Column heading for a PDF's page count. Max ~12 characters.
peek-fact-pages = ページ数
# Column heading for a PDF's document title, taken from the document itself.
# Max ~12 characters.
peek-fact-title = タイトル
# Column heading for a song's performer, from its ID3 tags. Max ~12 characters.
peek-fact-artist = アーティスト
# Column heading for a song's album, from its ID3 tags. Max ~12 characters.
peek-fact-album = アルバム
# Column heading for a song's year of release, from its ID3 tags. Max ~12 characters.
peek-fact-year = 年

# Subtitle of the card for a file that is zero bytes long. Shown under the
# file's name in place of its type.
peek-empty-file = 空のファイル
# Subtitle for an image with too many pixels to decode safely. Its real
# dimensions are still listed below it.
peek-image-too-large = 大きすぎてプレビューできません
# The value beside "Pixels" on that card. $count is a whole number of
# megapixels.
peek-megapixels = { $count } メガピクセル
# Subtitle for a PDF when no page rasteriser is installed. $packages is a
# comma-separated list of package names — pdftoppm's package and so on — and
# is not translated. Wraps to two lines if it has to.
peek-pdf-install-rasteriser = ページを表示するには次のいずれかをインストール：{ $packages }
# パネルのタイトル帯の隅に出る、PDF の何ページ目かの表示。
# $page と $pages は整数。幅がとても狭いので数文字に収める。
peek-page-of = { $page } / { $pages }


## Preview — chat

# The chat field beside a file in Preview, before anything is typed.
# $name is the file's name.
preview-chat-placeholder = { $name } について質問
# Shown in the empty chat beside a file, until something is asked.
preview-chat-empty = このファイルについてエージェントに質問したり、変更を頼んだりできます。
# Over the chat field in Preview, when marks drawn on the file will go with
# the next message. $marks lists their numbers ("1, 2"); $count is how many.
preview-chat-marks = { $count ->
   *[other] マーク { $marks } をメッセージと一緒に送ります
}


## Peek — listings
##
## A folder or an archive is previewed as a list of what is inside, with one
## summary line under it.

# Summary line for a folder with nothing in it.
peek-empty-folder = 空のフォルダ
# Summary line for a folder or archive: how many entries it holds. Hidden
# entries are counted.
peek-item-count =
    { $count ->
       *[other] { $count } 項目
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
peek-error-not-previewable = これはプレビューできる種類のファイルではありません
# The file's metadata could not be read.
peek-error-stat-file = ファイルの情報を取得できません：{ $error }
# The file's bytes could not be read. Also used by the text previewer.
peek-error-read-file = ファイルを読み込めません：{ $error }
# The file cannot be rewound, so it cannot be identified and then read.
peek-error-not-seekable = このファイルはシークできません
# The worker refused to parse the file because it could not confine itself
# first. Parsing an untrusted file uncontained is not something Otto does.
peek-error-sandbox = プレビューアをサンドボックスに入れられません：{ $error }

# Image previewer.
peek-error-read-image = イメージを読み込めません：{ $error }
# The bytes are an image format this build has no decoder for.
peek-error-image-unsupported = このビルドではデコードできないイメージです
peek-error-image-no-size = イメージがサイズを報告しません
peek-error-image-decode = イメージをデコードできませんでした：{ $error }
peek-error-image-readback = デコードしたイメージを読み戻せませんでした

# SVG previewer. "the drawing" means the SVG, as distinct from a photograph.
peek-error-read-drawing = ベクター画像を読み込めません：{ $error }
peek-error-drawing-parse = ベクター画像を解析できませんでした
peek-error-drawing-surface = 描画先のサーフェスがありません
peek-error-drawing-readback = ベクター画像を読み戻せませんでした

# Text previewer: the bytes are not text in UTF-8 or in Latin-1.
peek-error-not-text = このファイルはOttoが読めるどの符号化のテキストでもありません

# PDF previewer.
peek-error-read-document = 書類を読み込めません：{ $error }
peek-error-page-readback = レンダリングしたページを読み取れませんでした

# Folder listing.
peek-error-read-folder = フォルダを読み込めません

## The worker process itself failed. "the previewer" is the separate program
## that parses the file; a person never sees it by name anywhere else, so
## describing it as "the previewer" rather than naming it is deliberate.

peek-error-previewer-missing = プレビューアが見つかりません：{ $error }
peek-error-previewer-start = プレビューアを起動できません：{ $error }
peek-error-previewer-no-output = プレビューアは何も出力しませんでした
peek-error-previewer-unreadable = プレビューアが読み取れないものを出力しました
peek-error-previewer-failed = プレビューアが止まりました：{ $error }
# The worker was still going after the deadline and was killed.
peek-error-timeout = このファイルはプレビューに時間がかかりすぎました

## Islands
##
## The dynamic island: the small dark bubble at the top of the screen that
## grows into a notification card, and the permission dialogs the portal
## raises through it. Space is very tight — a card is about 320 px wide and
## 64 px tall, drawn at 9–13 px.


## Islands — notification card

islands-music-elsewhere = 別のデバイスで再生中
islands-dictation = 聞き取り中…
islands-dictation-sending = 送信中…
islands-dictation-needs-model = 音声入力にはモデルが必要です
islands-dictation-needs-model-body = クリックして設定でダウンロード

# The button that dismisses a notification card. Drawn inside a fixed 40 px
# column at 9 px, so it must fit in roughly 7 characters — a shorter word is
# better than a truer one here.
islands-close = 閉じる

# Age of a notification, shown at the bottom right of its card. Under a
# minute old.
islands-elapsed-just-now = たった今
# Age of a notification between one minute and an hour old. $count is whole
# minutes. English abbreviates hard ("5m ago") because there is no room for
# more; keep it to about 7 characters.
islands-elapsed-minutes = { $count }分前
# Age of a notification an hour or more old. $count is whole hours. Same
# width constraint as above.
islands-elapsed-hours = { $count }時間前


## Islands — permission dialogs
##
## Default button labels for a dialog raised by the desktop portal — screen
## sharing, file access. An application may supply its own labels instead, in
## which case these are not used. Buttons are side by side and narrow: one
## word each.

# Grants the request outright, when the dialog asks nothing else.
islands-dialog-allow = 許可
# Grants the request when the dialog also asks the person to choose something
# — which screen to share, for instance — so it carries them onward rather
# than simply consenting.
islands-dialog-continue = 続ける
# Refuses the request.
islands-dialog-deny = 拒否


## Islands — agents' questions
##
## An agent (Claude, say) asking the person something: one question a page,
## with the options as rows beneath it. The dialog owns these words, not the
## agent — only the question and its options come from the agent itself.
## Buttons sit side by side and narrow: one word each.

# Sends the answers back to the agent, on the last (or only) question.
islands-dialog-answer = 回答
# Leaves every question unanswered and lets the agent carry on without them.
islands-dialog-skip = スキップ
# Goes on to the next question, keeping what has been picked so far. Shown in
# the place of "Answer" until the last question.
islands-dialog-next = 次へ
# Goes back to the question before. A small button at the top-left corner; the
# chevron pointing back is drawn, so the word alone belongs here.
islands-dialog-back = 戻る
# Which question of how many this is: a caption on its own line between the
# options and the buttons, shown whenever there is more than one question.
islands-dialog-page = { $current } / { $total }
# Under a question that takes any number of answers, where the rows are
# toggles rather than a single choice. No full stop: it is a hint, not a
# sentence of instructions.
islands-dialog-multi-hint = 該当するものをすべて選択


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
a11y-app-running = 起動中
a11y-app-not-running = 起動していません
# The panel that appears while the switch-application keys are held.
a11y-app-switcher = Appスイッチャー
# The list of open windows shown by the overview.
a11y-windows = ウインドウ
# The strip of workspaces shown by the overview.
a11y-workspaces = ワークスペース
# A window that reports no title of its own.
a11y-untitled-window = 名称未設定のウインドウ
# The bar across the top of the screen.
a11y-menu-bar = メニューバー
# The right-hand end of the bar, holding the clock and the tray icons.
a11y-status = ステータス
# A tray icon whose application gave it no name of its own. $number
# counts from 1, left to right.
a11y-tray-item = トレイ項目 { $number }
# The stack of notification islands.
a11y-notifications = 通知
# The sidebar of Settings, listing its panes.
a11y-categories = カテゴリ
a11y-search-settings = 設定を検索
# The launcher's list of matches for what has been typed.
a11y-results = 結果
# Names the Settings pane when no pane is selected.
a11y-settings = 設定
# Quick Look's contents, when it is showing something with no pages.
a11y-preview = プレビュー
a11y-preview-page = プレビュー、{ $pages } ページ中 { $page } ページ
a11y-preview-pages = プレビュー、{ $pages } ページ
# Said of a preview that shows only the beginning of a long file.
a11y-preview-shortened = プレビュー、短縮表示

## The Photos view

files-view-photos = 写真
files-photos-day = { $month }{ $day }日（{ $weekday }）
files-photos-day-year = { $year }年{ $month }{ $day }日（{ $weekday }）
files-photos-undated = 日付なし
files-photos-other = その他のファイル
files-photos-summary = { $images }、{ $folders }
files-photos-images =
    { $count ->
       *[other] { $count } 枚の画像
    }
files-photos-folders =
    { $count ->
       *[other] { $count } 個のフォルダ
    }

files-weekday-sun = 日
files-weekday-mon = 月
files-weekday-tue = 火
files-weekday-wed = 水
files-weekday-thu = 木
files-weekday-fri = 金
files-weekday-sat = 土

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
files-photos-folders-title = フォルダ
files-photos-group-day = 日ごとにグループ化
files-photos-group-month = 月ごとにグループ化
files-photos-group-none = グループ化しない
files-photos-info-kind = { $format } 画像
files-photos-info-copied = コピーしました
files-photos-info-dimensions = サイズ
files-photos-info-modified = 変更日
files-photos-info-taken = 撮影日
files-photos-info-where = 場所
files-photos-info-camera = カメラ
files-photos-info-lens = レンズ
files-photos-info-exposure = 露出
files-photos-info-location = 撮影地
files-photos-info-many =
    { $count ->
       *[other] { $count } 項目
    }


## otto-authorize — the panel that asks for the password before a sensitive setting changes.
## The reason line is composed by Otto from the setting and the value asked for; { $value } is the program or options, quoted.

authorize-cancel = キャンセル
authorize-error-failed = 認証に失敗しました
authorize-path-in = { $name }（{ $dir } 内）
polkit-unknown-program = 不明なプログラム

## Settings › Privacy: what apps were allowed, read from xdg-permission-store.

settings-pane-notifications = 通知
notifications-do-not-disturb = おやすみモード
notifications-do-not-disturb-detail = 新しい通知は開かずにそのままスタックに入ります（緊急のものを除く）
notifications-show-in-top-bar = トップバーに表示
notifications-show-in-top-bar-detail = おやすみモードをオン・オフできるメニュー付きのベル
notifications-group-apps = アプリ
notifications-apps-none = まだ通知を送ったアプリはありません
notifications-delivery-banners = バナー
notifications-delivery-stack-only = スタックのみ
notifications-delivery-off = オフ

privacy-applies-to-unsandboxed = サンドボックス外のすべてのアプリに適用
privacy-app-unsandboxed = サンドボックス外のアプリ
privacy-decision-allow = 許可
privacy-decision-ask = 確認する
privacy-decision-deny = 許可しない
privacy-forget = 削除
privacy-group-screen = 画面共有
privacy-reading = 読み込み中…
privacy-remembered-by = { $desktop } が記憶
privacy-remote-desktop = マウスとキーボードを操作し、画面を見る
privacy-reset = リセット
privacy-screencast = 画面を録画
privacy-screencast-monitor = 画面 { $screen } を録画
privacy-screencast-window = ウインドウを録画
privacy-screen-none = 画面共有を許可したと記憶されているアプリはありません
privacy-screenshot = スクリーンショットを撮る
privacy-screenshot-allowed = 確認なしでスクリーンショットを撮る
privacy-screenshot-denied = スクリーンショットは許可されていません
privacy-store-unavailable = アプリへの許可を読み込めません
privacy-store-unavailable-detail = 権限ストア（xdg-desktop-portal の xdg-permission-store）を利用できません
settings-pane-privacy = プライバシー

screencast-picker-remember = { $app } 用に記憶する

## Users pane

settings-pane-account = ユーザ
settings-account-picture = 画像
settings-account-picture-detail = ログイン画面とロック画面に表示されます
settings-account-choose-picture = 画像を選択
settings-account-picture-unreadable = このファイルは Otto で読み込める画像ではありません
settings-account-full-name = フルネーム
settings-account-name = アカウント名
settings-account-type = アカウントの種類
settings-account-type-administrator = 管理者
settings-account-type-standard = 通常
settings-account-no-accountsservice = ここでは変更できません: AccountsService が実行されていません
settings-account-not-permitted = システムがこの変更を許可しませんでした
settings-group-password = パスワード
settings-account-current-password = 現在のパスワード
settings-account-new-password = 新しいパスワード
settings-account-confirm-password = 新しいパスワードを確認
settings-account-change-password = パスワードを変更
settings-account-change-password-ellipsis = パスワードを変更…
settings-account-password-detail = ログイン、画面のロック解除、変更の承認に使用します
settings-account-password-changing = パスワードを変更しています…
settings-account-password-changed = パスワードを変更しました
settings-account-password-missing = 現在のパスワードと新しいパスワードを入力してください
settings-account-password-mismatch = 新しいパスワードが一致しません
settings-account-password-same = 新しいパスワードが現在のものと同じです
settings-account-password-wrong-current = 現在のパスワードが正しくありません
settings-account-password-failed = パスワードを変更できませんでした
settings-account-reset-password-ellipsis = パスワードをリセット…
settings-account-reset-detail = このアカウントに新しいパスワードを設定します
settings-account-working = システムを待っています…
settings-users-you = { $kind } · あなた
settings-users-reset-title = { $name } のパスワードをリセット
settings-users-reset-action = パスワードをリセット
settings-users-add-title = ユーザを追加
settings-users-add-action = ユーザを追加
settings-users-delete-title = { $name } を削除しますか?
settings-users-delete-body = このユーザはログインできなくなります。ホームフォルダは残ります。
settings-users-delete-action = ユーザを削除
settings-users-invalid-name = アカウント名は英小文字で始まり、a–z、0–9、- と _ のみ使用できます
settings-users-name-taken = その名前のアカウントはすでにあります
settings-users-password-missing = アカウントのパスワードを入力してください

## 設定 › 音声入力

settings-pane-dictation = 音声入力
settings-dictation-intro = 話した言葉をこのコンピュータ上で認識し、テキストフィールドに入力します。ランチャーでは Ctrl+D、ほかのアプリでは Ctrl+Alt+M で音声入力できます。テキストフィールドにフォーカスがないときは、言葉は Ask に送られます。
settings-dictation-model = モデル
settings-dictation-model-missing = { $name } はまだダウンロードされていません（{ $size }）。ダウンロードすると音声入力を始められます。
settings-dictation-models = モデル
settings-dictation-models-checking = 確認中…
settings-dictation-models-unavailable = 音声サービス otto-stt がインストールされていないか、起動しませんでした。
settings-dictation-download = ダウンロード
settings-dictation-cancel = キャンセル
settings-dictation-use = 使用
settings-dictation-remove = 削除
settings-dictation-show = 表示
settings-dictation-hide = 隠す
settings-dictation-more-models = ほかのモデル（{ $count }）
settings-dictation-fewer-models = 表示を減らす
settings-dictation-more-models-detail = ほかの言語向け、またはより大きく正確なモデル。
settings-dictation-in-use = 使用中
settings-dictation-downloading = ダウンロード中… { $done } / { $total }
settings-dictation-download-failed = ダウンロードが完了しませんでした: { $error }
settings-dictation-language = 言語
settings-dictation-language-auto = 自動
settings-dictation-language-detail = 話す言語。複数の言語に対応したモデルは、自動にすると言語を判別します。
settings-dictation-sounds = サウンド
settings-dictation-sounds-detail = マイクがオンになるときとオフになるときに音を鳴らします
settings-dictation-caps-lock = Caps Lock で音声入力
settings-dictation-caps-lock-detail = Caps Lock で大文字を固定する代わりに音声入力を開始・停止します。音声入力が聞き取っている間はランプが点灯します
settings-dictation-caps-lock-remapped = キーボードオプションで Caps Lock に別の役割が割り当てられているため、そのままになります
settings-dictation-autostart = ログイン時に音声入力を起動
settings-dictation-autostart-detail = トップバーと同じく、セッションと一緒に otto-dictate を起動します。次回のログインから有効になります

## Studio — menus and the keyboard shortcuts sheet

studio-menu-file = ファイル
studio-menu-edit = 編集
studio-menu-marks = マーク
studio-menu-view = 表示
studio-menu-help = ヘルプ
studio-close = ウインドウを閉じる
studio-undo = 取り消す
studio-redo = やり直す
studio-copy = コピー
studio-select-all = すべてを選択
studio-pen = エージェントに示す
studio-show-marks = マークを表示
studio-delete-mark = 最後のマークを削除
studio-zoom-in = 拡大
studio-zoom-out = 縮小
studio-zoom-fit = ウインドウに合わせる
studio-previous-page = 前のページ
studio-next-page = 次のページ
studio-sidebar = ページを表示
studio-chat = チャットを表示
studio-shortcuts = キーボードショートカット
studio-sheet-document = 書類
studio-sheet-chat = チャット
studio-sheet-scroll = スクロール
studio-sheet-page = 次の画面
studio-sheet-ends = 先頭と末尾
studio-sheet-zoom-pointer = ポインタ位置でズーム
studio-sheet-stop = ペンを置く
studio-sheet-send = 送信
studio-sheet-dictate = 音声入力
studio-sheet-stop-agent = エージェントを停止
studio-sheet-to-document = 書類に戻る
studio-sheet-cmd = Cmd は Ctrl と同じように使えます
# Toggle: the strip of tools that fill in and mark up a PDF, written into
# the file itself.
studio-markup = マークアップツール
# Writes a PDF's form and markup changes over the file.
studio-save = 保存
# Saves the PDF under another name or in another folder, and carries on with that file.
studio-save-as = 別名で保存…
# The save dialog's title.
studio-save-as-title = コピーを保存
studio-open-title = Studio で開く
studio-open-filter-all = 画像と書類
studio-open-filter-pictures = 画像
studio-pick-hint = 開くファイルを選んでください
# The line under the file's name in the header: how many pages it has.
studio-subtitle-pages = { $count } ページ
# The same line, while the file holds changes not yet saved.
studio-subtitle-edited = 編集済み
# Asked when a window with unsaved changes is closed. $name is the file's name.
studio-close-title = 「{ $name }」の変更を保存しますか?
studio-close-body = 保存しないと、変更内容は失われます。
studio-close-discard = 保存しない
studio-close-cancel = キャンセル
# Asked when saving would replace changes made to the file by another app
# since it was opened. $name is the file's name.
studio-changed-title = 「{ $name }」はディスク上で変更されました
studio-changed-body = 保存すると、ほかの場所で加えられた変更が置き換えられます。
# Saves over the file anyway, replacing the changes made elsewhere.
studio-changed-overwrite = それでも保存
# Shown when a PDF's changes couldn't be written; the reason follows on its
# own line. $name is the file's name.
studio-save-failed-title = 「{ $name }」を保存できませんでした
studio-save-failed-body = 変更を残すには、別の場所にコピーを保存します。
# Deletes the highlight, drawing, text or signature selected on the page.
studio-delete-selection = 選択部分を削除
studio-sheet-next-field = 次のフォームフィールド
# The card a signature is drawn on, once, before it is placed on a PDF.
studio-signature-title = 署名を描く
studio-signature-hint = 線の上に署名
studio-signature-clear = 消去
studio-signature-cancel = キャンセル
studio-signature-done = 完了
studio-menu-markup = マークアップ
studio-markup-select = 選択
studio-markup-highlight = ハイライト
studio-markup-underline = 下線
studio-markup-strike-out = 取り消し線
studio-markup-draw = 描画
studio-markup-text = テキスト
studio-markup-signature = 署名
studio-new-signature = 新しい署名を描く…
studio-signature-from-photo = 写真を撮る…
studio-manage-signatures = 署名を管理…
studio-signature-row = 署名 { $number }
studio-photo-title = 写真から署名
studio-photo-hint = 白い紙に署名して、カメラに向けてください。
studio-photo-asking = カメラの使用を確認中…
studio-photo-starting = カメラを起動中…
studio-photo-no-camera = カメラが見つかりません
studio-photo-refused = Studio はカメラを使用できません
studio-photo-failed = カメラが停止しました
studio-photo-picture-failed = その画像を開けませんでした
studio-photo-result-empty = ここに署名が表示されます
studio-photo-contrast = コントラスト
studio-photo-choose = 画像を選択…
studio-photo-use = 使用
studio-photo-open-title = 署名の画像を選択
studio-manage-title = 署名
studio-manage-empty = 署名はまだありません
studio-manage-delete = 削除

## Network: the top bar's indicator, its password dialog, and the Settings pane

settings-pane-network = ネットワーク
settings-network-reading = ネットワークを読み込み中…
settings-network-unavailable = NetworkManager が動作していません
settings-network-unavailable-detail = Otto は NetworkManager を通じてネットワークを表示・変更します。NetworkManager を起動するか、使用中のネットワークサービスのツールを使います。
settings-network-wifi = Wi-Fi
settings-network-wifi-hard-blocked = コンピュータのワイヤレススイッチでオフ
settings-network-wifi-soft-blocked = 機内モードでオフ。Wi-Fi をオンにすると解除されます。
settings-network-current = ネットワーク
settings-network-not-connected = 未接続
settings-show-network = 上部バーにネットワークの状況を表示
settings-show-sound = 上部バーにサウンドを表示
settings-group-network-status = 状況
settings-group-network-known = 既知のネットワーク
settings-network-kind-wifi = Wi-Fi
settings-network-kind-ethernet = Ethernet
settings-network-kind-vpn = VPN
settings-network-state-connected = 接続済み
settings-network-state-connecting = 接続中…
settings-network-state-disconnecting = 接続解除中…
settings-network-state-disconnected = 未接続
settings-network-state-unplugged = ケーブル未接続
settings-network-state-off = オフ
settings-network-state-failed = 接続できませんでした
settings-network-ipv4 = IPv4 アドレス
settings-network-router = ルーター
settings-network-dns = DNS サーバ
settings-network-ipv6 = IPv6 アドレス
settings-network-hardware-address = ハードウェアアドレス
settings-network-limited = 接続済みですが、インターネットに届きません。ブラウザでログインページが待っている可能性があります。
settings-network-known-none = 保存済みのネットワークはありません
settings-network-known-detail = 自動接続
settings-network-known-in-use = 使用中 · 自動接続
settings-network-forget = 削除
settings-group-network-connection = 接続
settings-network-signal = 信号
settings-network-signal-weak = 弱い
settings-network-signal-fair = 普通
settings-network-signal-good = 良好
settings-network-signal-excellent = 非常に良好
settings-network-band = 帯域
settings-network-band-value = { $band }、チャンネル { $channel }
settings-network-link-rate = リンク速度
settings-network-security = セキュリティ
settings-network-security-open = なし
settings-network-security-wpa2 = WPA2 パーソナル
settings-network-security-wpa3 = WPA3 パーソナル
settings-network-security-enterprise = WPA エンタープライズ
settings-network-bssid = アクセスポイント
settings-group-network-tcpip = TCP/IP — { $name }
settings-group-network-options = オプション — { $name }
settings-network-mac-wifi = プライベート Wi-Fi アドレス
settings-network-mac-wired = プライベートアドレス
settings-network-mac-off = オフ
settings-network-mac-stable = このネットワークで固定
settings-network-mac-random = 定期的に変更
settings-network-mac-unset = デフォルト
settings-network-mac-preserve = デバイスのまま
settings-network-mac-detail = 次回の接続から有効になります
settings-network-metered = 従量制接続
settings-network-metered-detail = 対応するアプリは大きなダウンロードを控えます
settings-network-metered-auto = 自動
settings-network-metered-on = オン
settings-network-metered-off = オフ
settings-network-metered-now = 従量制
settings-network-metered-yes = はい
settings-network-metered-guessed = はい (推定)
settings-network-password = パスワード
settings-network-password-show = 表示…
settings-network-password-detail = 表示するか、QR コードで共有します
settings-network-password-reading = パスワードを読み込み中…
settings-network-password-not-stored = このネットワークにはパスワードが保存されていないため、表示できません
settings-network-password-enterprise = このネットワークはアカウントでサインインするため、共有するパスワードがありません
settings-network-password-denied = このネットワークのパスワードを読む権限がありません
settings-network-share-body = スマートフォンのカメラをコードに向けると、このネットワークに接続できます。
settings-network-share-open = このネットワークにはパスワードがありません。スマートフォンのカメラをコードに向けると接続できます。
settings-network-share-too-long = 名前とパスワードが長すぎてコードに収まりません。
settings-network-share-done = 完了
settings-network-settings-for = 設定の対象
settings-network-configure-ipv4 = IPv4 の構成
settings-network-configure-ipv6 = IPv6 の構成
settings-network-method-dhcp = 自動（DHCP）
settings-network-method-auto = 自動
settings-network-method-dhcp-only = 自動（DHCP のみ）
settings-network-method-manual = 手入力
settings-network-method-link-local = リンクローカルのみ
settings-network-method-shared = この接続を共有
settings-network-method-off = 切
settings-network-router-v6 = IPv6 ルーター
settings-network-address-detail-v4 = プレフィックス付き（例：192.168.1.20/24）
settings-network-address-detail-v6 = プレフィックス付き（例：fd00::20/64）
settings-group-network-dns = DNS
settings-network-dns-auto = DNS を自動取得
settings-network-dns-auto-detail = ネットワークが提供するサーバにも問い合わせる
settings-network-dns-detail = 最初に問い合わせます。複数はカンマで区切ります。
settings-network-dns-search = 検索ドメイン
settings-network-dns-search-detail = ドットのない名前に付加。~ドメインは経路指定のみ。
settings-network-dns-in-use = 使用中のサーバ
settings-network-changes = 変更
settings-network-revert = 元に戻す
settings-network-apply = 適用
settings-network-unsaved = まだ適用されていません
settings-network-applying = 適用中…
settings-network-apply-failed = NetworkManager が変更を拒否しました：{ $reason }
settings-network-error-no-address = { $family } は「手入力」ですが、アドレスがありません。
settings-network-error-bad-address = { $family }：「{ $value }」はプレフィックス付きのアドレスではありません。
settings-network-error-bad-router = { $family }：「{ $value }」はルーターのアドレスではありません。
settings-network-error-address-v4 = IPv4 アドレスがまだ完成していません。
settings-network-error-address-v6 = IPv6 アドレスがまだ完成していません。
settings-network-error-bad-dns = 「{ $value }」は DNS サーバのアドレスではありません。
settings-network-error-bad-domain = 「{ $value }」はドメイン名ではありません。
settings-network-ethernet-no-profile = 有線接続はまだ保存されていません。ケーブルを差し込むと NetworkManager が作成します。
settings-group-network-vpn = VPN
settings-network-vpn-none = VPN 接続はありません
settings-network-vpn-add = VPN を追加
settings-network-vpn-add-detail = WireGuard の .conf または OpenVPN の .ovpn ファイル
settings-network-vpn-import = 読み込む…
settings-network-vpn-import-title = VPN を読み込む
settings-network-vpn-import-filter = VPN 構成
settings-network-vpn-import-unknown = 読み込めるのは WireGuard の .conf と OpenVPN の .ovpn ファイルだけです
settings-network-vpn-import-failed = 読み込まれませんでした：{ $reason }
settings-network-vpn-import-no-nmcli = 読み込まれませんでした：nmcli がインストールされていません
bar-network-wifi = Wi-Fi
bar-network-wifi-hard-blocked = Wi-Fi — ワイヤレススイッチでオフ
bar-network-wifi-soft-blocked = 機内モードでオフ
bar-network-connecting = { $name } — 接続中…
bar-network-secured = 保護
bar-network-joining = 接続中…
bar-network-join-failed = 接続できませんでした
bar-network-none-found = ネットワークが見つかりません
bar-network-other = ほかのネットワーク
bar-network-ethernet-connected = Ethernet — 接続済み
bar-network-ethernet-connecting = Ethernet — 接続中…
bar-network-ethernet-unplugged = Ethernet — ケーブル未接続
bar-network-ethernet-disconnected = Ethernet — 未接続
bar-network-disconnect = 「{ $name }」から接続解除
bar-network-settings = ネットワーク設定…
bar-network-join-other = ほかのネットワークに接続…
bar-network-ethernet-connected-speed = Ethernet — 接続済み、{ $speed }
bar-network-channel = チャンネル { $channel }

## Top bar — sound
##
## The speaker in the top bar and the menu under it.

# Captions over the menu's groups: where sound plays, where it is recorded
# from, and the apps playing.
bar-sound-output = 出力
bar-sound-input = 入力
bar-sound-apps = アプリ
# Screen-reader names of the sliders. $app is an app's name, e.g. Firefox.
bar-sound-output-volume = 出力音量
bar-sound-input-volume = 入力音量
bar-sound-app-volume = { $app } の音量
# Screen-reader names of the round mute buttons beside the sliders.
bar-sound-mute-output = 出力を消音
bar-sound-mute-input = 入力を消音
bar-sound-mute-app = { $app } を消音
bar-sound-app-output-default = デフォルト
bar-sound-app-follow-default = デフォルトに従う
bar-sound-app-output = { $app } の出力先
# Beside each output and input, in the shortcut column: what kind of device
# it is. Virtual is one made in software, such as a mix or an effect.
bar-sound-kind-bluetooth = Bluetooth
bar-sound-kind-usb = USB
bar-sound-kind-hdmi = HDMI
bar-sound-kind-virtual = 仮想
bar-sound-kind-built-in = 内蔵
bar-sound-kind-airplay = AirPlay
# The menu's last row, which opens the Mixer app.
bar-sound-open-mixer = ミキサーを開く…
bar-sound-recording = 録音中
bar-sound-recording-stop-dictation = 音声入力を停止
bar-sound-recording-dictation-settings = 音声入力の設定…
# What a screen reader calls the indicator. $percent is a whole number and
# $device the output's name.
bar-sound-label = サウンド、{ $percent }%、{ $device }
bar-sound-label-muted = サウンド消音中、{ $device }
bar-sound-label-none = サウンド、出力なし
bar-sound-label-recording = マイクを使用中: { $apps }
bar-join-title = 「{ $name }」に接続
bar-join-body = この Wi-Fi ネットワークのパスワードを入力します。
bar-join-body-wep = この Wi-Fi ネットワークの WEP キーを入力します。
bar-join-body-retry = パスワードが受け付けられませんでした。もう一度入力します。
bar-join-hidden-title = 非公開ネットワークに接続
bar-join-hidden-body = ネットワーク名とセキュリティの種類を入力します。
bar-join-name = ネットワーク名
bar-join-password = パスワード
bar-join-show-password = パスワードを表示
bar-join-security-none = なし
bar-join-cancel = キャンセル
bar-join-join = 接続
bar-network-label-disconnected = ネットワーク：未接続
bar-network-label-off = ネットワーク：Wi-Fi オフ
bar-network-label-hard-blocked = ネットワーク：ワイヤレススイッチで Wi-Fi オフ
bar-network-label-connecting = ネットワーク：接続中
bar-network-label-wired = ネットワーク：有線で接続済み
bar-network-label-wifi = Wi-Fi：{ $name } に接続済み、信号は{ $signal }
bar-network-label-limited = { $state }、インターネットなし
bar-network-signal-weak = 弱い
bar-network-signal-fair = 普通
bar-network-signal-good = 良好
bar-network-signal-excellent = 非常に良好
schema-topbar-show-network-label = ネットワークの状況を表示
schema-topbar-show-network-description = 上部バーの Wi-Fi と有線のインジケータ。ネットワークに接続するメニュー付き。NetworkManager が動作している場合に表示されます。
schema-topbar-show-sound-label = サウンドを表示
schema-topbar-show-sound-description = 上部バーのスピーカー。音量、出力と入力、再生中のアプリを扱うメニュー付き。PipeWire が動作している場合に表示されます。
schema-topbar-show-notifications-label = 通知を表示
schema-topbar-show-notifications-description = 上部バーのベル。おやすみモードと通知の設定を扱うメニュー付き。
schema-notifications-do-not-disturb-label = おやすみモード
schema-notifications-do-not-disturb-description = 新しい通知は開かずにスタックに入ります。緊急のものは除きます。

## otto-mixer: the PipeWire graph as a patchbay (Graph), and the sound
## server's rate and buffer size (Engine). A card is about 220 px wide; the
## toolbar and the banner share one line with their buttons.

audio-title = ミキサー
audio-window-title = Otto ミキサー — { $pane }
audio-pane-graph = グラフ
audio-pane-engine = エンジン
audio-no-server-title = サウンドサーバが動作していません
audio-no-server-body = PipeWire が起動すると、すぐにミキサーが接続されます。
audio-no-server-start = PipeWire を起動
audio-graph-empty = このフィルタでは表示するものがありません
audio-filter-audio = オーディオ
audio-filter-midi = MIDI
audio-filter-video = ビデオ
# Zooms the canvas so every card is in view.
audio-fit = 全体を表示
# The toolbar's key to the wires: solid ones are kept by the audio service.
audio-legend-saved = 保存済み
audio-legend-unsaved = 未保存
# Headings over the canvas's default columns.
audio-column-sources = ソース
audio-column-between = エフェクトと仮想装置
audio-column-destinations = 出力先
audio-column-midi-video = MIDI とビデオ
# The title bar's readout of the engine, e.g. "48 kHz · 256 · 5.3 ms".
audio-readout = { $rate } · { $frames } · { $ms } ms
# Saves every link on the canvas so the audio service puts them back.
audio-save-routing = ルーティングを保存
# On the selected wire.
audio-save-link = リンクを保存
audio-forget-link = 保存を解除
audio-remove-link = 削除
audio-service-down = オーディオサービスがオフの間は、保存したリンクは保持されません。
audio-service-start = サービスを起動
# The sidebar's foot: whether the audio service is keeping saved links.
audio-service-on = オーディオサービスは実行中です
audio-service-off = オーディオサービスはオフです
# What a card stands for, under its name.
audio-role-playing = サウンドを再生
audio-role-recording = 録音
audio-role-output-device = 出力装置
audio-role-input-device = 入力装置
audio-role-virtual-output = 仮想出力
audio-role-virtual-input = 仮想入力
audio-role-airplay = AirPlay スピーカー
audio-role-duplex = 入出力
audio-role-midi = MIDI
audio-role-video = ビデオ
audio-role-other = その他
# A folded row with more channels than fit, e.g. "8 channels".
audio-channels = { $count } チャンネル
# A sink's monitor ports folded into one row, e.g. "Monitor FL FR".
audio-monitor = モニタ { $channels }
audio-state-running = 実行中
audio-state-idle = アイドル
audio-state-suspended = サスペンド
audio-state-error = エラー
audio-state-creating = 起動中
audio-detail-app = アプリ
audio-detail-class = メディアクラス
audio-detail-state = 状態
# How saved links name this node across plugs and restarts.
audio-detail-identity = 保存名
# Over the details panel's name.
audio-detail-selected = 選択中
audio-detail-format = フォーマット
audio-detail-latency = レイテンシ
audio-detail-delay = 遅延
# A channel count in the format, e.g. "F32 · 48 kHz · 2 ch".
audio-detail-channels = { $count } ch
audio-detail-links = リンク
audio-detail-no-links = リンクなし
# A connection the audio service keeps.
audio-detail-saved = 保存済み
# Saves one connection, from the details panel.
audio-save = 保存
# Connections past the ones listed, e.g. "3 more".
audio-detail-more-links = ほか { $count } 件
# The node's raw PipeWire properties, folded away, e.g. "Properties (42)".
audio-detail-properties-count = プロパティ（{ $count }）
audio-engine-title = エンジン
audio-engine-rate = サンプルレート
audio-engine-rate-auto = { $rate }（エンジンが選択）
audio-engine-rate-forced = { $rate }（ここで設定）
# Lets the engine pick the value itself.
audio-engine-auto = 自動
# A sample rate, e.g. "48 kHz" or "44.1 kHz".
audio-khz = { $value } kHz
audio-engine-quantum = バッファサイズ
# Under the buffer tiles, e.g. "Default 1024, from 32 to 2048 frames".
audio-engine-quantum-range-short = デフォルト { $default }、{ $min }〜{ $max } フレーム
audio-engine-intro = サウンドサーバが動作する頻度と、1回に処理するサウンドの量です。
audio-engine-latency-now = 現在のレイテンシ
# e.g. "256 frames at 48000 Hz"
audio-engine-frames-at = { $rate } Hz で { $frames } フレーム
# A value forced in this app rather than left to the engine.
audio-engine-set-here = ここで設定
audio-engine-rate-note = ほかのレートのストリームはリサンプリングされます。
# Milliseconds, alone after a large number, and with one.
audio-ms = ms
audio-ms-value = { $ms } ms
# A rate in a tight control, e.g. "48k" or "44.1k".
audio-khz-short = { $value }k
audio-engine-reset = リセット
audio-engine-note = 変更はすぐに適用されます。サウンドサーバが再起動すると、オーディオサービスが設定を戻します。
audio-pane-devices = 装置
audio-devices-title = 装置
audio-devices-intro = 変更はすぐに適用され、サウンドサーバに記憶されます。
audio-devices-empty = サウンド装置がありません
# Row labels on a device's card.
audio-devices-profile = プロファイル
audio-devices-codec = コーデック
audio-devices-output-port = 出力ポート
audio-devices-input-port = 入力ポート
# Where the device's volume is set: on its own hardware mixer, or in software.
audio-devices-volume = 音量の調整
audio-devices-volume-hardware = ハードウェア
audio-devices-volume-software = ソフトウェア
# When output and input differ, e.g. "Output: Hardware · Input: Software".
audio-devices-volume-output = 出力：{ $control }
audio-devices-volume-input = 入力：{ $control }
# A port with nothing plugged in, e.g. "Headphones (unplugged)".
audio-devices-unplugged = { $port }（未接続）
# Under a Bluetooth device's codecs.
audio-devices-codec-note = コーデックを切り替えると、サウンドが一瞬途切れます。
# Beside a device's name: the channels it records and plays now, e.g. "2 in · 2 out".
audio-devices-inputs = 入力 { $count }
audio-devices-outputs = 出力 { $count }
# Beside a device's name when its profile is Off.
audio-devices-off = オフ
# What a device is, under its name.
audio-devices-kind-bluetooth = Bluetooth 装置
audio-devices-kind-bluetooth-headphones = Bluetooth ヘッドフォン
audio-devices-kind-bluetooth-headset = Bluetooth ヘッドセット
audio-devices-kind-bluetooth-speaker = Bluetooth スピーカー
audio-devices-kind-usb = USB オーディオ
audio-devices-kind-built-in = 内蔵オーディオ
audio-devices-kind-other = サウンドカード

# The AirPlay speakers card under the device cards: a switch that has the
# audio service look for AirPlay speakers on the network.
audio-airplay-title = AirPlay スピーカー
audio-airplay-intro = ネットワーク上の AirPlay スピーカーやレシーバーで再生します。
audio-airplay-service-down = AirPlay スピーカーはオーディオサービスの動作中にのみ表示されます。
# { $package } is a package name, such as pipewire-zeroconf.
audio-airplay-missing-module = AirPlay には { $package } が必要ですが、インストールされていません。
# The command is typed as is; keep it untranslated.
audio-airplay-missing-avahi = AirPlay がスピーカーを見つけるには Avahi が必要です。有効にするには: systemctl enable --now avahi-daemon
audio-airplay-searching = ネットワーク上のスピーカーを検索中…
# Beside a speaker that's playing now; the others say audio-airplay-tag.
audio-airplay-playing = 再生中
audio-airplay-tag = AirPlay
audio-airplay-delay = AirPlay スピーカーの音は約 2 秒遅れるため、ビデオとは同期しません。
# The value of the Delay fact in the Graph's details panel.
audio-airplay-delay-short = 約 2 秒（ネットワーク経由）

## otto-mixer — Virtual devices: outputs, inputs and loopbacks the audio
## service makes. The cards are about 260 px wide; the form's labels sit in a
## column of about 78 px.

audio-pane-virtual = 仮想装置
audio-virtual-title = 仮想装置
audio-virtual-intro = オーディオサービスが作成する出力、入力、ループバック。アプリからはほかの装置と同じように見えます。
audio-virtual-service-down = 仮想装置はオーディオサービスの動作中にのみ存在します。
audio-virtual-new-heading = 新しい仮想装置
audio-virtual-name = 名前
# Greyed out in the empty name field.
audio-virtual-name-placeholder = 配信用ミックス、通話用入力…
audio-virtual-kind = 種類
audio-virtual-channels = チャンネル
audio-virtual-add = 追加
audio-virtual-kind-output = 出力
audio-virtual-kind-input = 入力
# Plays what reaches its input straight out of its output.
audio-virtual-kind-loopback = ループバック
audio-virtual-about-output = アプリはスピーカーと同じようにここへ再生します。再生された音はモニタから出て、ほかのアプリで録音できます。
audio-virtual-about-input = アプリはマイクと同じようにここから録音します。グラフで何でもここにリンクできます。
audio-virtual-about-loopback = 入力をそのまま出力へ渡します。最初はリンクされていないので、グラフで両側をリンクします。
# Channel layouts. 5.1 and 7.1 are surround layouts; keep the numbers.
audio-virtual-mono = モノラル
audio-virtual-stereo = ステレオ
audio-virtual-quad = クアッド
audio-virtual-surround-51 = 5.1
audio-virtual-surround-71 = 7.1
audio-virtual-made-heading = 装置
audio-virtual-none = 仮想装置はまだありません
# Under a device's name, e.g. "Output · Stereo".
audio-virtual-card-kind = { $kind } · { $channels }
# The service runs but the device has not appeared yet.
audio-virtual-state-waiting = 作成中
audio-virtual-state-no-service = オーディオサービスの起動時に作成されます
audio-virtual-rename = 名前を変更
audio-virtual-remove = 削除
audio-virtual-save-name = 保存
audio-virtual-cancel = キャンセル
# Example devices the offscreen preview shows when none are saved.
audio-virtual-sample-output = 配信用ミックス
audio-virtual-sample-input = 通話用入力
audio-virtual-sample-loopback = マイクモニタ

# The Graph section's view switch, in its toolbar: cards and wires, a grid
# of sources against destinations, or one row per path the sound takes.
audio-view-patchbay = パッチベイ
audio-view-matrix = マトリクス
audio-view-lanes = レーン
# The matrix's top-left corner: rows are where sound comes from, columns
# where it goes.
audio-matrix-corner = 送り元 ↓ · 送り先 →
# Over the Lanes view, which shows links but does not make them.
audio-lanes-note = 各レーンは、音が始まる場所から終わる場所までをたどります。リンクはパッチベイかマトリクスで行います。
audio-lanes-empty = このフィルタではリンクがありません
## otto-mixer — Effects: equalisers, limiters, compressors and noise
## suppression the audio service hosts, each sitting on a device. The list
## beside the editor is about 230 px wide; band cards are about 130 px wide.

audio-pane-effects = エフェクト
audio-effects-service-down = エフェクトはオーディオサービスの動作中にのみ存在します。
# List headings, shown in small capitals.
audio-effects-outputs = 出力エフェクト
audio-effects-inputs = 入力エフェクト
audio-effects-none = まだありません
audio-effects-new = 新規エフェクト
# Under an effect's name in the list, e.g. "Equaliser · Headphones".
audio-effects-caption = { $kind } · { $place }
# The list caption of an effect that is switched off.
audio-effects-caption-off = { $caption } · オフ
# Where an effect that sits on another effect is, e.g. "after Headphone EQ".
audio-effects-after = { $name } の後
audio-effects-kind-equaliser = イコライザ
audio-effects-kind-limiter = リミッタ
audio-effects-kind-compressor = コンプレッサ
audio-effects-kind-noise = ノイズ抑制
audio-effects-about-equaliser = 最大 10 バンド、または AutoEQ のヘッドフォンプロファイルで音を整えます。
audio-effects-about-limiter = ピークを上限以下に抑え、設定した音量より大きくならないようにします。
audio-effects-about-compressor = 大きな部分と小さな部分の差をならし、安定して聴けるようにします。
audio-effects-about-noise = 声から背景ノイズを取り除きます。マイク用です。
audio-effects-kind-voice = 音声クリーンアップ
audio-effects-about-voice = スピーカーの音を取り除き、相手に自分の声が返らないようにします。選べば、一定のノイズ、キーボードの打鍵音、低いうなり、音量のむらも整えます。マイク用です。
audio-effects-kind-speaker = スピーカー補正
audio-effects-about-speaker = インパルス応答ファイルでスピーカーを調整します。ノートパソコンのメーカーが行うスピーカーチューニングと同じものです。先に低音をカットすることもできます。
# A kind whose plugin is missing, in the new effect form. $package is a
# distribution package name; keep it as it is.
audio-effects-missing = { $package } が必要ですが、インストールされていません
# Over an effect whose plugin is missing.
audio-effects-missing-made = このエフェクトには { $package } が必要ですが、インストールされていないため、オーディオサービスは作成できません。
audio-effects-new-heading = 新しいエフェクト
# Whether the effect is for what plays (output) or what is recorded (input).
audio-effects-side = 対象
audio-effects-side-output = 出力
audio-effects-side-input = 入力
# The device the new effect sits on.
audio-effects-device = 装置
audio-effects-no-device = 装置なし
audio-effects-add = エフェクトを追加
audio-effects-cancel = キャンセル
# Beside the switch that turns the effect on and off.
audio-effects-on = オン
audio-effects-remove = 削除
audio-effects-import = 読み込む
# The equaliser's preset pop-up, showing the preset last applied.
audio-effects-preset-custom = カスタム
audio-effects-preset-flat = フラット
audio-effects-preset-import = AutoEQ ファイルを読み込む…
# A preset imported from an AutoEQ file named after the headphones.
audio-effects-preset-autoeq = { $name } (AutoEQ)
audio-effects-import-title = AutoEQ プロファイルを読み込む
# File dialog filters.
audio-effects-import-filter = AutoEQ プロファイル (ParametricEQ.txt)
audio-effects-import-all = すべてのファイル
audio-effects-imported = { $count } バンドを読み込みました。
audio-effects-imported-skipped = { $count } バンドを読み込みました。{ $skipped } 個のフィルタは除外しました。
audio-effects-import-failed = このファイルは AutoEQ の ParametricEQ プロファイルではありません。
audio-effects-import-unreadable = このファイルを読み込めませんでした。
# The first step of the chain line when nothing plays through the effect.
audio-effects-chain-no-apps = アプリなし
# Heading of the frequency response curve, in small capitals.
audio-effects-response = 周波数特性
# The gain applied before the bands.
audio-effects-preamp = プリアンプ
audio-effects-band = バンド { $number }
audio-effects-band-low-shelf = ローシェルフ
audio-effects-band-peak = ピーク
audio-effects-band-high-shelf = ハイシェルフ
audio-effects-band-low-pass = ローパス
audio-effects-band-high-pass = ハイパス
# Band card rows: frequency, gain and Q (the band's width). Keep them short.
audio-effects-freq = 周波数
audio-effects-gain = ゲイン
audio-effects-q = Q
audio-effects-add-band = バンドを追加
audio-effects-hint = カーブ上の点をドラッグするとバンドが移動し、点の上でスクロールすると幅が変わります。値を横にドラッグすると値が変わります。変更はすぐに音に反映されます。
# Units. $value is already formatted, with its sign.
audio-effects-db = { $value } dB
audio-effects-hz = { $value } Hz
audio-effects-khz = { $value } kHz
audio-effects-seconds = { $value } s
# A compression ratio, e.g. "4.0:1".
audio-effects-ratio = { $value }:1
audio-effects-percent = { $value } %
audio-effects-param-input-gain = 入力ゲイン
audio-effects-param-limit = 上限
audio-effects-param-release = リリース
audio-effects-param-threshold = スレッショルド
audio-effects-param-ratio = レシオ
audio-effects-param-attack = アタック
audio-effects-param-knee = ニー
audio-effects-param-makeup = メイクアップゲイン
# How sure noise suppression must be that it hears a voice before it lets
# sound through.
audio-effects-param-voice-threshold = 音声のしきい値
# How long sound keeps going through after the voice stops.
audio-effects-param-grace = ホールド
audio-effects-param-strength = 強さ
audio-effects-param-rumble = 低いうなりを除去
audio-effects-param-auto-gain = 音量をそろえる
audio-effects-param-clicks = キーボードの打鍵音
audio-effects-level-in = マイク
audio-effects-level-out = クリーン後
audio-effects-listen = 試聴
audio-effects-listen-hint = ヘッドホンを使ってください。マイクが自分の音を拾います
# Noise suppression's Cleaned row: whether it lets the mic through.
audio-effects-gate-open = マイクオン
audio-effects-gate-closed = ミュート中
# Tips under the noise suppression and voice cleanup controls.
audio-effects-hint-strength = 声が加工されたように聞こえるなら、下げると部屋の音が少し戻ります。
audio-effects-hint-threshold = 話していると判断してマイクを開くまでの確かさです。黙った状態で、「クリーン後」が「ミュート中」になるまで上げてください。話し始めが切れるなら下げます。
audio-effects-hint-grace = 話し終えてからマイクが開いたままの時間です。語尾が切れるなら上げてください。
audio-effects-hint-cleaned = 灰色の部分が、取り除かれた音です。
# Example effects the offscreen preview shows when none are saved.
audio-effects-sample-eq = ヘッドフォン EQ
audio-effects-sample-mic = マイクのノイズ除去
audio-effects-sample-preset = WH-1000XM5 (AutoEQ)
# Speaker correction: the impulse response file it plays through, and
# Choose File… to pick one.
audio-effects-impulse = インパルス応答
audio-effects-impulse-none = まだありません。音はそのまま通ります
audio-effects-choose-file = ファイルを選択…
audio-effects-impulse-title = インパルス応答を選択
# File dialog filter.
audio-effects-impulse-filter = インパルス応答 (.irs, .wav, .flac)
audio-effects-impulse-failed = このインパルス応答をコピーできませんでした。
# $file is the impulse response's file name.
audio-effects-impulse-gone = { $file } が Otto のデータフォルダにないため、オーディオサービスはこのエフェクトを作成できません。ファイルをもう一度選択してください。
# A switch and a frequency slider: sound below the frequency is cut.
audio-effects-param-highpass = 低音カット
audio-effects-param-output-gain = 出力ゲイン
# Importing an EasyEffects output preset into a speaker correction.
audio-effects-import-easyeffects = EasyEffects プリセットを読み込む…
audio-effects-easyeffects-title = EasyEffects プリセットを読み込む
# File dialog filter.
audio-effects-easyeffects-filter = EasyEffects プリセット (.json)
audio-effects-easyeffects-failed = このファイルはコンボルバーを含む EasyEffects の出力プリセットではありません。
# $file is the impulse response the preset names.
audio-effects-easyeffects-find-kernel = プリセットのインパルス応答 { $file } が同じ場所にありません。選択すると読み込みが完了します。
audio-effects-easyeffects-stopped = 読み込みを中止しました。プリセットにはインパルス応答が必要です。
audio-effects-easyeffects-imported = { $file } でプリセットを読み込みました。
audio-effects-easyeffects-imported-limiter = { $file } でプリセットを読み込み、後ろにリミッタを追加しました。
# $imported is one of the two lines above; $skipped lists the preset's
# effects this one doesn't do, from the names below.
audio-effects-easyeffects-skipped = { $imported }{ $skipped } は読み込みませんでした。
audio-effects-ee-bass-enhancer = ベースエンハンサー
audio-effects-ee-multiband-compressor = マルチバンドコンプレッサ
audio-effects-ee-stereo-tools = ステレオツール
audio-effects-ee-limiter = リミッタ
audio-effects-ee-filter = フィルタ

audio-pane-mixer = ミキサー
audio-pane-status = 状態
audio-sidebar-advanced = 詳細
audio-status-line-on = オーディオサービス: オン
audio-status-line-off = オーディオサービス: オフ
audio-status-short-device-missing = { $device } が接続されていません
audio-status-short-no-output = { $app } の出力先がありません
audio-status-short-dropouts = { $device } で音切れ
audio-status-short-clipping = { $name } がクリップしています
audio-status-line-more = { $first } +{ $count }
audio-kind-hdmi = HDMI
audio-kind-virtual = 仮想
audio-mixer-title = ミキサー
audio-mixer-intro = どこで鳴っているか、音量、使っているアプリ。
audio-mixer-service-down = アプリのルールと通話中に音を下げる機能は、オーディオサービスの実行中のみ働きます。
audio-mixer-outputs = 出力
audio-mixer-apps = 再生中のアプリ
audio-mixer-inputs = 入力
audio-mixer-calls-heading = 通話中
audio-mixer-no-tuning = 調整なし
audio-mixer-tuning-off = { $name }（オフ）
audio-mixer-used-by = 使用中: { $apps }
audio-mixer-not-used = ここから録音しているアプリはありません
audio-mixer-no-outputs = 出力が見つかりません
audio-mixer-no-inputs = 入力が見つかりません
audio-mixer-nothing-playing = いまは何も再生していません。
audio-mixer-follow-default = デフォルトに従う
audio-mixer-default-output = デフォルト（{ $name }）
audio-mixer-always-here = { $app } を常にここで再生
audio-mixer-calls-lower = アプリがマイクを使うとき、ほかのアプリの音量を下げる:
audio-status-title = 状態
audio-effects-not-in-use = 未使用
audio-devices-details = プロファイル、コーデック、ポート
audio-devices-sound = サウンド
audio-devices-sound-intro = この出力で再生するすべてのアプリの聞こえ方。
audio-devices-tuning = 調整
audio-devices-compare = 比較
audio-devices-loudness = ラウドネス
audio-devices-protect = クリップを防ぐ
audio-devices-tuning-none = なし
audio-devices-tuning-edit = 編集…
audio-devices-tuning-new = 新しいイコライザ
audio-devices-tuning-new-name = { $device } EQ
audio-devices-compare-off = オフ
audio-devices-compare-on = 調整あり
audio-devices-bt-title = 最高の音質かマイクか
audio-devices-bt-about = Bluetooth のヘッドホンは、マイクがオフのときだけ最高の音質で鳴ります。ヘッドセットのプロファイルではマイクが使えますが、音質は通話並みになります。
audio-devices-bt-best = 最高の音質
audio-devices-bt-headset = マイク付きヘッドセット
audio-devices-bt-switch = 通話でマイクが必要なときヘッドセットに切り替え、終わったら戻す
audio-status-intro = 確認が必要なことと、いま音がどこへ流れているか。
audio-status-worth-a-look = 確認したい項目
audio-status-nothing = 確認が必要なものはありません。
audio-status-playing = 再生中
audio-status-facts = 概要
audio-status-service-off = オーディオサービスが停止しているため、ルール、エフェクト、保存した接続は維持されません。
audio-status-rule-missing = { $app } は { $device } で再生する設定ですが、接続されていません。
audio-status-stream-missing = { $app } は接続されていないデバイスに送られています。
audio-status-dropouts = 直近 10 分間に { $device } で { $count } 回の音切れ。
audio-status-raise-buffer = { $frames } フレームにする
audio-status-boost = { $name } は最大 { $db } dB 持ち上げるため、大きな音がクリップすることがあります。
audio-status-lower-preamp = プリアンプを { $db } dB 下げる
audio-status-not-playing-anywhere = まだ接続されていません
audio-status-fact-dropouts = 音切れ（直近 10 分）
audio-status-dropouts-count = { $count }
audio-status-fact-delay = 遅延
audio-status-delay = { $ms } ms（{ $rate } で { $frames } フレーム）
audio-status-fact-service = オーディオサービス
audio-status-service-is-on = 実行中
audio-status-service-is-off = 停止中
audio-status-fact-airplay = AirPlay
audio-status-airplay-off = オフ
audio-status-airplay-no-module = オン（PipeWire の AirPlay モジュールが未インストール）
audio-status-airplay-no-avahi = オン（Avahi が動いていません）
audio-status-airplay-found =
    { $count ->
        [0] オン、スピーカーを探しています
       *[other] オン、スピーカー { $count } 台
    }
audio-virtual-recording-mix = 録音用ミックス
audio-virtual-recording-mix-add = 録音用ミックス
audio-virtual-hears-none = まだ何も聞いていません。再生中のアプリがここに表示されます。
audio-engine-low-latency = 低遅延


## Sleep, hibernate, restart and shut down

settings-sleep = スリープの方法
settings-sleep-detail = 無操作のとき、ふた、電源ボタン、メニューのスリープ項目で使われます
settings-sleep-detail-hibernate = 無操作のとき、ふた、電源ボタン、メニューのスリープ項目で使われます。スリープして { $duration } たつとハイバネートします
settings-sleep-detail-hibernate-unknown = 無操作のとき、ふた、電源ボタン、メニューのスリープ項目で使われます。スリープしてしばらくたつとハイバネートします（時間はシステムが決めます）
settings-sleep-detail-no-hibernate = このコンピュータはハイバネートできないため、サスペンドします
settings-group-plugged-in = 電源アダプタ接続時
settings-group-on-battery = バッテリー使用時
settings-group-sleep = スリープ
settings-screen-off-after = 画面をオフにするまでの時間
settings-sleep-after = スリープするまでの時間
settings-hibernate-after = ハイバネートするまでの時間
settings-choice-sleep-suspend = サスペンド
settings-choice-sleep-suspend-then-hibernate = サスペンド後にハイバネート
settings-choice-sleep-hibernate = ハイバネート
bar-otto-sleep = スリープ
bar-otto-hibernate = ハイバネート
bar-otto-restart = 再起動…
bar-otto-shut-down = システム終了…
bar-restart-title = 今すぐ再起動しますか？
bar-restart-body = アプリで保存していない内容は失われます。
bar-restart-grant = 再起動
bar-shutdown-title = 今すぐシステムを終了しますか？
bar-shutdown-body = アプリで保存していない内容は失われます。
bar-shutdown-grant = システム終了
schema-power-management-sleep-label = スリープの方法
schema-power-management-sleep-description = コンピュータのスリープ方法。無操作のとき、ふたを閉じたとき、電源ボタン、スリープボタンで使われます。スリープボタンで Cmd を押したままにするとハイバネートします（ハイバネートを選んでいるときはサスペンド）。
schema-power-management-hibernate-delay-label = ハイバネートするまでの時間
schema-power-management-hibernate-delay-description = 「スリープの方法」がサスペンド後にハイバネートのとき、ハイバネートするまでスリープしている時間。
schema-power-management-ac-lock-label = ロックするまでの時間
schema-power-management-ac-lock-description = 電源アダプタ接続時、セッションをロックするまでの無操作の秒数。0ならロックしません。
schema-power-management-ac-screen-off-label = 画面をオフにするまでの時間
schema-power-management-ac-screen-off-description = 電源アダプタ接続時、ディスプレイの電源を切るまでの無操作の秒数。0なら切りません。
schema-power-management-ac-sleep-label = スリープするまでの時間
schema-power-management-ac-sleep-description = 電源アダプタ接続時、コンピュータが「スリープの方法」に従ってスリープするまでの無操作の秒数。0ならスリープしません。
schema-power-management-battery-lock-label = ロックするまでの時間
schema-power-management-battery-lock-description = バッテリー使用時、セッションをロックするまでの無操作の秒数。0ならロックしません。
schema-power-management-battery-screen-off-label = 画面をオフにするまでの時間
schema-power-management-battery-screen-off-description = バッテリー使用時、ディスプレイの電源を切るまでの無操作の秒数。0なら切りません。
schema-power-management-battery-sleep-label = スリープするまでの時間
schema-power-management-battery-sleep-description = バッテリー使用時、コンピュータが「スリープの方法」に従ってスリープするまでの無操作の秒数。0ならスリープしません。
greeter-power-hibernate-denied = ハイバネートは許可されていません
greeter-power-hibernate-failed = ハイバネートできませんでした
lock-power-hibernate-denied = ハイバネートは許可されていません
lock-power-hibernate-failed = ハイバネートできませんでした: { $error }
