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
common-save = Salvar
common-cancel = Cancelar
common-add = Adicionar
common-remove = Remover
common-quit = Sair
common-cut = Recortar
common-copy = Copiar
common-paste = Colar
common-rename = Renomear
common-delete = Excluir
common-replace = Substituir
common-move = Mover


## Dock
##
## The dock's context menus. "Dock" is a product noun and stays untranslated.
## A tick prefixes the label when the setting is on; it is part of the string
## so the tick and the text can be reordered together if a language needs it.

dock-auto-hide = Ocultar automaticamente
dock-auto-hide-on = ✓ Ocultar automaticamente
dock-magnification = Ampliação
dock-magnification-on = ✓ Ampliação
dock-position-bottom = Embaixo
dock-position-bottom-on = ✓ Embaixo
dock-position-left = Esquerda
dock-position-left-on = ✓ Esquerda
dock-position-right = Direita
dock-position-right-on = ✓ Direita

# Shown on an app's icon when the app is not running.
dock-open = Abrir
# Pins an application to the dock so it stays after it quits.
dock-keep-in-dock = Manter no Dock
dock-keep-in-dock-on = ✓ Manter no Dock
dock-quit = Sair


## Settings — pane names
##
## The sidebar of the settings application. These are short by necessity: the
## sidebar does not grow to fit them.

settings-pane-general = Geral
settings-pane-appearance = Aparência
settings-pane-displays = Monitores
settings-pane-dock = Dock
settings-pane-top-bar = Barra superior
settings-pane-tiling = Lado a lado
settings-pane-keyboard = Teclado
settings-pane-pointing = Trackpad e mouse
settings-pane-sound = Som
settings-pane-power = Energia
settings-pane-lock-and-login = Bloqueio e login
settings-pane-search = Pesquisa
settings-pane-agents = Agentes
settings-pane-about = Sobre
settings-sidebar-search = Buscar
settings-sidebar-search-none = Nenhum ajuste corresponde a “{ $query }”
settings-group-about-machine = Sobre este computador
settings-about-version-line = Versão { $version }
settings-about-computer-name = Nome do computador
settings-about-os = Sistema operacional
settings-about-kernel = Kernel
settings-about-processor = Processador
settings-about-memory = Memória
settings-about-memory-gb = { $size } GB


## Settings — General

settings-group-appearance = Aparência
settings-colour-scheme = Esquema de cores
settings-accent-colour = Cor de destaque
settings-rounded-corners = Cantos arredondados
settings-frosting = Efeito fosco
settings-frosting-detail = O material translúcido e desfocado atrás do dock, da barra e dos painéis da área de trabalho
settings-window-controls = Controles da janela
settings-maximize-button = Botão de maximizar
settings-maximize-button-detail = Mostra o ponto de ampliar; um clique duplo na barra de título amplia de qualquer forma
settings-font = Fonte do sistema
settings-gtk-theme = Tema do GTK

settings-group-desktop = Área de trabalho
settings-background-colour = Cor do plano de fundo
settings-background-image = Imagem do plano de fundo
settings-background-image-detail = Escolhida através do seletor de arquivos do portal da área de trabalho
settings-background-layout = Ajuste
settings-background-zoom = Zoom
settings-background-position-x = Posição horizontal
settings-background-position-y = Posição vertical
settings-background-position-detail = Ou clique na parte da imagem que deve ficar à vista
settings-desktop-widget = Widget do plano de fundo
settings-desktop-widget-needs-ewwii = Precisa do ewwii, que não está instalado
# { $folder } is a path such as ~/.config/otto/widgets/ewwii.
settings-desktop-widget-detail = Desenhado pelo ewwii. Adicione seus próprios widgets em { $folder }
# Stands in for the wallpaper thumbnail when the file cannot be decoded.
settings-background-image-unavailable = Não é possível exibir
settings-show-desk = Mostrar arquivos na área de trabalho
settings-show-desk-detail = Os arquivos da pasta Área de trabalho, atrás das janelas

settings-group-desk = Mesa
settings-group-side-canvas = Tela lateral
settings-canvas-show-in-expose = Mostrar no Exposé
settings-canvas-show-in-expose-detail = A tela lateral fica à direita do Exposé. Desativado, ela some enquanto o Exposé está aberto
settings-desk-folder = Pasta
settings-desk-folder-default = Sua pasta Área de trabalho
settings-desk-choose-folder-title = Escolha uma pasta para a mesa
settings-desk-layout = Tamanho e posição
settings-desk-layout-edit = Editar…
settings-desk-layout-reset = Redefinir
settings-desk-layout-fill = Ocupa a tela toda. Editar mostra alças na mesa para posicioná-la
settings-desk-layout-placed = Posicionada à mão. Redefinir faz ela ocupar a tela toda de novo
settings-desk-icon-size = Tamanho dos ícones
settings-desk-arrange = Disposição
settings-desk-arrange-grid = Grade ordenada
# Icons stay where they are dragged, snapped to the grid.
settings-desk-arrange-free = Livre
settings-desk-arrange-detail = Grade ordenada mantém os ícones em ordem. Livre deixa cada um onde você o solta, alinhado à grade
settings-desk-overflow = Quando os ícones não cabem
settings-desk-overflow-scroll = Rolar
settings-desk-overflow-stack = Mostrar em sobreposição
settings-desk-overflow-detail = Rolar move a grade. Mostrar em sobreposição mantém o resto na última casa e abre acima das janelas

settings-group-pointer-and-icons = Ponteiro e ícones
settings-cursor-theme = Tema do cursor
settings-cursor-size = Tamanho do cursor
settings-icon-theme = Tema de ícones

settings-group-app-menu = Menus dos aplicativos
settings-show-app-menu = Mostrar menus dos aplicativos
settings-show-app-menu-detail = Ao lado do nome do aplicativo em uso. Aplicativos abertos enquanto isto está desligado mantêm o menu na própria janela

settings-group-clock = Relógio
settings-show-clock = Mostrar data e hora
settings-show-clock-detail = Na ponta direita da barra superior
settings-clock-format = Formato
settings-clock-format-detail = Qualquer formato strftime também serve, como clock_format em [topbar] no arquivo de configuração
settings-clock-format-automatic = { $preview } (padrão do idioma)

settings-group-window-switcher = Alternador de janelas
settings-follow-cursor = Mostrar no monitor do ponteiro

settings-group-language = Idioma
settings-display-language = Idioma da interface

settings-group-configuration = Configuração
settings-configuration-file = Arquivo de configuração
# Shown in place of the file's path when the compositor does not answer.
settings-configuration-file-unknown = desconhecido — o compositor não está respondendo


## Settings — Displays

settings-display-active = Ativo
settings-display-active-detail = Um monitor inativo mantém seu lugar no arranjo
settings-display-primary = Usar como principal
settings-display-primary-detail = O dock e a barra ficam no monitor principal
settings-display-x-position = Posição X
settings-display-y-position = Posição Y
settings-display-x-position-detail = Canto superior esquerdo no espaço de coordenadas da área de trabalho
settings-display-width = Largura
settings-display-width-detail = Pixels. Uma saída headless pode ter qualquer tamanho
settings-display-height = Altura
settings-display-refresh = Taxa de atualização
settings-display-refresh-detail = Hertz — a frequência com que o fluxo recebe um quadro
settings-display-resolution = Resolução
settings-display-scale = Escala do monitor
settings-display-scale-detail = Aplicada no próximo login. A área de trabalho não se reorganiza em tempo real
settings-display-subpixel = Texto em subpixel
settings-display-subpixel-detail = Deixa o texto mais nítido em telas LCD. Se as letras mostrarem bordas coloridas, tente BGR. Aplicado no próximo login
settings-display-subpixel-vrgb = RGB vertical
settings-display-subpixel-vbgr = BGR vertical
settings-display-subpixel-off = Desativado
settings-renderer = Renderizador
settings-renderer-detail = Vale para a sessão iniciada pela tela de login. Sessões em janela sempre usam OpenGL. Entra em vigor no próximo login.
settings-renderer-no-vulkan-detail = Vulkan não está disponível aqui, então o Otto desenha com OpenGL.
settings-renderer-windowed-detail = Sessões em janela sempre usam OpenGL. Dá para mudar isso em uma sessão iniciada pela tela de login.

# Shown when the compositor reports no outputs at all.
settings-display-none = Nenhum monitor
settings-display-none-detail = O compositor não está controlando nenhuma saída
# Under the display arrangement canvas, explaining what clicking one does.
settings-arrangement-hint = Clique em uma tela para alterar suas configurações abaixo

settings-virtual-displays = Monitores virtuais
# $count is how many headless outputs exist. These are streamed to other
# machines rather than shown on a panel.
settings-virtual-displays-detail =
    { $count ->
        [one] { $count } saída headless, transmitida via PipeWire. Remover elimina a selecionada
        [many] { $count } saídas headless, transmitidas via PipeWire. Remover elimina a selecionada
       *[other] { $count } saídas headless, transmitidas via PipeWire. Remover elimina a selecionada
    }
# Pill on a row whose setting the compositor cannot apply until it restarts.
# Kept short: it is drawn inside a badge beside the row's label.
settings-restart-required = Requer reinício


## Settings — Dock

settings-dock-size = Tamanho
settings-dock-position = Posição na tela
settings-dock-autohide = Ocultar automaticamente
settings-dock-magnification = Ampliação
settings-group-magnification-and-icons = Ampliação e ícones
settings-dock-magnification-amount = Nível de ampliação
settings-dock-tint-icons = Colorir ícones
settings-switcher-colorize-icons = Colorir o alternador
settings-dock-icon-tint = Cor dos ícones
settings-dock-icon-tint-strength = Intensidade da cor dos ícones


## Settings — Tiling

settings-tiling-intro = Uma área de trabalho lado a lado preenche a tela com suas janelas, uma ao lado da outra. Estes são os padrões; cada área de trabalho pode alterar seu espaçamento.
settings-tiling-decoration = Decoração lado a lado
settings-group-tiling-gaps = Espaçamento
settings-tiling-inner-gap = Entre as janelas
settings-tiling-outer-gap = Ao redor das janelas
settings-tiling-smart-gaps = Sem espaçamento com uma única janela
settings-group-tiling-keyboard = Teclado
settings-tiling-resize-step = Passo de redimensionamento
settings-group-tiling-animation = Animação
settings-tiling-layout-duration = Mudança de disposição
settings-tiling-layout-bounce = Rebote da disposição
settings-tiling-mode-duration = Entrar no modo lado a lado
settings-tiling-mode-bounce = Rebote do modo lado a lado


## Settings — Keyboard

settings-key-repeat-delay = Atraso de repetição de tecla
settings-key-repeat-rate = Taxa de repetição de tecla
settings-press-and-hold-accents = Acentos ao manter pressionado
settings-group-input-source = Fonte de entrada
settings-xkb-layout-nth = Layout { $n }
settings-xkb-layout-default = Padrão do sistema
settings-xkb-layout-remove = Remover este layout
settings-xkb-layouts = Layouts
settings-xkb-layouts-detail = Até quatro, em ordem. A sessão começa com o primeiro.
settings-xkb-variant = Variante
settings-xkb-variant-standard = Padrão
settings-xkb-switch = Alternar layouts com
settings-xkb-switch-detail = As teclas que avançam para o próximo layout.
settings-xkb-switch-none = Nenhuma
settings-xkb-show-in-bar = Mostrar na barra
settings-xkb-options = Opções
settings-group-shortcuts = Atalhos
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
key-name-space = Espaço
key-name-escape = Esc
key-name-brightness-up = Mais brilho
key-name-brightness-down = Menos brilho
key-name-volume-up = Aumentar volume
key-name-volume-down = Diminuir volume
key-name-mute = Mudo
key-name-mic-mute = Microfone mudo
key-name-play = Reproduzir
key-name-pause = Pausar
key-name-next-track = Próxima faixa
key-name-previous-track = Faixa anterior
key-name-stop = Parar
# The shortcuts table in the Keyboard pane and its New Shortcut sheet.
settings-shortcuts-title = Atalhos de teclado
settings-shortcuts-done = OK
settings-shortcuts-row = Atalhos de teclado
settings-shortcuts-row-detail = As teclas que abrem apps, movem janelas e mais.
settings-shortcuts-customise = Personalizar…
settings-shortcuts-search = Buscar atalhos
# Above the shortcuts table: how a shortcut is changed.
# Where a shortcut has no keys. Lower case: it reads as a value.
settings-shortcuts-unset = nenhum
settings-shortcuts-listening = Pressione as teclas…
settings-shortcuts-none = Ainda não há atalhos
settings-shortcuts-no-match = Nada corresponde a essa busca
settings-shortcuts-restore = Restaurar padrões
# $keys is a combination drawn as symbols, $action the label of the
# shortcut that has it now.
settings-shortcuts-conflict = { $keys } é usado por “{ $action }”.
settings-shortcuts-replace = Substituir
settings-shortcuts-name = Nome
settings-shortcuts-kind-run = Executar um comando
settings-shortcuts-kind-open = Abrir um app
settings-shortcuts-kind-action = Ação do Otto
settings-shortcuts-command = Comando
settings-shortcuts-app = App
settings-shortcuts-record = Gravar
settings-shortcuts-add-line = Adicionar
settings-shortcuts-edit = Editar…
settings-shortcuts-choose-action = Escolha uma ação…
settings-shortcuts-draft-conflict = { $keys } é usado por “{ $action }”. Este atalho passa a usá-lo.
# browser, terminal, files and firefox.desktop are literal values: keep them.
# The groups the shortcuts table lists actions under.
settings-shortcuts-group-launch = Abrir
settings-shortcuts-group-windows = Janelas
settings-shortcuts-group-tiling = Lado a lado
settings-shortcuts-group-apps = Apps
settings-shortcuts-group-workspaces = Áreas de trabalho e Exposé
settings-shortcuts-group-capture = Captura e voz
settings-shortcuts-group-media = Mídia e brilho
settings-shortcuts-group-system = Sistema
settings-shortcuts-group-custom = Personalizados
# What each shortcut does, as the shortcuts table lists it.
settings-shortcut-canvas-toggle = Mostrar ou ocultar a tela lateral
settings-shortcut-close-window = Fechar janela
settings-shortcut-maximize-window = Maximizar janela
settings-shortcut-tile-left = Encaixar janela à esquerda
settings-shortcut-tile-right = Encaixar janela à direita
settings-shortcut-tiling-toggle = Ligar ou desligar o mosaico
settings-shortcut-focus-left = Focar o bloco à esquerda
settings-shortcut-focus-right = Focar o bloco à direita
settings-shortcut-focus-up = Focar o bloco acima
settings-shortcut-focus-down = Focar o bloco abaixo
settings-shortcut-move-left = Mover janela para a esquerda
settings-shortcut-move-right = Mover janela para a direita
settings-shortcut-move-up = Mover janela para cima
settings-shortcut-move-down = Mover janela para baixo
settings-shortcut-split-horizontal = Dividir a próxima janela lado a lado
settings-shortcut-split-vertical = Dividir a próxima janela em cima e embaixo
settings-shortcut-grow-width = Alargar bloco
settings-shortcut-shrink-width = Estreitar bloco
settings-shortcut-grow-height = Aumentar a altura do bloco
settings-shortcut-shrink-height = Diminuir a altura do bloco
settings-shortcut-equalize = Igualar o tamanho dos blocos
settings-shortcut-floating-toggle = Fazer a janela flutuar ou encaixar
settings-shortcut-focus-mode-toggle = Alternar entre janelas flutuantes e em mosaico
settings-shortcut-focus-mode-toggle-detail = Leva o teclado entre as janelas flutuantes e as do mosaico
settings-shortcut-next-app = Próximo app
settings-shortcut-previous-app = App anterior
settings-shortcut-next-window = Próxima janela deste app
settings-shortcut-quit-app = Sair do app no alternador
settings-shortcut-quit-app-detail = Encerra o app destacado no alternador de apps
settings-shortcut-show-all = Mostrar todas as janelas
settings-shortcut-show-desktop = Mostrar a área de trabalho
settings-shortcut-brightness-up = Mais brilho
settings-shortcut-brightness-down = Menos brilho
settings-shortcut-volume-up = Aumentar volume
settings-shortcut-volume-down = Diminuir volume
settings-shortcut-mute = Mudo
settings-shortcut-play-pause = Reproduzir ou pausar
settings-shortcut-next-track = Próxima faixa
settings-shortcut-previous-track = Faixa anterior
settings-shortcut-stop = Parar a reprodução
settings-shortcut-quit = Sair do Otto
settings-shortcut-lock = Bloquear a tela
settings-shortcut-scale-up = Aumentar tudo
settings-shortcut-scale-down = Diminuir tudo
settings-shortcut-rotate = Girar a tela
settings-shortcut-decorations = Trocar quem desenha as barras de título
settings-shortcut-decorations-detail = Alterna cada janela entre desenhar a própria barra de título e o Otto desenhá-la
settings-shortcut-scene-snapshot = Salvar um instantâneo da cena
settings-shortcut-skp-snapshot = Salvar um instantâneo da renderização
settings-shortcut-launcher = Abrir o lançador
settings-shortcut-find-window = Encontrar uma janela
settings-shortcut-emoji = Seletor de emojis
settings-shortcut-stash-add = Adicionar a seleção ao Stash
settings-shortcut-stash-region = Adicionar uma área da tela ao Stash
settings-shortcut-stash-send = Enviar o Stash ao Ask
settings-shortcut-stash-cancel = Limpar o Stash
settings-shortcut-dictate = Ditar
settings-shortcut-dictate-ask = Perguntar por voz
settings-shortcut-open-terminal = Abrir o terminal
settings-shortcut-open-browser = Abrir o navegador
settings-shortcut-open-files = Abrir Arquivos
# A command or app with no label of its own. $command and $app are
# literal, as the config writes them.
settings-shortcut-run = Executar { $command }
settings-shortcut-open = Abrir { $app }
# $number counts from 1.
settings-shortcut-workspace = Ir para a área de trabalho { $number }
settings-shortcut-screen = Levar o ponteiro à tela { $number }


## Settings — Trackpad & Mouse

settings-group-trackpad = Trackpad
settings-tap-to-click = Tocar para clicar
settings-tap-and-drag = Tocar e arrastar
settings-drag-lock = Bloqueio de arraste
settings-click-method = Método de clique
settings-ignore-while-typing = Ignorar ao digitar
settings-natural-scrolling = Rolagem natural
settings-left-handed = Canhoto
settings-middle-click-emulation = Emulação de clique do meio
settings-group-pointer = Ponteiro
settings-tracking-speed = Velocidade de rastreamento
settings-pointer-acceleration = Aceleração
settings-scrolling-speed = Velocidade de rolagem


## Settings — Sound

settings-interface-sounds = Sons da interface
settings-sound-theme = Tema de som
settings-group-sound-output = Dispositivos de saída
settings-group-sound-input = Dispositivos de entrada
settings-sound-output-device = Dispositivo de saída
settings-sound-input-device = Dispositivo de entrada
settings-sound-volume = Volume
settings-sound-mute = Silenciar
settings-sound-no-outputs = Nenhum dispositivo de saída
settings-sound-no-inputs = Nenhum dispositivo de entrada
settings-sound-unavailable = Nenhum servidor de som respondeu. O som precisa do PipeWire com pipewire-pulse, ou do PulseAudio, e do pactl.
settings-sound-show = Mostrar
settings-sound-view-playback = Reprodução
settings-sound-view-recording = Gravação
settings-sound-view-configuration = Configuração
settings-sound-port = Porta
settings-sound-unplugged = desconectado
settings-sound-default = Usar como padrão
settings-sound-profile = Perfil
settings-sound-no-playback = Nenhum app está reproduzindo som
settings-sound-no-recording = Nenhum app está gravando som
settings-sound-no-cards = Nenhuma placa de som


## Settings — Power

settings-manage-lid-switch = Controlar o interruptor da tampa
settings-manage-lid-switch-detail = O Otto põe o computador em repouso ao fechar a tampa em vez do logind
settings-on-lid-close = Ao fechar a tampa
settings-on-lid-close-detail = Entra em repouso conforme o Modo de repouso. Continua ligado com um monitor externo ou uma conexão remota
settings-on-power-button = Botão de energia


## Settings — Lock & Login

settings-group-lock = Bloqueio
settings-lock-after = Bloquear após
settings-lock-screen = Tela de bloqueio
settings-lock-screen-detail = Aplicada na próxima vez que a tela bloquear
settings-lock-screen-arguments = Argumentos da tela de bloqueio
settings-lock-on-suspend = Bloquear ao entrar em repouso
settings-group-login = Login
settings-greeter = Tela de login
settings-greeter-detail = Aplicada no próximo login
settings-greeter-arguments = Argumentos da tela de login
settings-group-start-at-login = Abrir ao fazer login
settings-startup-bar = Barra superior
settings-startup-bar-detail = A barra no topo da tela
settings-startup-islands = Ilha dinâmica
settings-startup-islands-detail = Notificações, atividades e diálogos do sistema
settings-startup-dictate = Ditado
settings-startup-dictate-detail = Voz em texto em qualquer campo de texto
settings-startup-stash = Reserva
settings-startup-stash-detail = O cartão que reúne o que você quer perguntar em Perguntar
settings-startup-canvas = Painel de agentes
settings-startup-canvas-detail = O canvas lateral que aparece ao deslizar a partir da borda direita
settings-startup-add = Adicionar comando
settings-startup-add-detail = Digite um comando e pressione Return. Vale a partir do próximo login
settings-startup-choose-title = Escolha um app ou programa
settings-startup-filter-apps = Aplicativos
settings-startup-filter-all = Todos os arquivos
settings-startup-xdg-detail = As entradas em ~/.config/autostart e /etc/xdg/autostart. Vale a partir do próximo login
settings-startup-apps = Apps de inicialização
settings-startup-apps-otto = Somente Otto
settings-startup-apps-xdg = Otto + XDG
settings-startup-list = Apps abertos ao fazer login
settings-startup-menu-app = App ou programa…
settings-startup-menu-command = Comando…
settings-startup-open-config = Abrir arquivo de configuração
settings-lock-never = Nunca
settings-value-on = Ligado
settings-value-off = Desligado
settings-value-empty = Nenhum
settings-locked-by-admin = Definido pelo administrador
settings-saved-for-everyone = Salvo para todos neste computador, com a senha de um administrador
settings-overrides-system = Substitui a configuração do sistema: { $value }
settings-use-system-setting = Redefinir
settings-system-wide-row = Para todos neste computador
settings-system-wide-detail = Tornar estas as configurações iniciais de cada usuário
settings-system-wide-button = Salvar para todo o sistema…
settings-system-wide-title = Salvar as configurações de { $pane } para todos
settings-system-wide-body = Todos neste computador começam com estas configurações. Cada um pode mudá-las para si, a menos que você as bloqueie.
settings-system-wide-lock = Não deixar outros usuários mudarem
settings-system-wide-save = Salvar para todos
settings-system-wide-waiting = Aguardando a senha de um administrador…
settings-system-wide-cancelled = Nada foi salvo.
settings-login-background-failed = Não foi possível alterar o plano de fundo da tela de login
settings-login-background-not-image = Não é uma imagem PNG, JPEG ou WebP
settings-login-background-too-large = Maior que 20 MB
settings-images-filter = Imagens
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

settings-search-intro = O Arquivos pesquisa um índice dos seus arquivos que o LocalSearch mantém atualizado em segundo plano.
# The row showing what the indexer is doing.
settings-search-index = Índice de arquivos
settings-search-checking = Verificando…
# $files is already written with its digits grouped, such as 48,210.
settings-search-idle = Atualizado · { $files } arquivos
settings-search-idle-uncounted = Atualizado
# $percent is how far through the indexer is, 0 to 99.
settings-search-indexing = Indexando… { $percent }%
# $minutes is the indexer's own estimate, rounded up.
settings-search-indexing-minutes = Indexando… { $percent }% · faltam cerca de { $minutes } min
settings-search-indexing-hours = Indexando… { $percent }% · faltam cerca de { $hours } h
settings-search-paused = Pausado
settings-search-paused-detail = O indexador pausa com bateria ou espaço em disco baixos, e quando um app pede. Depois continua sozinho.
# Under a Start button. A search starts the indexer by itself too.
settings-search-stopped = Parado. Uma pesquisa o inicia, ou você pode iniciá-lo agora.
settings-search-start = Iniciar
settings-search-missing = Não instalado
# localsearch is the package name; keep it as is.
settings-search-missing-detail = A pesquisa de arquivos precisa do pacote localsearch. Instale-o e abra esta página de novo.
# What goes between groups of three digits in a count: 48,210. Written as
# a string so a space survives.
settings-search-digit-separator = { "." }
# The heading over the folders, switches and Re-index.
settings-search-looks-in = O que é indexado
settings-search-folders = Pastas
# The home folder, in the list of folders the index looks in.
settings-search-folder-home = Pasta pessoal
settings-search-folders-none = Nenhuma
# The row under the folders, whose button opens a folder picker.
settings-search-add-folder = Adicionar pasta
settings-search-choose = Escolher…
settings-search-add-folder-detail = A pesquisa olha em cada pasta e em tudo dentro dela
# $folder is the folder just chosen, named as the list names it.
settings-search-folder-duplicate = { $folder } já está na lista
# $folder is the folder just chosen; $parent is the listed folder it is in,
# such as Home.
settings-search-folder-covered = { $folder } já é pesquisada, como parte de { $parent }
# Under Folders when the list is empty.
settings-search-folders-empty = Nada está indexado, então a pesquisa não vai encontrar arquivos
# The title of the folder picker.
settings-search-choose-folder-title = Escolha uma pasta para pesquisar
settings-search-picker-failed = Não foi possível abrir o seletor de pastas
# Leaves out folders that hold a .git folder, which is to say code.
settings-search-skip-repos = Ignorar repositórios de código
settings-search-skip-repos-detail = Deixa de fora qualquer pasta com uma pasta .git dentro
settings-search-removable = Pesquisar em unidades removíveis
settings-search-removable-detail = Indexa pendrives e outras unidades enquanto estão conectados
settings-search-reindex = Reindexar a pasta pessoal
# The button on the Re-index Home row.
settings-search-reindex-button = Reindexar
settings-search-reindex-detail = Para quando os resultados parecerem desatualizados. Tudo na sua pasta pessoal é verificado de novo.
settings-search-reindex-asked = O indexador vai verificar sua pasta pessoal de novo. Pode levar um tempo.
settings-search-reindex-failed = Não foi possível falar com o indexador. Ele está rodando?


## Settings — Agents
##
## The agents Ask sends requests to, read from agents.toml. Changes wait for
## Apply, which saves the file and restarts the agent service.

settings-agents-intro = Os agentes a quem o Ask pode passar um pedido. As permissões decidem o que acontece quando um deles pede para fazer algo, e a pasta dele é tudo o que ele pode ler.
settings-agents-default = Agente padrão
settings-agents-default-detail = Quem recebe um pedido quando você não escolhe nenhum
settings-agents-backend = As sessões rodam em
settings-agents-backend-auto-herdr = No herdr, já que está instalado
settings-agents-backend-auto-acp = No Otto, já que o herdr não está instalado
settings-agents-backend-herdr-detail = Cada agente no próprio terminal. Só Claude Code, pi e opencode
settings-agents-backend-acp-detail = O Otto executa cada agente por conta própria
settings-agents-backend-auto = Automático
settings-agents-backend-herdr = herdr
settings-agents-backend-acp = Otto
# The row holding the Revert and Apply buttons.
settings-agents-changes = Alterações
settings-agents-revert = Reverter
settings-agents-apply = Aplicar
settings-agents-saved = Tudo está salvo
settings-agents-unsaved = Ainda não salvo. Aplicar grava o agents.toml e reinicia o serviço de agentes.
# $error is the reason, as the system gives it.
settings-agents-failed = Não foi possível salvar: { $error }
# The otto-agents service, which runs the agents; the row shows whether it is
# up, with Start or Restart.
settings-agents-service = Serviço de agentes
settings-agents-service-checking = Verificando…
settings-agents-service-running = Em execução
settings-agents-service-stopped = Parado. O Ask não alcança nenhum agente até que ele inicie.
settings-agents-service-failed = Parado após um erro. journalctl --user -u otto-agents mostra o motivo.
settings-agents-service-missing = Não instalado
# The system has no systemctl, so the app can't tell whether the service runs.
settings-agents-service-unmanaged = Não dá para saber: este sistema não tem systemctl
settings-agents-start = Iniciar
settings-agents-restart = Reiniciar
# The row that opens agents.toml. Its path is shown under it.
settings-agents-file = Arquivo de configuração
settings-agents-none = Nenhum agente configurado
settings-agents-none-detail = Adicione-os em { $path }. O guia do Ask e dos agentes mostra como.
# Titles an agent's section. $id is how agents.toml and the agent's sessions
# know it, such as claude.
settings-agent-id = id: { $id }
# The field that replaces that row while the agent is being renamed.
settings-agent-name = Nome
settings-agents-rename = Renomear
# The row under the list of agents, holding its Add button.
settings-agents-add = Novo agente
# What an agent is called until it is renamed.
settings-agents-new-name = Novo agente
# The program an agent runs on: Claude Code, Codex, OpenCode and so on.
settings-agent-harness = Programa
# A harness Settings doesn't recognise, set up by its command alone.
settings-agent-harness-custom = Personalizado
settings-agent-command = Comando
# Which agent file the agent runs as: who it is and how it answers.
settings-agent-instructions = Instruções
# No instructions from Otto: the harness runs as itself, Claude Code as
# Claude Code and so on.
settings-agent-instructions-default = Padrão
settings-agent-instructions-detail = Os arquivos de agente ficam em ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file the agent names, which wasn't found.
settings-agent-instructions-missing = Nenhum arquivo de agente chamado { $name }. Coloque-o em ~/.local/share/otto/plugins/<plugin>/agents/
# $name is the agent file; Hermes runs it in a profile of that name, which
# Hermes has to make.
settings-agent-instructions-hermes = O Hermes precisa de um perfil para isso: execute hermes profile create { $name }
# The row that opens the agent file. Its path is shown under it.
settings-agent-instructions-file = Arquivo de instruções
settings-agent-permissions = Permissões
settings-agent-permissions-deny = Recusar sempre
settings-agent-permissions-ask = Me perguntar
settings-agent-permissions-allow = Permitir sempre
settings-agent-model = Modelo
settings-agent-folder = Pasta
# Under an agent's Folder when none is set. $path is Ask's scratch folder,
# such as ~/.local/state/otto/ask.
settings-agent-folder-unset = Não definida: as sessões começam em { $path }, uma pasta temporária
settings-agent-folder-detail = O agente pode ler tudo o que há nela
# The tint of an agent's cards in Ask. None keeps the plain material.
settings-agent-colour = Cor
settings-agent-colour-none = Nenhuma
settings-agent-colour-red = Vermelho
settings-agent-colour-orange = Laranja
settings-agent-colour-amber = Âmbar
settings-agent-colour-yellow = Amarelo
settings-agent-colour-lime = Lima
settings-agent-colour-green = Verde
settings-agent-colour-teal = Verde-azulado
settings-agent-colour-cyan = Ciano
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
settings-choice-dark = Escuro
settings-choice-controls-left = Esquerda
settings-choice-controls-right = Direita
settings-choice-position-bottom = Embaixo
settings-choice-position-left = Esquerda
settings-choice-position-right = Direita
settings-choice-clickfinger = Clicar com os dedos
settings-choice-buttonareas = Clicar nos cantos
settings-choice-accel-flat = Velocidade constante
settings-choice-accel-adaptive = Velocidade acompanha o movimento
settings-choice-lid-auto = Repousar
settings-choice-lid-disable-internal = Manter ligado
settings-choice-power-ignore = Não fazer nada
settings-choice-power-lock = Bloquear a tela
settings-choice-power-suspend = Repousar
settings-choice-power-shutdown = Desligar
settings-choice-widget-none = Nenhum
settings-choice-widget-calendar = Calendário
# The next two name pages whose text is in English, so they stay as written.
settings-choice-widget-cross-pad = Cross pad
settings-choice-widget-grid-pad = Grid pad
# How a background image fills the screen.
settings-choice-background-fill = Preencher a tela
settings-choice-background-fit = Ajustar à tela
settings-choice-background-stretch = Esticar para preencher
settings-choice-background-center = Centralizar
settings-choice-background-tile = Lado a lado
settings-choice-background-span = Estender pelos monitores
# The automatic option for a theme that follows the system.
settings-choice-auto = Automático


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

files-window-title = Arquivos
# The Get Info panel's own window.
files-info-window-title = Informações


## Files — commands

files-get-info = Obter informações
files-open-with = Abrir com…
files-open-with-window-title = Abrir com
files-open-with-count =
    { $count ->
        [one] { $count } arquivo
        [many] { $count } arquivos
       *[other] { $count } arquivos
    }
files-open-with-mixed = Tipos de arquivo diferentes
files-open-with-search = Pesquisar aplicativos
files-open-with-default = Padrão
files-open-with-other-apps = Outros aplicativos
files-open-with-no-match = Nenhum aplicativo corresponde
files-open-with-always = Sempre usar este aplicativo para “{ $kind }”
files-open-with-not-remembered = Aberto, mas a escolha não foi salva: { $error }
files-new-folder = Nova pasta
files-desk-open-in-files = Abrir em Arquivos
# The desk's background menu: how the icons are laid out. Grid keeps them
# sorted; Free leaves each where it was dropped.
files-desk-arrange = Disposição
files-desk-arrange-grid = Grade ordenada
files-desk-arrange-free = Livre
# Puts every icon on the desk back in sorted order.
files-desk-clean-up = Organizar
files-desk-edit-done = Concluído
# The desk's overflow tile: the caption under it, and what a screen reader
# says for it. $count is how many items it holds.
files-desk-overflow-caption = Mais itens
files-desk-overflow =
    { $count ->
        [one] Mais 1 item
       *[other] Mais { $count } itens
    }
files-move-to-trash = Mover para o lixo
# $count is always two or more; the single-item case uses files-move-to-trash.
files-move-count-to-trash =
    { $count ->
        [one] Mover { $count } item para o lixo
        [many] Mover { $count } itens para o lixo
       *[other] Mover { $count } itens para o lixo
    }
files-put-back = Colocar de volta
files-empty-trash = Esvaziar lixo
files-delete-immediately = Excluir imediatamente
# $count é sempre dois ou mais; um único item usa files-delete-immediately.
files-delete-count-immediately =
    { $count ->
        [one] Excluir { $count } item imediatamente
        [many] Excluir { $count } itens imediatamente
       *[other] Excluir { $count } itens imediatamente
    }


## Files — sidebar and columns

files-places = Locais
files-recent = Recentes
files-home = Início
files-desktop = Área de trabalho
files-documents = Documentos
files-downloads = Downloads
files-music = Música
files-pictures = Imagens
files-videos = Vídeos
files-trash = Lixeira

# Os cabeçalhos por dia da lista “Recentes”, sobre os arquivos salvos em cada
# um deles.
files-recent-today = Hoje
files-recent-yesterday = Ontem
files-recent-this-week = Esta semana
files-recent-this-month = Este mês
files-recent-earlier = Anteriores
# Mostrado quando um comando que precisa de uma pasta — renomear, abrir, mover
# para o lixo, visualizar — é usado em uma lista que não tem nenhuma atrás:
# “Recentes” ou os resultados de uma busca.
files-synthetic-no-action = Esta lista não corresponde a nenhuma pasta.
files-recent-grid-only = “Recentes” é mostrado como grade.
files-recent-not-a-folder = “Recentes” é uma lista, não uma pasta.
files-recent-no-location = “Recentes” não tem um local para onde ir.

# A barra de filtro entre o cabeçalho e a lista, e o que ela informa.
files-search-placeholder = Filtrar “{ $folder }”
files-search-scope-folder = Esta pasta
files-search-scope-everywhere = Em todo lugar
files-search-found =
    { $count ->
        [one] { $count } resultado
        [many] { $count } resultados
       *[other] { $count } resultados
    }
files-search-none = Nada encontrado
files-search-no-columns = Os resultados não têm colunas para mostrar.
# Mostrado no lugar do número de resultados quando a indexação de arquivos do
# sistema não está em execução. A busca e “Recentes” passam por ela, então
# nenhuma das duas pode responder sem ela — e uma lista vazia se leria como “o
# arquivo não existe” em vez de “nada pôde procurar”.
files-search-unavailable = Indexação de arquivos desativada
files-search-indexing = Ainda indexando ({ $percent }%), os resultados podem estar incompletos
files-search-indexing-paused = A indexação está pausada, os resultados podem estar incompletos

files-preview-dimensions = { $width } × { $height }
files-preview-animation = { $width } × { $height } · { $duration }

files-column-name = Nome
files-column-size = Tamanho
files-column-kind = Tipo
files-column-date-modified = Data de modificação
# O cabeçalho da coluna “Tipo” na janela do lixo, onde importa mais de onde um
# arquivo veio do que que tipo de arquivo ele é.
files-column-original-location = Local original


## Files — kinds
##
## The Kind column. These name what a file is, as a user would say it.

files-kind-folder = Pasta
attachments-screen-region = Região da tela
files-add-to-stash = Adicionar à coleta
files-add-to-sidebar = Adicionar à barra lateral
files-remove-from-sidebar = Remover da barra lateral
files-sidebar-show = Mostrar “{ $place }”
files-sidebar-save-failed = Não foi possível atualizar a barra lateral: { $error }
files-kind-image = Imagem
files-kind-movie = Filme
files-kind-audio = Áudio
files-kind-text = Texto
files-kind-document = Documento
files-kind-archive = Arquivo compactado
files-kind-application = Aplicativo


## Files — status
##
## The line under the listing. It reports what just happened; it never
## apologises and never blames.

files-loading = Carregando…
files-empty = Vazio
# The idle line: what the folder holds.
files-status-no-items = Nenhum item
files-status-items =
    { $count ->
        [one] { $count } item
        [many] { $count } itens
       *[other] { $count } itens
    }
# $items is an already-formatted count from files-status-items.
files-status-items-hidden = { $items }, { $hidden } ocultos
files-status-selected = { $count } de { $total } selecionados
files-status-opening-preview = Abrindo a visualização…
files-task-copying = Copiando { $done } de { $total }
files-task-moving = Movendo { $done } de { $total }
# The status bar's fuller line: $name is the file being handled right now.
files-task-progress = { $name } — { $done } de { $total }
files-task-already-running = Uma operação por vez — esta ainda está em andamento
files-nothing-to-undo = Nada para desfazer
# $label is a command name — Move, Copy, Delete — from the files-undo-* keys.
files-undid = Desfeito: { $label }
files-undo-move = Mover
files-undo-copy = Copiar
files-undo-link = Criar link
files-undo-delete = Excluir
files-undo-rename = Renomear
files-undo-rotate = Rotação
files-undo-flip = Espelhamento
files-turn-failed = Não foi possível girar “{ $name }”: { $error }
# $name is a file or folder name, already wrapped in quotation marks.
files-renamed-to = Renomeado para “{ $name }”
files-new-folder-created = Nova pasta “{ $name }”
files-gone = “{ $name }” não está mais lá
files-no-such-folder = “{ $path }” não existe
files-rename-failed = Não foi possível renomear: { $error }
files-new-folder-failed = Não foi possível criar a pasta: { $error }
files-open-failed = Não foi possível abrir o arquivo: { $error }
files-open-app-broken = o comando de inicialização do app é inválido
files-open-no-app = nenhum app instalado abre este tipo de arquivo
files-new-window-failed = Não foi possível abrir uma nova janela: { $error }
files-settings-open-failed = Não foi possível abrir as Configurações: { $error }


## Files — the listing

files-folder-empty = Esta pasta está vazia.
files-trash-empty = O lixo está vazio.
# Abrir um arquivo do lixo lançaria um aplicativo sobre algo que foi jogado
# fora; o que se oferece é colocá-lo de volta primeiro.
files-trash-cant-open = Os itens no lixo não podem ser abertos. Coloque de volta primeiro.
files-trash-cant-rename = Os itens no lixo não podem ser renomeados.
files-folder-denied = Sem permissão para ver o conteúdo desta pasta.
files-folder-gone = Esta pasta não existe mais.
files-folder-open-failed = Não foi possível abrir esta pasta: { $error }


## Files — Get Info
##
## The panel behind Get Info. The left column is a set of field names; keep
## them short, they share a narrow column with the values beside them.

files-info-where = Onde
files-info-kind = Tipo
files-info-text = Texto
files-info-text-reading = Lendo…
files-info-text-words =
    { $count ->
        [one] { $count } palavra
       *[other] { $count } palavras
    }
files-info-text-none = Sem texto
files-info-text-unread = Ainda não lido
files-info-modified = Modificado
files-info-created = Criado
files-info-accessed = Último acesso
files-info-owner = Proprietário
files-info-links-to = Link para
files-info-permissions = Permissões
# Column headers over the permission checkboxes — narrower still.
files-perm-read = Leitura
files-perm-write = Escrita
files-perm-exec = Execução
# Row labels: who each set of permissions applies to.
files-perm-owner = Proprietário
files-perm-group = Grupo
files-perm-everyone = Todos

## Files — the file picker
##
## Shown to other applications through the desktop portal, so these are the
## first Otto strings many users see.

files-picker-open = Abrir
files-picker-save-as = Salvar como
files-picker-save-files = Salvar arquivos
files-picker-all-files = Todos os arquivos
# The label beside the name field, so it carries its colon.
files-picker-save-as-field = Salvar como:

# Why the Save button is refusing. Each states the situation, not the mistake.
files-save-enter-a-name = Digite um nome
files-save-name-has-slash = Um nome não pode conter “/”
files-save-name-reserved = Esse nome é reservado
files-save-nowhere = Nenhum local para salvar
files-save-permission-denied = Sem permissão para salvar aqui

# Confirming an overwrite. $name is a file name, already in quotation marks;
# $count is always two or more.
files-replace-one = “{ $name }” já existe. Substituir?
files-replace-one-detail = Substituí-lo sobrescreve o conteúdo atual.
files-replace-many = { $count } destes arquivos já existem. Substituí-los?
files-replace-many-detail = Substituí-los sobrescreve o conteúdo atual.
files-delete-forever-one = Excluir “{ $name }” permanentemente?
files-delete-forever-many = Excluir { $count } itens permanentemente?
files-delete-forever-detail = Isso não pode ser desfeito.
files-empty-trash-confirm = Esvaziar o lixo?
files-empty-trash-detail =
    { $count ->
        [one] { $count } item será excluído permanentemente. Isso não pode ser desfeito.
        [many] { $count } itens serão excluídos permanentemente. Isso não pode ser desfeito.
       *[other] { $count } itens serão excluídos permanentemente. Isso não pode ser desfeito.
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

files-date-modified = { $day } de { $month } de { $year } às { $time }

files-month-jan = Jan
files-month-feb = Fev
files-month-mar = Mar
files-month-apr = Abr
files-month-may = Mai
files-month-jun = Jun
files-month-jul = Jul
files-month-aug = Ago
files-month-sep = Set
files-month-oct = Out
files-month-nov = Nov
files-month-dec = Dez


## Files — commands (palette additions)

files-new-folder-with-selection = Nova pasta com a seleção
# $count is always two or more; the single-item case uses
# files-new-folder-with-selection.
files-new-folder-with-count =
    { $count ->
        [one] Nova pasta com { $count } item
        [many] Nova pasta com { $count } itens
       *[other] Nova pasta com { $count } itens
    }


## Files — command palette

# The panel opened with Ctrl+P: type a few letters of a command's name to run it.
files-palette-placeholder = Executar um comando
files-palette-no-matches = Nenhum comando corresponde
files-palette-menu-item = Paleta de comandos…
# $count is how many commands the palette is offering; announced when it opens.
files-palette-opened =
    { $count ->
        [one] Paleta de comandos, { $count } comando
        [many] Paleta de comandos, { $count } comandos
       *[other] Paleta de comandos, { $count } comandos
    }

files-command-group-go = Ir
files-command-group-file = Arquivo
files-command-group-edit = Editar
files-command-group-view = Visualizar

files-command-back = Voltar
files-command-forward = Avançar
files-command-up = Pasta superior
files-command-go-to-path = Ir para o caminho
files-command-go-to-place = Ir para o local
files-command-undo = Desfazer
files-command-select-all = Selecionar tudo
files-command-select-matching = Selecionar correspondentes
files-command-move-to = Mover para a pasta
files-command-change-view = Alterar visualização
files-command-sort-by = Ordenar por
files-command-show-hidden = Mostrar arquivos ocultos
files-command-hide-hidden = Ocultar arquivos ocultos
files-command-quick-look = Visualização rápida
files-command-search = Buscar
files-command-recognise-text = Executar reconhecimento de texto
files-recognise-no-pictures = Não há texto para ler aqui

# The non-editable prefix the palette's field wears while an argument is being
# typed. A colon and a space are added after it.
files-command-go-to-path-prompt = Ir para o caminho
files-command-go-to-place-prompt = Ir para o local
files-command-rename-prompt = Renomear para
files-command-new-folder-prompt = Nova pasta chamada
files-command-change-view-prompt = Visualização
files-command-sort-by-prompt = Ordenar por
files-command-search-prompt = Buscar por
files-command-select-matching-prompt = Selecionar correspondentes a
files-command-move-to-prompt = Mover para
files-command-rename-many-prompt = Renomear para

# The one-word name of what a command is asking for, shown dimmed after its
# title in the list.
files-command-arg-path = caminho
files-command-arg-place = local
files-command-arg-name = nome
files-command-arg-view = visualização
files-command-arg-sort = chave
files-command-arg-query = texto
files-command-arg-pattern = padrão

files-view-list = Lista
files-view-grid = Grade
files-view-columns = Colunas
# Refused when a name could not belong to a file — empty, or with a slash in it.
files-name-invalid = Esse não é um nome que um arquivo possa ter
files-no-pattern = Digite um padrão, como *.png
files-nothing-matches = Nada corresponde a “{ $pattern }”

# Renaming a selection from one pattern — see `rename.rs` for the pattern.
files-rename-many = Renomear { $count } itens
# The dry run's summary line under the palette's rows.
files-rename-preview = Renomeia { $count } de { $total }
files-rename-preview-unchanged = Nada mudaria
files-rename-conflicts = { $count ->
    [one] Um nome já está em uso
    [many] { $count } nomes já estão em uso
   *[other] { $count } nomes já estão em uso
}
files-rename-invalid = { $count ->
    [one] Um nome ficaria vazio
    [many] { $count } nomes ficariam vazios
   *[other] { $count } nomes ficariam vazios
}
files-renamed-count = { $count } itens renomeados

# Scripts in ~/.config/otto/files-scripts/; see components/otto-files/src/scripts.rs.
files-script-running = Executando { $title }…
files-script-failed-quietly = O script falhou sem dizer por quê
files-script-timed-out = O script demorou demais
files-nothing-selected = Nada está selecionado
files-cant-move-into-itself = Uma pasta não pode ser movida para dentro de si mesma
# $count is how many entries a pattern selected.
files-selected-count =
    { $count ->
        [one] { $count } item selecionado
        [many] { $count } itens selecionados
       *[other] { $count } itens selecionados
    }
files-name-taken = “{ $name }” já está lá


## Files — status (palette additions)

files-undo-new-folder-with-selection = Nova pasta com a seleção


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
bar-battery-remaining = Bateria { $percent }% — { $time } restantes
bar-battery-charging-time = Bateria { $percent }% — carga completa em { $time }
bar-battery-full = Bateria { $percent }% — totalmente carregada
bar-battery-charging = Bateria { $percent }% — carregando
bar-battery-plugged = Bateria { $percent }% — conectada, sem carregar
bar-cpu-frequency = CPU { $avg } GHz em média, pico de { $max } GHz
bar-cpu-governor = Governador: { $governor }
bar-power-saver = Economia de energia
bar-power-balanced = Equilibrado
bar-power-performance = Desempenho
bar-power-settings = Configurações de energia…
bar-keyboard-settings = Configurações do teclado…
bar-notifications-do-not-disturb = Não perturbe
bar-notifications-settings = Ajustes de notificações…
bar-notifications-label = Notificações
bar-notifications-label-dnd = Notificações, Não perturbe ativado
bar-keyboard-layout-label = Layout do teclado: { $layout }
bar-otto-menu = Otto
bar-otto-update-available = Nova versão disponível…
bar-otto-about = Sobre o Otto
bar-otto-settings = Configurações…
bar-otto-lock = Bloquear tela
bar-otto-lock-shortcut = Ctrl+Alt+Esc
bar-otto-log-out = Encerrar sessão
# The menu under the focused application's name in the top bar.
bar-app-minimize = Minimizar
bar-app-quit = Encerrar { $app }
bar-logout-title = Encerrar sessão agora?
bar-logout-body = Primeiro seus apps serão solicitados a fechar, para que nada não salvo se perca.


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
settings-not-set = Não definido
# The button that opens the file picker, and the field beside it before a file
# has been chosen.
settings-choose = Escolher…
settings-no-file-chosen = Nenhum arquivo escolhido
settings-choose-background-image = Escolher uma imagem de plano de fundo

# The settings window's title bar. $pane is the selected pane's name.
settings-window-title = Configurações do Otto — { $pane }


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
schema-screen-scale-label = Escala do monitor
schema-screen-scale-description = Fator de escala global aplicado à área de trabalho.
schema-theme-scheme-label = Esquema de cores
schema-theme-scheme-description = Esquema de cores claro ou escuro.
schema-accent-color-label = Cor de destaque
schema-accent-color-description = Um nome da paleta, que acompanha os esquemas claro e escuro, ou uma cor #RRGGBB.
schema-rounded-corners-label = Cantos arredondados
schema-rounded-corners-description = O Dock, a barra superior, as decorações de janela e os painéis da área de trabalho.
schema-frosting-label = Efeito fosco
schema-frosting-description = O material translúcido e desfocado atrás do dock, da barra superior, do lançador e dos painéis da área de trabalho.
schema-window-controls-side-label = Controles da janela
schema-window-controls-side-description = Em que extremidade da barra de título ficam os controles de fechar, minimizar e ampliar.
schema-show-maximize-button-label = Botão de maximizar
schema-show-maximize-button-description = Mostra o controle de ampliar na barra de título de uma janela. Desativado por padrão: um clique duplo na barra de título amplia a janela de qualquer forma.
schema-font-family-label = Fonte da interface
schema-font-family-description = Família de fonte usada pela própria interface do Otto.
schema-desk-enabled-label = Mostrar arquivos na área de trabalho
schema-desk-enabled-description = Os arquivos da pasta Área de trabalho, atrás das janelas.
schema-canvas-width-label = Largura da tela lateral
schema-canvas-width-description = Largura da tela lateral, em pontos lógicos. Tudo nela é desenhado com essa largura.
schema-canvas-show-in-expose-label = Mostrar a tela lateral no Exposé
schema-canvas-show-in-expose-description = Mostra a tela lateral à direita do Exposé. Desativado, ela some enquanto o Exposé está aberto.
schema-desktop-widget-label = Widget do plano de fundo
schema-desktop-widget-description = Uma página em tela cheia sobre o plano de fundo, atrás das janelas. Precisa do ewwii.
schema-topbar-show-clock-label = Mostrar data e hora
schema-topbar-show-clock-description = O relógio na ponta direita da barra superior.
schema-topbar-clock-format-label = Formato do relógio
schema-topbar-clock-format-description = Como a barra superior escreve a data e a hora, em formato strftime. Vazio segue o idioma.
schema-topbar-show-app-menu-label = Mostrar menus dos aplicativos
schema-topbar-show-app-menu-description = Os menus do aplicativo em uso, ao lado do nome dele na barra superior.
schema-background-color-label = Cor do plano de fundo
schema-background-color-description = Cor do plano de fundo da área de trabalho, como uma string hexadecimal: o degradê mostrado sem imagem e o que aparece em volta de uma imagem ajustada ou centralizada.
schema-background-image-label = Imagem do plano de fundo
schema-background-image-description = Caminho da imagem de plano de fundo da área de trabalho. Vazio para nenhuma.
schema-background-mode-label = Ajuste do plano de fundo
schema-background-mode-description = Como a imagem do plano de fundo preenche a tela.
schema-background-position-x-label = Posição horizontal do plano de fundo
schema-background-position-x-description = Qual parte de uma imagem do plano de fundo cortada aparece, e onde fica uma menor, de 0 (esquerda) a 1 (direita).
schema-background-position-y-label = Posição vertical do plano de fundo
schema-background-position-y-description = Qual parte de uma imagem do plano de fundo cortada aparece, e onde fica uma menor, de 0 (topo) a 1 (base).
schema-background-zoom-label = Zoom do plano de fundo
schema-background-zoom-description = Ampliação de uma imagem do plano de fundo que preenche a tela ou se estende pelos monitores, a partir de 1 (cobre a tela na medida exata).
schema-cursor-theme-label = Tema do cursor
schema-cursor-theme-description = Nome do tema XCursor.
schema-cursor-size-label = Tamanho do cursor
schema-cursor-size-description = Tamanho do cursor em pixels lógicos.
schema-icon-theme-label = Tema de ícones
schema-icon-theme-description = Nome do tema de ícones. Vazio para detecção automática.
schema-gtk-theme-label = Tema do GTK
schema-gtk-theme-description = Nome do tema GTK repassado aos clientes. Vazio para detecção automática.
schema-locales-label = Idiomas
schema-locales-description = Idiomas preferidos, do mais preferido ao menos.

# --- tiling ---
schema-tiling-decoration-label = Decoração lado a lado
schema-tiling-decoration-description = Quanta decoração uma janela mantém enquanto está lado a lado: uma barra com a altura de uma linha de texto, com o título e um botão de fechar, ou nenhuma barra, com a janela ativa marcada por uma borda muito fina.
schema-tiling-inner-gap-label = Espaço entre as janelas
schema-tiling-inner-gap-description = Pixels lógicos deixados entre duas janelas vizinhas.
schema-tiling-outer-gap-label = Espaço ao redor das janelas
schema-tiling-outer-gap-description = Pixels lógicos deixados entre as janelas e a borda da tela.
schema-tiling-smart-gaps-label = Sem espaçamento com uma única janela
schema-tiling-smart-gaps-description = Uma área de trabalho com uma única janela não deixa espaçamento algum, para que uma janela sozinha não pareça recuada sem motivo.
schema-tiling-resize-step-label = Passo de redimensionamento
schema-tiling-resize-step-description = Quanto um contêiner muda a cada passo de redimensionamento pelo teclado, como fração da sua largura ou altura.
schema-tiling-layout-duration-label = Animação da disposição
schema-tiling-layout-duration-description = Segundos que leva uma mudança de disposição: uma janela que entra na árvore ou sai dela, um movimento, uma troca, uma equalização. Zero muda de imediato.
schema-tiling-layout-bounce-label = Rebote da disposição
schema-tiling-layout-bounce-description = Quanto uma mudança de disposição passa do alvo antes de se acomodar. Zero se acomoda sem passar.
schema-tiling-mode-duration-label = Animação do modo lado a lado
schema-tiling-mode-duration-description = Segundos que a área de trabalho leva para se reorganizar quando o modo lado a lado é ligado ou desligado e cada janela voa até sua célula. Zero muda de imediato.
schema-tiling-mode-bounce-label = Rebote do modo lado a lado
schema-tiling-mode-bounce-description = Quanto essa reorganização passa do alvo antes de se acomodar.

# --- dock ---
schema-dock-size-label = Tamanho
schema-dock-size-description = Multiplicador do tamanho do Dock.
schema-dock-position-label = Posição na tela
schema-dock-position-description = Borda da tela em que o Dock fica.
schema-dock-autohide-label = Ocultar automaticamente
schema-dock-autohide-description = Ocultar o Dock até que o ponteiro alcance sua borda da tela.
schema-dock-magnification-label = Ampliação
schema-dock-magnification-description = Aumentar os ícones sob o ponteiro.
schema-dock-genie-scale-label = Nível de ampliação
schema-dock-genie-scale-description = Quanto os ícones sob o ponteiro aumentam.
schema-dock-genie-span-label = Alcance da ampliação
schema-dock-genie-span-description = Quantos ícones vizinhos a ampliação alcança.
schema-dock-colorize-icons-label = Colorir ícones
schema-dock-colorize-icons-description = Colorir os ícones do Dock com uma única cor.
schema-dock-colorize-color-label = Cor dos ícones
schema-dock-colorize-color-description = Cor usada para colorir os ícones do Dock, como uma string hexadecimal.
schema-dock-colorize-intensity-label = Intensidade da cor dos ícones
schema-dock-colorize-intensity-description = Com que intensidade a cor é aplicada.

# --- general ---
schema-keyboard-repeat-delay-label = Atraso de repetição de tecla
schema-keyboard-repeat-delay-description = Milissegundos que uma tecla é mantida pressionada antes de começar a se repetir.
schema-keyboard-repeat-rate-label = Taxa de repetição de tecla
schema-keyboard-repeat-rate-description = Repetições por segundo enquanto uma tecla é mantida pressionada.

# --- input ---
schema-input-xkb-layout-label = Layout do teclado
schema-input-xkb-layout-description = Nomes de layout XKB, separados por vírgulas; o primeiro fica ativo ao iniciar. Vazio usa o padrão do sistema.
schema-input-xkb-variant-label = Variante do teclado
schema-input-xkb-variant-description = Nomes de variante XKB, separados por vírgulas, uma por layout. Vazio usa a variante padrão de cada layout.
schema-input-xkb-options-label = Opções do teclado
schema-input-xkb-options-description = Strings de opções XKB.
schema-input-show-layout-in-bar-label = Mostrar layout na barra
schema-input-show-layout-in-bar-description = Mostra o layout de teclado ativo no otto-bar quando há mais de um.
schema-input-press-and-hold-accents-label = Acentos ao manter pressionado
schema-input-press-and-hold-accents-description = Manter pressionada uma letra como e ou n mostra suas formas acentuadas no cursor de texto em vez de repeti-la.
schema-input-caps-lock-dictation-label = Ditar com Caps Lock
schema-input-caps-lock-dictation-description = O Caps Lock inicia e para o ditado em vez de travar as maiúsculas, e a luz dele fica acesa enquanto o ditado escuta.
schema-input-tap-enabled-label = Tocar para clicar
schema-input-tap-enabled-description = Tratar um toque no trackpad como um clique.
schema-input-tap-drag-enabled-label = Tocar e arrastar
schema-input-tap-drag-enabled-description = Iniciar um arraste a partir de um toque seguido de contato mantido.
schema-input-tap-drag-lock-enabled-label = Bloqueio de arraste
schema-input-tap-drag-lock-enabled-description = Manter um toque-arraste durante um breve levantamento do dedo.
schema-input-touchpad-click-method-label = Método de clique
schema-input-touchpad-click-method-description = Se um clique é determinado pela quantidade de dedos ou por áreas de botão.
schema-input-touchpad-dwt-enabled-label = Desativar ao digitar
schema-input-touchpad-dwt-enabled-description = Ignorar o trackpad enquanto o teclado está em uso.
schema-input-touchpad-natural-scroll-enabled-label = Rolagem natural
schema-input-touchpad-natural-scroll-enabled-description = O conteúdo acompanha os dedos.
schema-input-touchpad-left-handed-label = Canhoto
schema-input-touchpad-left-handed-description = Trocar os botões principal e secundário.
schema-input-touchpad-middle-emulation-enabled-label = Emulação de clique do meio
schema-input-touchpad-middle-emulation-enabled-description = Pressionar os dois botões juntos equivale a um clique do meio.
schema-input-scroll-speed-label = Velocidade de rolagem
schema-input-scroll-speed-description = Multiplicador de software aplicado aos eventos de rolagem.
schema-input-pointer-accel-speed-label = Velocidade do ponteiro
schema-input-pointer-accel-speed-description = Aceleração do ponteiro, de -1 (mais lento) a 1 (mais rápido).
schema-input-pointer-accel-profile-label = Aceleração do ponteiro
schema-input-pointer-accel-profile-description = Constante é a velocidade bruta; adaptativa segue a curva do libinput.

# --- audio ---
schema-audio-sound-enabled-label = Sons da interface
schema-audio-sound-enabled-description = Reproduzir um retorno sonoro para eventos da interface.
schema-audio-sound-theme-label = Tema de som
schema-audio-sound-theme-description = Nome do tema de som XDG. Vazio para detecção automática.

# --- power_management ---
schema-power-management-manage-lid-switch-label = Controlar o interruptor da tampa
schema-power-management-manage-lid-switch-description = Deixar o Otto agir sobre a tampa em vez de deixar isso a cargo do logind.
schema-power-management-on-lid-close-label = Ao fechar a tampa
schema-power-management-on-lid-close-description = O que acontece quando a tampa do notebook é fechada. Entra em repouso conforme o Modo de repouso.
schema-power-management-on-power-button-label = Ao pressionar o botão de energia
schema-power-management-on-power-button-description = O que acontece quando o botão físico de energia é pressionado. Repousar segue o Modo de repouso.

# --- lock ---
schema-lock-locker-command-label = Comando da tela de bloqueio
schema-lock-locker-command-description = O bloqueador iniciado para bloquear a sessão.
schema-lock-locker-args-label = Argumentos da tela de bloqueio
schema-lock-locker-args-description = Argumentos passados ao bloqueador.
schema-lock-on-suspend-label = Bloquear quando o computador entrar em repouso
schema-lock-on-suspend-description = Bloquear a tela antes de o computador entrar em repouso, para que ele acorde na tela de bloqueio.

# --- login ---
schema-login-greeter-command-label = Comando da tela de login
schema-login-greeter-command-description = O programa da tela de login iniciado no modo de login.
schema-login-greeter-args-label = Argumentos da tela de login
schema-login-greeter-args-description = Argumentos passados à tela de login.

# --- search ---
schema-search-folders-label = Pastas indexadas
schema-search-folders-description = Pastas em que o índice de arquivos procura, com tudo dentro delas. ~ é a sua pasta pessoal.
schema-search-skip-code-repositories-label = Ignorar repositórios de código
schema-search-skip-code-repositories-description = Deixar de fora qualquer pasta com uma pasta .git dentro.
schema-search-index-removable-drives-label = Pesquisar em unidades removíveis
schema-search-index-removable-drives-description = Indexar pendrives e outras unidades enquanto estão conectados.

# --- rendering ---
schema-rendering-renderer-label = Renderizador
schema-rendering-renderer-description = A API de GPU que o Otto usa para desenhar em uma sessão iniciada pela tela de login. Sessões em janela sempre usam OpenGL.

# --- appswitcher ---
schema-appswitcher-follow-cursor-label = O alternador segue o ponteiro
schema-appswitcher-follow-cursor-description = Mostrar o alternador de aplicativos na saída em que o ponteiro está.
schema-appswitcher-colorize-icons-label = Colorir ícones do alternador
schema-appswitcher-colorize-icons-description = Aplicar a cor dos ícones do Dock também ao alternador de aplicativos. Não faz nada enquanto a cor do Dock está desligada.


## Late additions

# The auto-detect entry in a theme pop-up, offered when no theme is set.
settings-choice-automatic = Automático
settings-choice-system-language = Idioma do sistema


## Accent colour names
##
## The named accents Otto offers. Colour names, translated the way the
## platform names colours — not invented.

settings-choice-accent-blue = Azul
settings-choice-accent-purple = Roxo
settings-choice-accent-pink = Rosa
settings-choice-accent-red = Vermelho
settings-choice-accent-orange = Laranja
settings-choice-accent-yellow = Amarelo
settings-choice-accent-green = Verde
settings-choice-accent-mint = Menta
settings-choice-accent-teal = Azul-petróleo
settings-choice-accent-cyan = Ciano
settings-choice-accent-indigo = Índigo
settings-choice-accent-brown = Marrom
settings-choice-accent-graphite = Grafite
# A workspace nobody has named, in the switcher and expose. `number` counts
# from 1. Follow the platform's own word for a virtual desktop.
workspace-numbered = Área de Trabalho { $number }


## Launcher

# What the search field says when empty. It names the mode, because the
# launcher has three and the field is the only thing that says which is up.
launcher-search-everything = Pesquisar aplicativos e janelas…
launcher-search-apps = Pesquisar aplicativos…
launcher-search-windows = Pesquisar janelas…
# What is typed matched nothing.
launcher-no-results = Nenhum resultado
# Ask mode: what is typed is a request for an AI agent, not a search.
launcher-search-ask = Perguntar a um agente…
# Ask mode, with an agent picked from the list: the empty field says whose
# request it is. { $agent } is the agent's name.
launcher-search-ask-agent = Perguntar a @{ $agent }…
# Ask mode, once a request has been sent: the empty field takes the next one.
launcher-search-ask-more = Fazer outra pergunta…
# Agents mode: what is typed narrows the list of agent sessions to pick one
# to open.
launcher-search-agents = Pesquisar sessões de agente…
# Agents mode: a session in the list. Its title, when it has none yet.
launcher-agents-untitled = Sessão sem título
# Agents mode: what a session in the list is doing, before its folder.
launcher-agents-idle = Inativa
launcher-agents-done = Concluída
launcher-agents-working = Trabalhando
launcher-agents-needs-input = Aguardando resposta
launcher-agents-error = Falhou
launcher-agents-none = Nenhuma sessão de agente ainda
canvas-sessions-heading = Agentes
stash-drop-invite = Solte arquivos aqui para a coleta
# Ask mode: the files that go with a request, under it in the log, or above
# the field before it is sent. { $files } is their names, comma-separated.
# Ask mode, while an existing session is being opened to continue it.
launcher-ask-opening = Abrindo a sessão…
launcher-ask-loading = Carregando a conversa…
# The session is going to its terminal window.
launcher-ask-handing-over = Continuando no terminal…
launcher-ask-handing-over-busy = Terminando o que está em andamento e continuando no terminal…
# The terminal window's title, as the dock shows it.
launcher-ask-window-title = Ask: @{ $agent }: { $title }
launcher-ask-window-title-agent = Ask: @{ $agent }
launcher-ask-window-title-plain = Ask: { $title }
launcher-ask-window-title-bare = Ask
# Ask mode: the last line of the log above the field, saying what the agent is
# doing now.
launcher-ask-starting = Iniciando { $agent }…
launcher-ask-starting-agent = Iniciando o agente…
launcher-ask-thinking = Pensando…
launcher-ask-writing = Escrevendo…
launcher-ask-running = Executando { $tool }…
launcher-ask-working = Trabalhando…
launcher-ask-sending = Enviando a próxima mensagem…
# The agent asked for permission; its answers are the rows under the field.
launcher-ask-waiting = Aguardando uma resposta abaixo
# Ask mode: the line under the status naming the agent and the mode it is in.
# The agent is shown as a handle, like "@Claude"; the mode's name follows in a
# pill of its own, and the hint after it, only when the agent has more than one
# mode. Keep the hint's brackets: they hold it apart from the mode.
launcher-ask-agent = @{ $agent }
launcher-ask-mode-hint = (Shift+Tab para alternar)
# Ask mode: a tool call the agent made, in the log. { $tool } is the command or
# file, as the agent names it.
launcher-ask-step-running = ▸ { $tool }
launcher-ask-step-done = ✓ { $tool }
launcher-ask-step-failed = ✗ { $tool }
launcher-ask-step-denied = Negado: { $tool }
# Ask mode: under a request in the log, what became of it.
launcher-ask-queued = Na fila
launcher-ask-cancelled = Cancelada
launcher-ask-failed = Falhou: { $error }
# Ask mode, when the agent service is not running to take a request.
launcher-ask-unreachable = O serviço de agentes não está em execução
# Ask mode: the agent asked the person something (a choice, a value, a link to
# open). The rows under the field are the answers; these are their labels.
launcher-input-yes = Sim
launcher-input-no = Não
launcher-input-continue = Continuar
launcher-input-skip = Pular esta
launcher-input-decline = Não responder
launcher-input-open-link = Abrir o link
# Sends a request that only asked to open a link.
launcher-input-done = Concluído
launcher-input-send = Enviar respostas
# Beside an option the agent suggests.
launcher-input-suggested = Sugerida
# What the empty field says while it takes the answer.
launcher-input-type-answer = Sua resposta…
launcher-input-type-number = Um número…
launcher-input-type-other = Ou uma resposta sua…
# In the log, above a question when the agent asked several.
launcher-input-progress = Pergunta { $current } de { $total }
# In the log, a question already answered, and its answer.
launcher-input-answer = { $question }: { $answer }
launcher-input-skipped = Pulada
# In the log, under a request nobody answered the usual way.
launcher-input-declined = Recusada
launcher-input-dismissed = Descartada
launcher-input-unanswered = Sem resposta
# In the log, under a question, when the answer typed can’t be taken.
launcher-input-error-empty = Esta precisa de uma resposta
launcher-input-error-number = Precisa ser um número
launcher-input-error-integer = Precisa ser um número inteiro
launcher-input-error-min = No mínimo { $min }
launcher-input-error-max = No máximo { $max }
launcher-input-error-short = Caracteres: no mínimo { $min }
launcher-input-error-long = Caracteres: no máximo { $max }
launcher-input-error-pick-min = Opções: no mínimo { $min }
launcher-input-error-pick-max = Opções: no máximo { $max }

# The badge on a result row, saying what kind of thing it is. Very short —
# it sits in a small pill beside the result.
launcher-badge-app = App
launcher-badge-window = Janela
launcher-badge-calc = Calc


## Agent service

## The dialog otto-agents puts up when an agent asks to use a tool. The
## sentence is composed by the service and drawn by the islands.

# { $agent } is the agent's name; { $action } one of the phrases below.
agents-permission-title = { $agent } quer { $action }
# What the tool does, by kind. Each completes "{ $agent } wants to …".
agents-permission-read = ler um arquivo
agents-permission-edit = editar um arquivo
agents-permission-delete = excluir um arquivo
agents-permission-move = mover um arquivo
agents-permission-search = buscar
agents-permission-execute = executar um comando
agents-permission-fetch = obter conteúdo da web
agents-permission-switch-mode = mudar seu funcionamento
agents-permission-tool = usar uma ferramenta
# The dialog's body: the session's folder, as ~/… when it is under home.
agents-permission-in-folder = em { $folder }
# The dialog's own words for the answer buttons, chosen by the option's kind
# rather than the agent's label, which the agent could word misleadingly.
agents-permission-allow = Permitir
agents-permission-allow-always = Permitir sempre
agents-permission-reject = Recusar
agents-permission-reject-always = Nunca permitir
# The button that hands the question to the Ask window instead.
agents-permission-open-in-ask = Abrir no Ask
# The same button for a session started in Preview about a file: the
# question opens there, beside the file. Use the app's name as in its menu entry.
agents-permission-open-in-preview = Abrir no Studio


## Emoji picker

# What the search field says when empty.
emoji-search = Pesquisar emojis…
# Shown in the grid when nothing matches what was typed.
emoji-no-results = Nenhum emoji encontrado
# The section and tab titles. These are Unicode's own category names, and
# the CLDR translations of them are the reference where one exists.
emoji-group-recent = Recentes
emoji-group-smileys = Smileys e emoções
emoji-group-people = Pessoas e corpo
emoji-group-nature = Animais e natureza
emoji-group-food = Comida e bebida
emoji-group-travel = Viagens e lugares
emoji-group-activities = Atividades
emoji-group-objects = Objetos
emoji-group-symbols = Símbolos
emoji-group-flags = Bandeiras


## Login, lock and authentication
##
## The greeter, the lock screen, and the panel both of them draw. Text that
## arrives from PAM or greetd at runtime is not here: those localise
## themselves, and restating them would be guessing at another program's words.
# Button under the login/lock card, offered only while the fingerprint reader
# is being waited on: it abandons the finger and asks for a password instead.
# The button sizes itself to the text, but it sits on a card 380pt wide — keep
# it to roughly 20 characters so it does not overhang.
auth-enter-password = Inserir senha

# Stands in for the person's name above the field when nobody has been
# identified yet — the greeter before a username is typed. Drawn 22pt bold and
# centred on a 380pt card; two or three words at most.
auth-sign-in = Fazer login

# strftime pattern for the time in the large clock above the login/lock card,
# not prose: only the %-codes and the separators between them are yours.
# Change it where the local convention differs — %-I:%M %p for a 12-hour
# locale. The digits render at 46pt, so keep the result short.
auth-clock-time-format = %H:%M

# strftime pattern for the date under that clock, again not prose. Reorder the
# parts and change the punctuation to suit the locale (German would be
# "%A, %-d. %B"); the weekday and month names are translated by the system, so
# do not spell them out here. Renders at 15pt in a 360pt box.
auth-clock-date-format = %A, %-d de %B

### otto-greeter — the login screen shown before any session exists.
### Everything here is drawn on the login card, centred on the wallpaper.
### The card is narrow: prompts sit above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field while the login screen is asking who is logging
# in. One line, above a text field roughly 20 characters wide — keep it to one
# or two words.
greeter-prompt-username = Nome de usuário

# Label above the input field once a password is what is being asked for.
# Replaces the username label in the same place, same width.
greeter-prompt-password = Senha

# Label above the field during the pause between the username being submitted
# and the login service asking its first question. It replaces the prompt, so
# it must fit the same one-line slot. Ends in an ellipsis: work is in progress.
greeter-prompt-authenticating = Autenticando…

# Status line under the field: the login service (greetd) could not be reached
# or stopped responding mid-login. { $error } is the operating system's own
# error text and arrives in English. The line is clipped, not wrapped, so keep
# the part before the error short.
greeter-error-service-unavailable = Serviço de login indisponível: { $error }

# Status line under the field: the login service closed the connection while a
# login was in progress. The screen has returned to the username field.
greeter-error-service-gone = O serviço de login encerrou a conexão

# Status line under the field: the session was asked to start and the login
# screen is still here several seconds later, so the session did not launch.
# { $session } is the session's own name from its .desktop file ("Otto",
# "GNOME") and is never translated.
greeter-error-session-did-not-start = A sessão { $session } não iniciou

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the session starts. One short line.
greeter-status-authenticated = Autenticado

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
greeter-status-place-finger = Coloque o dedo no leitor

# As above, for a swipe reader rather than one you rest a finger on.
greeter-status-swipe-finger = Deslize o dedo no leitor

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names, in the middle of the sentence
# — reorder the line freely, but keep it to the same one clipped line. The
# lock screen says the same thing in lock-status-*-named-finger; the two are
# separate keys because the two screens are separate places.
greeter-status-place-named-finger = Coloque { $finger } no leitor
greeter-status-swipe-named-finger = Deslize { $finger } no leitor

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
greeter-status-no-match = Impressão digital não reconhecida

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
greeter-status-waiting-for-reader = Aguardando o leitor de digitais…

# Replaces the input field entirely once the login has succeeded and the
# session is being launched. Centred on the card, one short line.
greeter-status-starting-session = Iniciando a sessão…

# Status line under the field: the system refused the suspend request from the
# login screen (a policy decision, not a failure). One short line.
greeter-power-suspend-denied = Sem permissão para suspender

# As above, for the restart request.
greeter-power-restart-denied = Sem permissão para reiniciar

# As above, for the shut down request.
greeter-power-shutdown-denied = Sem permissão para desligar

# Status line under the field: the suspend request could not be run at all —
# the system tool behind it is missing or failed to launch. One short line.
greeter-power-suspend-failed = Não foi possível suspender

# As above, for the restart request.
greeter-power-restart-failed = Não foi possível reiniciar

# As above, for the shut down request.
greeter-power-shutdown-failed = Não foi possível desligar

### otto-lock — the lock screen shown over a running session.
### Everything here is drawn on the unlock card, centred on each screen.
### The card is narrow: the prompt sits above the input field and status lines
### sit under it, both on a single line that is clipped rather than wrapped.

# Label above the input field on the lock screen. Also the fallback when the
# authentication stack asks a question with no readable text of its own.
# One line, above a field roughly 20 characters wide — one or two words.
lock-prompt-password = Senha

# Status line under the fingerprint mark once a fingerprint has been
# recognised, just before the screen unlocks. One short line.
lock-status-authenticated = Autenticado

# Status line under the fingerprint mark while the reader is waiting for a
# finger, when the module did not say which finger it wants. One line, clipped
# at roughly 40 characters.
lock-status-place-finger = Coloque o dedo no leitor

# As above, for a swipe reader rather than one you rest a finger on.
lock-status-swipe-finger = Deslize o dedo no leitor

# As the two above, but the reader named the finger it has enrolled.
# { $finger } is one of the auth-finger-* names below, in the middle of the
# sentence — reorder the line freely, but keep it to the same one clipped line.
lock-status-place-named-finger = Coloque { $finger } no leitor
lock-status-swipe-named-finger = Deslize { $finger } no leitor

# The ten fingers a fingerprint reader can ask for by name, as they appear
# inside the two lines above and nowhere else. Lower case, no article: the
# sentence supplies it. If the local grammar needs an article or a possessive
# glued to the name, move it out of the sentence and into these instead.
auth-finger-left-thumb = o polegar esquerdo
auth-finger-left-index = o indicador esquerdo
auth-finger-left-middle = o dedo médio esquerdo
auth-finger-left-ring = o anelar esquerdo
auth-finger-left-little = o dedo mínimo esquerdo
auth-finger-right-thumb = o polegar direito
auth-finger-right-index = o indicador direito
auth-finger-right-middle = o dedo médio direito
auth-finger-right-ring = o anelar direito
auth-finger-right-little = o dedo mínimo direito

# Status line under the fingerprint mark when the reader looked at a finger and
# did not recognise it. The reader asks again straight afterwards, so this is a
# statement, not an instruction. One line.
lock-status-no-match = Impressão digital não reconhecida

# Status line under the field when a password has been typed and submitted but
# the fingerprint reader still holds the conversation, so nothing can be sent
# yet. Tells the user the delay is the reader, not a failure. One line.
lock-status-waiting-for-reader = Aguardando o leitor de digitais…

# Status line under the field: the lock screen could not work out whose
# session it is locking, so there is no account to authenticate against.
# Rare, and not recoverable from the lock screen. One line.
lock-error-no-user = Nenhum usuário para autenticar

# Status line under the field: the authentication stack stopped answering
# part-way through an attempt. The card offers another try afterwards.
lock-error-service-failed = Falha no serviço de autenticação

# Status line under the field: the account name of the locked session cannot
# be used for authentication (it contains something the stack rejects).
lock-error-invalid-user = Nome de usuário inválido

# Status line under the field: the authentication stack could not be started
# at all, so no password can be checked.
lock-error-unavailable = A autenticação está indisponível

# Status line under the field: an attempt failed and the authentication stack
# gave no reason. { $status } is its numeric result code, shown so a support
# request has something to quote; do not translate it.
lock-error-auth-failed = Falha na autenticação ({ $status })

# Status line under the field: the system refused the suspend request from the
# lock screen (a policy decision, not a failure). One short line.
lock-power-suspend-denied = Sem permissão para suspender

# As above, for the restart request.
lock-power-restart-denied = Sem permissão para reiniciar

# As above, for the shut down request.
lock-power-shutdown-denied = Sem permissão para desligar

# Status line under the field: the suspend request could not be run at all.
# { $error } is the operating system's own error text and arrives in English.
# The line is clipped, not wrapped, so keep the part before the error short.
lock-power-suspend-failed = Não foi possível suspender: { $error }

# As above, for the restart request.
lock-power-restart-failed = Não foi possível reiniciar: { $error }

# As above, for the shut down request.
lock-power-shutdown-failed = Não foi possível desligar: { $error }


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
peek-fact-size = Tamanho
# Column heading for an image's or a video's pixel dimensions. Max ~12 characters.
peek-fact-dimensions = Dimensões
# Column heading for a video's or an audio track's running time. Max ~12 characters.
peek-fact-duration = Duração
# Column heading for an image's total pixel count, in megapixels. Max ~12 characters.
peek-fact-pixels = Pixels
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
peek-fact-year = Ano

# Subtitle of the card for a file that is zero bytes long. Shown under the
# file's name in place of its type.
peek-empty-file = Arquivo vazio
# Subtitle for an image with too many pixels to decode safely. Its real
# dimensions are still listed below it.
peek-image-too-large = Muito grande para visualizar
# The value beside "Pixels" on that card. $count is a whole number of
# megapixels.
peek-megapixels =
    { $count ->
        [one] { $count } megapixel
        [many] { $count } megapixels
       *[other] { $count } megapixels
    }
# Subtitle for a PDF when no page rasteriser is installed. $packages is a
# comma-separated list of package names — pdftoppm's package and so on — and
# is not translated. Wraps to two lines if it has to.
peek-pdf-install-rasteriser = Para ver as páginas, instale um destes: { $packages }
# Which page of a PDF the panel is showing, in the corner of its title strip.
# $page and $pages are whole numbers. Very little room — keep it to a few
# characters, and drop the word for "page" if the language can.
peek-page-of = { $page } / { $pages }


## Preview — chat

# The chat field beside a file in Preview, before anything is typed.
# $name is the file's name.
preview-chat-placeholder = Pergunte sobre { $name }
# Shown in the empty chat beside a file, until something is asked.
preview-chat-empty = Pergunte a um agente sobre este arquivo ou peça para alterá-lo.
# Over the chat field in Preview, when marks drawn on the file will go with
# the next message. $marks lists their numbers ("1, 2"); $count is how many.
preview-chat-marks = { $count ->
    [one] A marca { $marks } vai com a sua mensagem
   *[other] As marcas { $marks } vão com a sua mensagem
}


## Peek — listings
##
## A folder or an archive is previewed as a list of what is inside, with one
## summary line under it.

# Summary line for a folder with nothing in it.
peek-empty-folder = Pasta vazia
# Summary line for a folder or archive: how many entries it holds. Hidden
# entries are counted.
peek-item-count =
    { $count ->
        [one] { $count } item
        [many] { $count } itens
       *[other] { $count } itens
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
peek-error-not-previewable = este não é um arquivo que possa ser visualizado
# The file's metadata could not be read.
peek-error-stat-file = não é possível obter os dados do arquivo: { $error }
# The file's bytes could not be read. Also used by the text previewer.
peek-error-read-file = não é possível ler o arquivo: { $error }
# The file cannot be rewound, so it cannot be identified and then read.
peek-error-not-seekable = o arquivo não permite reposicionamento
# The worker refused to parse the file because it could not confine itself
# first. Parsing an untrusted file uncontained is not something Otto does.
peek-error-sandbox = não foi possível isolar o visualizador: { $error }

# Image previewer.
peek-error-read-image = não é possível ler a imagem: { $error }
# The bytes are an image format this build has no decoder for.
peek-error-image-unsupported = esta compilação não decodifica este formato de imagem
peek-error-image-no-size = a imagem não informa seu tamanho
peek-error-image-decode = a imagem não foi decodificada: { $error }
peek-error-image-readback = não foi possível reler a imagem decodificada

# SVG previewer. "the drawing" means the SVG, as distinct from a photograph.
peek-error-read-drawing = não é possível ler o desenho: { $error }
peek-error-drawing-parse = não foi possível interpretar o desenho
peek-error-drawing-surface = nenhuma superfície para exibi-lo
peek-error-drawing-readback = não foi possível reler o desenho

# Text previewer: the bytes are not text in UTF-8 or in Latin-1.
peek-error-not-text = este arquivo não é texto em nenhuma codificação que o Otto lê

# PDF previewer.
peek-error-read-document = não é possível ler o documento: { $error }
peek-error-page-readback = não foi possível ler a página renderizada

# Folder listing.
peek-error-read-folder = não é possível ler a pasta

## The worker process itself failed. "the previewer" is the separate program
## that parses the file; a person never sees it by name anywhere else, so
## describing it as "the previewer" rather than naming it is deliberate.

peek-error-previewer-missing = não é possível encontrar o visualizador: { $error }
peek-error-previewer-start = não é possível iniciar o visualizador: { $error }
peek-error-previewer-no-output = o visualizador não produziu nada
peek-error-previewer-unreadable = o visualizador produziu algo ilegível
peek-error-previewer-failed = o visualizador falhou: { $error }
# The worker was still going after the deadline and was killed.
peek-error-timeout = este arquivo demorou demais para ser visualizado

## Islands
##
## The dynamic island: the small dark bubble at the top of the screen that
## grows into a notification card, and the permission dialogs the portal
## raises through it. Space is very tight — a card is about 320 px wide and
## 64 px tall, drawn at 9–13 px.


## Islands — notification card

islands-music-elsewhere = Tocando em outro dispositivo
islands-dictation = Ouvindo…
islands-dictation-sending = Enviando…
islands-dictation-needs-model = O ditado precisa de um modelo
islands-dictation-needs-model-body = Clique para baixar um nos Ajustes

# The button that dismisses a notification card. Drawn inside a fixed 40 px
# column at 9 px, so it must fit in roughly 7 characters — a shorter word is
# better than a truer one here.
islands-close = Fechar

# Age of a notification, shown at the bottom right of its card. Under a
# minute old.
islands-elapsed-just-now = agora mesmo
# Age of a notification between one minute and an hour old. $count is whole
# minutes. English abbreviates hard ("5m ago") because there is no room for
# more; keep it to about 7 characters.
islands-elapsed-minutes = há { $count } min
# Age of a notification an hour or more old. $count is whole hours. Same
# width constraint as above.
islands-elapsed-hours = há { $count } h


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
islands-dialog-deny = Negar


## Islands — agents' questions
##
## An agent (Claude, say) asking the person something: one question a page,
## with the options as rows beneath it. The dialog owns these words, not the
## agent — only the question and its options come from the agent itself.
## Buttons sit side by side and narrow: one word each.

# Sends the answers back to the agent, on the last (or only) question.
islands-dialog-answer = Responder
# Leaves every question unanswered and lets the agent carry on without them.
islands-dialog-skip = Pular
# Goes on to the next question, keeping what has been picked so far. Shown in
# the place of "Answer" until the last question.
islands-dialog-next = Avançar
# Goes back to the question before. A small button at the top-left corner; the
# chevron pointing back is drawn, so the word alone belongs here.
islands-dialog-back = Voltar
# Which question of how many this is: a caption on its own line between the
# options and the buttons, shown whenever there is more than one question.
islands-dialog-page = { $current } de { $total }
# Under a question that takes any number of answers, where the rows are
# toggles rather than a single choice. No full stop: it is a hint, not a
# sentence of instructions.
islands-dialog-multi-hint = Escolha todas as que se aplicam


## Accessibility
##
## Spoken by a screen reader, never drawn on screen, so these are the only
## strings in the catalogue with no width limit — say the whole thing rather
## than abbreviating. They name parts of the desktop a sighted person
## recognises by shape: read them as answers to "what is this?".

a11y-dock = Dock
a11y-app-running = Em execução
a11y-app-not-running = Não está em execução
a11y-app-switcher = Alternador de aplicativos
a11y-windows = Janelas
a11y-workspaces = Áreas de trabalho
a11y-untitled-window = Janela sem título
a11y-menu-bar = Barra de menus
a11y-status = Estado
a11y-tray-item = Item { $number }
a11y-notifications = Notificações
a11y-categories = Categorias
a11y-search-settings = Buscar nos ajustes
a11y-results = Resultados
a11y-settings = Ajustes
a11y-preview = Pré-visualização
a11y-preview-page = Pré-visualização, página { $page } de { $pages }
a11y-preview-pages = Pré-visualização, { $pages } páginas
a11y-preview-shortened = Pré-visualização, abreviada

## The Photos view

files-view-photos = Fotos
files-photos-day = { $weekday }, { $day } de { $month }
files-photos-day-year = { $weekday }, { $day } de { $month } de { $year }
files-photos-undated = Sem data
files-photos-other = Outros arquivos
files-photos-summary = { $images }, { $folders }
files-photos-images =
    { $count ->
        [one] 1 imagem
       *[other] { $count } imagens
    }
files-photos-folders =
    { $count ->
        [one] 1 pasta
       *[other] { $count } pastas
    }

files-weekday-sun = Domingo
files-weekday-mon = Segunda-feira
files-weekday-tue = Terça-feira
files-weekday-wed = Quarta-feira
files-weekday-thu = Quinta-feira
files-weekday-fri = Sexta-feira
files-weekday-sat = Sábado

files-month-long-jan = janeiro
files-month-long-feb = fevereiro
files-month-long-mar = março
files-month-long-apr = abril
files-month-long-may = maio
files-month-long-jun = junho
files-month-long-jul = julho
files-month-long-aug = agosto
files-month-long-sep = setembro
files-month-long-oct = outubro
files-month-long-nov = novembro
files-month-long-dec = dezembro
files-photos-month = { $month } de { $year }
files-photos-folders-title = Pastas
files-photos-group-day = Agrupar por dia
files-photos-group-month = Agrupar por mês
files-photos-group-none = Sem agrupamento
files-photos-info-kind = Imagem { $format }
files-photos-info-copied = Copiado
files-photos-info-dimensions = Dimensões
files-photos-info-modified = Modificado
files-photos-info-taken = Tirada
files-photos-info-where = Local
files-photos-info-camera = Câmera
files-photos-info-lens = Lente
files-photos-info-exposure = Exposição
files-photos-info-location = Local
files-photos-info-many =
    { $count ->
        [one] 1 item
       *[other] { $count } itens
    }


## otto-authorize — the panel that asks for the password before a sensitive setting changes.
## The reason line is composed by Otto from the setting and the value asked for; { $value } is the program or options, quoted.

authorize-cancel = Cancelar
authorize-error-failed = Falha na autenticação
authorize-path-in = { $name } (em { $dir })
polkit-unknown-program = Um programa desconhecido

## Settings › Privacy: what apps were allowed, read from xdg-permission-store.

settings-pane-notifications = Notificações
notifications-do-not-disturb = Não perturbe
notifications-do-not-disturb-detail = Novas notificações vão direto para a pilha sem abrir, a menos que sejam urgentes
notifications-show-in-top-bar = Mostrar na barra superior
notifications-show-in-top-bar-detail = Um sino com um menu para ligar e desligar o Não perturbe
notifications-group-apps = Apps
notifications-apps-none = Nenhum app enviou notificações ainda
notifications-delivery-banners = Banners
notifications-delivery-stack-only = Só pilha
notifications-delivery-off = Desativadas

privacy-applies-to-unsandboxed = vale para todos os apps fora de uma sandbox
privacy-app-unsandboxed = Apps fora de uma sandbox
privacy-decision-allow = Permitir
privacy-decision-ask = Perguntar
privacy-decision-deny = Não permitir
privacy-forget = Esquecer
privacy-group-screen = Compartilhamento de tela
privacy-reading = Lendo…
privacy-remembered-by = lembrado pelo { $desktop }
privacy-remote-desktop = Controla o mouse e o teclado e vê sua tela
privacy-reset = Redefinir
privacy-screencast = Grava sua tela
privacy-screencast-monitor = Grava a tela { $screen }
privacy-screencast-window = Grava uma janela
privacy-screen-none = Nenhum app está lembrado como autorizado a compartilhar sua tela
privacy-screenshot = Faz capturas de tela
privacy-screenshot-allowed = Faz capturas de tela sem perguntar
privacy-screenshot-denied = Não pode fazer capturas de tela
privacy-store-unavailable = Não foi possível ler o que foi permitido aos apps
privacy-store-unavailable-detail = O armazenamento de permissões (xdg-permission-store, parte do xdg-desktop-portal) não está disponível
settings-pane-privacy = Privacidade

screencast-picker-remember = Lembrar para { $app }

## Users pane

settings-pane-account = Usuários
settings-account-picture = Imagem
settings-account-picture-detail = Exibida nas telas de login e de bloqueio
settings-account-choose-picture = Escolher uma imagem
settings-account-picture-unreadable = Esse arquivo não é uma imagem que o Otto consiga ler
settings-account-full-name = Nome completo
settings-account-name = Nome da conta
settings-account-type = Tipo de conta
settings-account-type-administrator = Administrador
settings-account-type-standard = Padrão
settings-account-no-accountsservice = Não pode ser alterado aqui: o AccountsService não está em execução
settings-account-not-permitted = O sistema não permitiu esta alteração
settings-group-password = Senha
settings-account-current-password = Senha atual
settings-account-new-password = Nova senha
settings-account-confirm-password = Confirmar nova senha
settings-account-change-password = Alterar senha
settings-account-change-password-ellipsis = Alterar senha…
settings-account-password-detail = Usada para fazer login, desbloquear a tela e aprovar alterações
settings-account-password-changing = Alterando a senha…
settings-account-password-changed = Senha alterada
settings-account-password-missing = Digite sua senha atual e uma nova
settings-account-password-mismatch = As novas senhas não coincidem
settings-account-password-same = A nova senha é igual à atual
settings-account-password-wrong-current = A senha atual está errada
settings-account-password-failed = Não foi possível alterar a senha
settings-account-reset-password-ellipsis = Redefinir senha…
settings-account-reset-detail = Definir uma nova senha para esta conta
settings-account-working = Aguardando o sistema…
settings-users-you = { $kind } · Você
settings-users-reset-title = Redefinir a senha de { $name }
settings-users-reset-action = Redefinir senha
settings-users-add-title = Adicionar usuário
settings-users-add-action = Adicionar usuário
settings-users-delete-title = Excluir { $name }?
settings-users-delete-body = Essa pessoa não poderá mais fazer login. A pasta pessoal dela é mantida.
settings-users-delete-action = Excluir usuário
settings-users-invalid-name = Nomes de conta começam com uma letra minúscula e usam apenas a–z, 0–9, - e _
settings-users-name-taken = Já existe uma conta com esse nome
settings-users-password-missing = Digite uma senha para a conta

## Ajustes › Ditado

settings-pane-dictation = Ditado
settings-dictation-intro = A fala é digitada em um campo de texto e reconhecida neste computador. Ctrl+D dita no lançador, e Ctrl+Alt+M em outros apps. Sem um campo de texto em foco, as palavras vão para o Ask.
settings-dictation-model = Modelo
settings-dictation-model-missing = { $name } ainda não foi baixado ({ $size }). Baixe-o para começar a ditar.
settings-dictation-models = Modelos
settings-dictation-models-checking = Verificando…
settings-dictation-models-unavailable = O serviço de voz, otto-stt, não está instalado ou não iniciou.
settings-dictation-download = Baixar
settings-dictation-cancel = Cancelar
settings-dictation-use = Usar
settings-dictation-remove = Remover
settings-dictation-show = Mostrar
settings-dictation-hide = Ocultar
settings-dictation-more-models = Mais { $count } modelos
settings-dictation-fewer-models = Menos modelos
settings-dictation-more-models-detail = Para outros idiomas, ou maiores e mais precisos.
settings-dictation-in-use = Em uso
settings-dictation-downloading = Baixando… { $done } de { $total }
settings-dictation-download-failed = O download não terminou: { $error }
settings-dictation-language = Idioma
settings-dictation-language-auto = Automático
settings-dictation-language-detail = O idioma falado. Modelos que entendem vários idiomas o detectam no Automático.
settings-dictation-sounds = Sons
settings-dictation-sounds-detail = Um som quando o microfone abre e outro quando fecha
settings-dictation-caps-lock = Ditar com Caps Lock
settings-dictation-caps-lock-detail = O Caps Lock inicia e para o ditado em vez de travar as maiúsculas. A luz dele fica acesa enquanto o ditado escuta
settings-dictation-caps-lock-remapped = Suas opções de teclado já dão outra função ao Caps Lock, então ele continua com ela
settings-dictation-autostart = Iniciar o ditado ao entrar
settings-dictation-autostart-detail = Inicia o otto-dictate com a sessão, como a barra superior. Vale a partir do próximo login

## Studio — menus and the keyboard shortcuts sheet

studio-menu-file = Arquivo
studio-menu-edit = Editar
studio-menu-marks = Marcas
studio-menu-view = Visualizar
studio-menu-help = Ajuda
studio-close = Fechar janela
studio-undo = Desfazer
studio-redo = Refazer
studio-copy = Copiar
studio-select-all = Selecionar tudo
studio-pen = Apontar para o agente
studio-show-marks = Mostrar marcas
studio-delete-mark = Apagar a última marca
studio-zoom-in = Ampliar
studio-zoom-out = Reduzir
studio-zoom-fit = Ajustar à janela
studio-previous-page = Página anterior
studio-next-page = Próxima página
studio-sidebar = Mostrar páginas
studio-chat = Mostrar chat
studio-shortcuts = Atalhos de teclado
studio-sheet-document = Documento
studio-sheet-chat = Chat
studio-sheet-scroll = Rolar
studio-sheet-page = Próxima tela
studio-sheet-ends = Início e fim
studio-sheet-zoom-pointer = Zoom no ponteiro
studio-sheet-stop = Largar a caneta
studio-sheet-send = Enviar
studio-sheet-dictate = Ditar
studio-sheet-stop-agent = Parar o agente
studio-sheet-to-document = Voltar ao documento
studio-sheet-cmd = Cmd funciona onde o Ctrl funciona
# Toggle: the strip of tools that fill in and mark up a PDF, written into
# the file itself.
studio-markup = Ferramentas de marcação
# Writes a PDF's form and markup changes over the file.
studio-save = Salvar
# Saves the PDF under another name or in another folder, and carries on with that file.
studio-save-as = Salvar como…
# The save dialog's title.
studio-save-as-title = Salvar uma cópia
studio-open-title = Abrir no Studio
studio-open-filter-all = Imagens e documentos
studio-open-filter-pictures = Imagens
studio-pick-hint = Escolha um arquivo para abrir
# The line under the file's name in the header: how many pages it has.
studio-subtitle-pages =
    { $count ->
        [one] { $count } página
       *[other] { $count } páginas
    }
# The same line, while the file holds changes not yet saved.
studio-subtitle-edited = Editado
# Asked when a window with unsaved changes is closed. $name is the file's name.
studio-close-title = Salvar as alterações em “{ $name }”?
studio-close-body = Suas alterações se perdem se você não salvá-las.
studio-close-discard = Não salvar
studio-close-cancel = Cancelar
# Asked when saving would replace changes made to the file by another app
# since it was opened. $name is the file's name.
studio-changed-title = “{ $name }” foi alterado no disco
studio-changed-body = Salvar substitui as alterações feitas em outro lugar.
# Saves over the file anyway, replacing the changes made elsewhere.
studio-changed-overwrite = Salvar mesmo assim
# Shown when a PDF's changes couldn't be written; the reason follows on its
# own line. $name is the file's name.
studio-save-failed-title = Não foi possível salvar “{ $name }”
studio-save-failed-body = Salve uma cópia em outro lugar para manter suas alterações.
# Deletes the highlight, drawing, text or signature selected on the page.
studio-delete-selection = Excluir seleção
studio-sheet-next-field = Próximo campo do formulário
# The card a signature is drawn on, once, before it is placed on a PDF.
studio-signature-title = Desenhar a assinatura
studio-signature-hint = Assine acima da linha
studio-signature-clear = Limpar
studio-signature-cancel = Cancelar
studio-signature-done = Concluído
studio-menu-markup = Marcação
studio-markup-select = Selecionar
studio-markup-highlight = Destacar
studio-markup-underline = Sublinhar
studio-markup-strike-out = Tachar
studio-markup-draw = Desenhar
studio-markup-text = Texto
studio-markup-signature = Assinatura
studio-new-signature = Desenhar nova assinatura…
studio-signature-from-photo = Tirar uma foto…
studio-manage-signatures = Gerenciar assinaturas…
studio-signature-row = Assinatura { $number }
studio-photo-title = Assinatura a partir de uma foto
studio-photo-hint = Assine em papel branco e mostre para a câmera.
studio-photo-asking = Pedindo acesso à câmera…
studio-photo-starting = Iniciando a câmera…
studio-photo-no-camera = Nenhuma câmera encontrada
studio-photo-refused = O Studio não tem permissão para usar a câmera
studio-photo-failed = A câmera parou de funcionar
studio-photo-picture-failed = Não foi possível abrir essa imagem
studio-photo-result-empty = Sua assinatura aparece aqui
studio-photo-contrast = Contraste
studio-photo-choose = Escolher uma imagem…
studio-photo-use = Usar
studio-photo-open-title = Escolha uma imagem da sua assinatura
studio-manage-title = Suas assinaturas
studio-manage-empty = Nenhuma assinatura ainda
studio-manage-delete = Apagar

## Network: the top bar's indicator, its password dialog, and the Settings pane

settings-pane-network = Rede
settings-network-reading = Lendo a rede…
settings-network-unavailable = O NetworkManager não está em execução
settings-network-unavailable-detail = O Otto mostra e altera a rede pelo NetworkManager. Inicie-o ou use as ferramentas do seu serviço de rede.
settings-network-wifi = Wi-Fi
settings-network-wifi-hard-blocked = Desativado pelo interruptor sem fio do computador
settings-network-wifi-soft-blocked = Desativado pelo modo avião. Ativar o Wi-Fi o encerra.
settings-network-current = Rede
settings-network-not-connected = Desconectado
settings-show-network = Mostrar o estado da rede na barra superior
settings-show-sound = Mostrar o som na barra superior
settings-group-network-status = Estado
settings-group-network-known = Redes conhecidas
settings-network-kind-wifi = Wi-Fi
settings-network-kind-ethernet = Ethernet
settings-network-kind-vpn = VPN
settings-network-state-connected = Conectado
settings-network-state-connecting = Conectando…
settings-network-state-disconnecting = Desconectando…
settings-network-state-disconnected = Desconectado
settings-network-state-unplugged = Cabo desconectado
settings-network-state-off = Desativado
settings-network-state-failed = Não foi possível conectar
settings-network-ipv4 = Endereço IPv4
settings-network-router = Roteador
settings-network-dns = Servidores DNS
settings-network-ipv6 = Endereço IPv6
settings-network-hardware-address = Endereço físico
settings-network-limited = Conectado, mas a internet não está acessível. Talvez uma página de login esteja esperando no navegador.
settings-network-known-none = Nenhuma rede salva
settings-network-known-detail = Conectar automaticamente
settings-network-known-in-use = Em uso · Conectar automaticamente
settings-network-forget = Esquecer
settings-group-network-connection = Conexão
settings-network-signal = Sinal
settings-network-signal-weak = Fraco
settings-network-signal-fair = Razoável
settings-network-signal-good = Bom
settings-network-signal-excellent = Excelente
settings-network-band = Banda
settings-network-band-value = { $band }, canal { $channel }
settings-network-link-rate = Velocidade do link
settings-network-security = Segurança
settings-network-security-open = Nenhuma
settings-network-security-wpa2 = WPA2 Pessoal
settings-network-security-wpa3 = WPA3 Pessoal
settings-network-security-enterprise = WPA Empresarial
settings-network-bssid = Ponto de acesso
settings-group-network-tcpip = TCP/IP — { $name }
settings-group-network-options = Opções — { $name }
settings-network-mac-wifi = Endereço Wi-Fi privado
settings-network-mac-wired = Endereço privado
settings-network-mac-off = Desligado
settings-network-mac-stable = Fixo para esta rede
settings-network-mac-random = Muda com o tempo
settings-network-mac-unset = Padrão
settings-network-mac-preserve = O do dispositivo
settings-network-mac-detail = Vale a partir da próxima conexão
settings-network-metered = Conexão limitada
settings-network-metered-detail = Apps que verificam isso seguram downloads grandes
settings-network-metered-auto = Automático
settings-network-metered-on = Ligado
settings-network-metered-off = Desligado
settings-network-metered-now = Limitada
settings-network-metered-yes = Sim
settings-network-metered-guessed = Sim (estimado)
settings-network-password = Senha
settings-network-password-show = Mostrar…
settings-network-password-detail = Veja ou compartilhe com um código QR
settings-network-password-reading = Lendo a senha…
settings-network-password-not-stored = A senha não está salva com esta rede, então não dá para mostrá-la
settings-network-password-enterprise = Esta rede entra com uma conta, então não há senha para compartilhar
settings-network-password-denied = Sem permissão para ler a senha desta rede
settings-network-share-body = Aponte a câmera de um celular para o código para entrar nesta rede.
settings-network-share-open = Esta rede não tem senha. Aponte a câmera de um celular para o código para entrar.
settings-network-share-too-long = O nome e a senha são longos demais para caber em um código.
settings-network-share-done = OK
settings-network-settings-for = Configurações de
settings-network-configure-ipv4 = Configurar IPv4
settings-network-configure-ipv6 = Configurar IPv6
settings-network-method-dhcp = Automaticamente (DHCP)
settings-network-method-auto = Automaticamente
settings-network-method-dhcp-only = Automaticamente, só DHCP
settings-network-method-manual = Manualmente
settings-network-method-link-local = Somente link local
settings-network-method-shared = Compartilhar esta conexão
settings-network-method-off = Desativado
settings-network-router-v6 = Roteador IPv6
settings-network-address-detail-v4 = Com o prefixo, como 192.168.1.20/24
settings-network-address-detail-v6 = Com o prefixo, como fd00::20/64
settings-group-network-dns = DNS
settings-network-dns-auto = DNS automático
settings-network-dns-auto-detail = Consultar também os servidores oferecidos pela rede
settings-network-dns-detail = Consultados primeiro. Separe vários com vírgulas.
settings-network-dns-search = Domínios de busca
settings-network-dns-search-detail = Somados a nomes sem ponto. ~domínio só roteia.
settings-network-dns-in-use = Servidores em uso
settings-network-changes = Alterações
settings-network-revert = Reverter
settings-network-apply = Aplicar
settings-network-unsaved = Ainda não aplicado
settings-network-applying = Aplicando…
settings-network-apply-failed = O NetworkManager recusou a alteração: { $reason }
settings-network-error-no-address = { $family } está em Manualmente, mas não tem endereço.
settings-network-error-bad-address = { $family }: “{ $value }” não é um endereço com prefixo.
settings-network-error-bad-router = { $family }: “{ $value }” não é um endereço de roteador.
settings-network-error-address-v4 = Um endereço IPv4 ainda está incompleto.
settings-network-error-address-v6 = Um endereço IPv6 ainda está incompleto.
settings-network-error-bad-dns = “{ $value }” não é um endereço de servidor DNS.
settings-network-error-bad-domain = “{ $value }” não é um nome de domínio.
settings-network-ethernet-no-profile = Nenhuma conexão cabeada salva ainda. Com um cabo conectado, o NetworkManager cria uma.
settings-group-network-vpn = VPN
settings-network-vpn-none = Nenhuma conexão VPN
settings-network-vpn-add = Adicionar uma VPN
settings-network-vpn-add-detail = Um arquivo .conf do WireGuard ou .ovpn do OpenVPN
settings-network-vpn-import = Importar…
settings-network-vpn-import-title = Importar uma VPN
settings-network-vpn-import-filter = Configurações de VPN
settings-network-vpn-import-unknown = Só é possível importar arquivos .conf do WireGuard e .ovpn do OpenVPN
settings-network-vpn-import-failed = Não importado: { $reason }
settings-network-vpn-import-no-nmcli = Não importado: o nmcli não está instalado
bar-network-wifi = Wi-Fi
bar-network-wifi-hard-blocked = Wi-Fi — desativado pelo interruptor sem fio
bar-network-wifi-soft-blocked = Desativado pelo modo avião
bar-network-connecting = { $name } — conectando…
bar-network-secured = Protegida
bar-network-joining = Conectando…
bar-network-join-failed = Não foi possível conectar
bar-network-none-found = Nenhuma rede encontrada
bar-network-other = Outras redes
bar-network-ethernet-connected = Ethernet — conectado
bar-network-ethernet-connecting = Ethernet — conectando…
bar-network-ethernet-unplugged = Ethernet — cabo desconectado
bar-network-ethernet-disconnected = Ethernet — desconectado
bar-network-disconnect = Desconectar de “{ $name }”
bar-network-settings = Configurações de rede…
bar-network-join-other = Conectar-se a outra rede…
bar-network-ethernet-connected-speed = Ethernet — conectado, { $speed }
bar-network-channel = canal { $channel }

## Top bar — sound
##
## The speaker in the top bar and the menu under it.

# Captions over the menu's groups: where sound plays, where it is recorded
# from, and the apps playing.
bar-sound-output = Saída
bar-sound-input = Entrada
bar-sound-apps = Apps
# Screen-reader names of the sliders. $app is an app's name, e.g. Firefox.
bar-sound-output-volume = Volume de saída
bar-sound-input-volume = Volume de entrada
bar-sound-app-volume = Volume de { $app }
# Screen-reader names of the round mute buttons beside the sliders.
bar-sound-mute-output = Silenciar a saída
bar-sound-mute-input = Silenciar a entrada
bar-sound-mute-app = Silenciar { $app }
bar-sound-app-output-default = Padrão
bar-sound-app-follow-default = Seguir o padrão
bar-sound-app-output = Saída de { $app }
# Beside each output and input, in the shortcut column: what kind of device
# it is. Virtual is one made in software, such as a mix or an effect.
bar-sound-kind-bluetooth = Bluetooth
bar-sound-kind-usb = USB
bar-sound-kind-hdmi = HDMI
bar-sound-kind-virtual = Virtual
bar-sound-kind-built-in = Integrado
bar-sound-kind-airplay = AirPlay
# The menu's last row, which opens the Mixer app.
bar-sound-open-mixer = Abrir o mixer…
bar-sound-recording = Gravando
bar-sound-recording-stop-dictation = Parar o ditado
bar-sound-recording-dictation-settings = Ajustes de ditado…
# What a screen reader calls the indicator. $percent is a whole number and
# $device the output's name.
bar-sound-label = Som, { $percent }%, { $device }
bar-sound-label-muted = Som silenciado, { $device }
bar-sound-label-none = Som, sem saída
bar-sound-label-recording = Microfone em uso por { $apps }
bar-join-title = Conectar-se a “{ $name }”
bar-join-body = Digite a senha desta rede Wi-Fi.
bar-join-body-wep = Digite a chave WEP desta rede Wi-Fi.
bar-join-body-retry = A senha não foi aceita. Digite-a de novo.
bar-join-hidden-title = Conectar-se a uma rede oculta
bar-join-hidden-body = Digite o nome da rede e como ela é protegida.
bar-join-name = Nome da rede
bar-join-password = Senha
bar-join-show-password = Mostrar senha
bar-join-security-none = Nenhuma
bar-join-cancel = Cancelar
bar-join-join = Conectar
bar-network-label-disconnected = Rede: desconectada
bar-network-label-off = Rede: Wi-Fi desativado
bar-network-label-hard-blocked = Rede: Wi-Fi desativado pelo interruptor sem fio
bar-network-label-connecting = Rede: conectando
bar-network-label-wired = Rede: cabeada, conectada
bar-network-label-wifi = Wi-Fi: conectado a { $name }, sinal { $signal }
bar-network-label-limited = { $state }, sem internet
bar-network-signal-weak = fraco
bar-network-signal-fair = razoável
bar-network-signal-good = bom
bar-network-signal-excellent = excelente
schema-topbar-show-network-label = Mostrar o estado da rede
schema-topbar-show-network-description = O indicador de Wi-Fi e rede cabeada na barra superior, com um menu para se conectar a uma rede. Aparece onde o NetworkManager está em execução.
schema-topbar-show-sound-label = Mostrar o som
schema-topbar-show-sound-description = O alto-falante na barra superior, com um menu para o volume, a saída e a entrada, e os apps que estão tocando. Aparece onde o PipeWire está em execução.
schema-topbar-show-notifications-label = Mostrar notificações
schema-topbar-show-notifications-description = Um sino na barra superior, com um menu para o Não perturbe e os ajustes de notificações.
schema-notifications-do-not-disturb-label = Não perturbe
schema-notifications-do-not-disturb-description = Novas notificações vão para a pilha sem abrir, exceto as urgentes.

## otto-mixer: the PipeWire graph as a patchbay (Graph), and the sound
## server's rate and buffer size (Engine). A card is about 220 px wide; the
## toolbar and the banner share one line with their buttons.

audio-title = Mixer
audio-window-title = Mixer do Otto — { $pane }
audio-pane-graph = Grafo
audio-pane-engine = Motor
audio-no-server-title = O servidor de som não está em execução
audio-no-server-body = O mixer vai se conectar assim que o PipeWire iniciar.
audio-no-server-start = Iniciar PipeWire
audio-graph-empty = Nada para mostrar com esses filtros
audio-filter-audio = Áudio
audio-filter-midi = MIDI
audio-filter-video = Vídeo
# Zooms the canvas so every card is in view.
audio-fit = Ajustar
# The toolbar's key to the wires: solid ones are kept by the audio service.
audio-legend-saved = Salvos
audio-legend-unsaved = Não salvos
# Headings over the canvas's default columns.
audio-column-sources = Fontes
audio-column-between = Efeitos e dispositivos virtuais
audio-column-destinations = Destinos
audio-column-midi-video = MIDI e vídeo
# The title bar's readout of the engine, e.g. "48 kHz · 256 · 5.3 ms".
audio-readout = { $rate } · { $frames } · { $ms } ms
# Saves every link on the canvas so the audio service puts them back.
audio-save-routing = Salvar roteamento
# On the selected wire.
audio-save-link = Salvar link
audio-forget-link = Esquecer
audio-remove-link = Remover
audio-service-down = Os links salvos não são mantidos enquanto o serviço de áudio está desligado.
audio-service-start = Iniciar serviço
# The sidebar's foot: whether the audio service is keeping saved links.
audio-service-on = O serviço de áudio está ativo
audio-service-off = O serviço de áudio está desligado
# What a card stands for, under its name.
audio-role-playing = Reproduz som
audio-role-recording = Grava
audio-role-output-device = Dispositivo de saída
audio-role-input-device = Dispositivo de entrada
audio-role-virtual-output = Saída virtual
audio-role-virtual-input = Entrada virtual
audio-role-airplay = Alto-falante AirPlay
audio-role-duplex = Entrada e saída
audio-role-midi = MIDI
audio-role-video = Vídeo
audio-role-other = Outro
# A folded row with more channels than fit, e.g. "8 channels".
audio-channels = { $count } canais
# A sink's monitor ports folded into one row, e.g. "Monitor FL FR".
audio-monitor = Monitor { $channels }
audio-state-running = Em execução
audio-state-idle = Ocioso
audio-state-suspended = Suspenso
audio-state-error = Erro
audio-state-creating = Iniciando
audio-detail-app = App
audio-detail-class = Classe de mídia
audio-detail-state = Estado
# How saved links name this node across plugs and restarts.
audio-detail-identity = Salvo como
# Over the details panel's name.
audio-detail-selected = Seleção
audio-detail-format = Formato
audio-detail-latency = Latência
audio-detail-delay = Atraso
# A channel count in the format, e.g. "F32 · 48 kHz · 2 ch".
audio-detail-channels = { $count ->
    [one] { $count } canal
    [many] { $count } canais
   *[other] { $count } canais
}
audio-detail-links = Links
audio-detail-no-links = Nenhum link
# A connection the audio service keeps.
audio-detail-saved = Salvo
# Saves one connection, from the details panel.
audio-save = Salvar
# Connections past the ones listed, e.g. "3 more".
audio-detail-more-links = mais { $count }
# The node's raw PipeWire properties, folded away, e.g. "Properties (42)".
audio-detail-properties-count = Propriedades ({ $count })
audio-engine-title = Motor
audio-engine-rate = Taxa de amostragem
audio-engine-rate-auto = { $rate }, escolhida pelo motor
audio-engine-rate-forced = { $rate }, definida aqui
# Lets the engine pick the value itself.
audio-engine-auto = Automático
# A sample rate, e.g. "48 kHz" or "44.1 kHz".
audio-khz = { $value } kHz
audio-engine-quantum = Tamanho do buffer
# Under the buffer tiles, e.g. "Default 1024, from 32 to 2048 frames".
audio-engine-quantum-range-short = Padrão { $default }, de { $min } a { $max } frames
audio-engine-intro = Com que frequência o servidor de som roda e quanto som ele processa a cada vez.
audio-engine-latency-now = Latência atual
# e.g. "256 frames at 48000 Hz"
audio-engine-frames-at = { $frames } frames a { $rate } Hz
# A value forced in this app rather than left to the engine.
audio-engine-set-here = Definido aqui
audio-engine-rate-note = Fluxos com outras taxas são reamostrados.
# Milliseconds, alone after a large number, and with one.
audio-ms = ms
audio-ms-value = { $ms } ms
# A rate in a tight control, e.g. "48k" or "44.1k".
audio-khz-short = { $value }k
audio-engine-reset = Redefinir
audio-engine-note = As alterações valem na hora. O serviço de áudio as restaura quando o servidor de som reinicia.
audio-pane-devices = Dispositivos
audio-devices-title = Dispositivos
audio-devices-intro = As alterações valem na hora e o servidor de som se lembra delas.
audio-devices-empty = Nenhum dispositivo de som
# Row labels on a device's card.
audio-devices-profile = Perfil
audio-devices-codec = Codec
audio-devices-output-port = Porta de saída
audio-devices-input-port = Porta de entrada
# Where the device's volume is set: on its own hardware mixer, or in software.
audio-devices-volume = Controle de volume
audio-devices-volume-hardware = Hardware
audio-devices-volume-software = Software
# When output and input differ, e.g. "Output: Hardware · Input: Software".
audio-devices-volume-output = Saída: { $control }
audio-devices-volume-input = Entrada: { $control }
# A port with nothing plugged in, e.g. "Headphones (unplugged)".
audio-devices-unplugged = { $port } (desconectado)
# Under a Bluetooth device's codecs.
audio-devices-codec-note = Trocar de codec interrompe o som por um instante.
# Beside a device's name: the channels it records and plays now, e.g. "2 in · 2 out".
audio-devices-inputs = { $count ->
    [one] { $count } entrada
    [many] { $count } entradas
   *[other] { $count } entradas
}
audio-devices-outputs = { $count ->
    [one] { $count } saída
    [many] { $count } saídas
   *[other] { $count } saídas
}
# Beside a device's name when its profile is Off.
audio-devices-off = Desligado
# What a device is, under its name.
audio-devices-kind-bluetooth = Dispositivo Bluetooth
audio-devices-kind-bluetooth-headphones = Fones de ouvido Bluetooth
audio-devices-kind-bluetooth-headset = Headset Bluetooth
audio-devices-kind-bluetooth-speaker = Alto-falante Bluetooth
audio-devices-kind-usb = Áudio USB
audio-devices-kind-built-in = Áudio integrado
audio-devices-kind-other = Placa de som

# The AirPlay speakers card under the device cards: a switch that has the
# audio service look for AirPlay speakers on the network.
audio-airplay-title = Alto-falantes AirPlay
audio-airplay-intro = Reproduzir em alto-falantes e receptores AirPlay da rede.
audio-airplay-service-down = Os alto-falantes AirPlay só aparecem enquanto o serviço de áudio está em execução.
# { $package } is a package name, such as pipewire-zeroconf.
audio-airplay-missing-module = O AirPlay precisa de { $package }, que não está instalado.
# The command is typed as is; keep it untranslated.
audio-airplay-missing-avahi = O AirPlay precisa do Avahi para encontrar alto-falantes. Para ativá-lo: systemctl enable --now avahi-daemon
audio-airplay-searching = Procurando alto-falantes na rede…
# Beside a speaker that's playing now; the others say audio-airplay-tag.
audio-airplay-playing = Reproduzindo
audio-airplay-tag = AirPlay
audio-airplay-delay = Os alto-falantes AirPlay tocam com cerca de 2 segundos de atraso, por isso não ficam sincronizados com vídeos.
# The value of the Delay fact in the Graph's details panel.
audio-airplay-delay-short = Cerca de 2 s, pela rede

## otto-mixer — Virtual devices: outputs, inputs and loopbacks the audio
## service makes. The cards are about 260 px wide; the form's labels sit in a
## column of about 78 px.

audio-pane-virtual = Dispositivos virtuais
audio-virtual-title = Dispositivos virtuais
audio-virtual-intro = Saídas, entradas e loopbacks que o serviço de áudio cria. Os apps os veem como qualquer outro dispositivo.
audio-virtual-service-down = Dispositivos virtuais só existem enquanto o serviço de áudio está em execução.
audio-virtual-new-heading = Novo dispositivo virtual
audio-virtual-name = Nome
# Greyed out in the empty name field.
audio-virtual-name-placeholder = Mix para stream, Entrada de chamada…
audio-virtual-kind = Tipo
audio-virtual-channels = Canais
audio-virtual-add = Adicionar
audio-virtual-kind-output = Saída
audio-virtual-kind-input = Entrada
# Plays what reaches its input straight out of its output.
audio-virtual-kind-loopback = Loopback
audio-virtual-about-output = Os apps tocam nele como num alto-falante. O que eles tocam sai pelo monitor dele, para outro app gravar.
audio-virtual-about-input = Os apps gravam dele como de um microfone. Em Grafo, dá para conectar qualquer coisa a ele.
audio-virtual-about-loopback = Passa a entrada direto para a saída. Começa sem links: os dois lados se conectam em Grafo.
# Channel layouts. 5.1 and 7.1 are surround layouts; keep the numbers.
audio-virtual-mono = Mono
audio-virtual-stereo = Estéreo
audio-virtual-quad = Quad
audio-virtual-surround-51 = 5.1
audio-virtual-surround-71 = 7.1
audio-virtual-made-heading = Dispositivos
audio-virtual-none = Ainda não há dispositivos virtuais
# Under a device's name, e.g. "Output · Stereo".
audio-virtual-card-kind = { $kind } · { $channels }
# The service runs but the device has not appeared yet.
audio-virtual-state-waiting = Sendo criado
audio-virtual-state-no-service = Criado quando o serviço de áudio iniciar
audio-virtual-rename = Renomear
audio-virtual-remove = Remover
audio-virtual-save-name = Salvar
audio-virtual-cancel = Cancelar
# Example devices the offscreen preview shows when none are saved.
audio-virtual-sample-output = Mix para stream
audio-virtual-sample-input = Entrada de chamada
audio-virtual-sample-loopback = Retorno do microfone

# The Graph section's view switch, in its toolbar: cards and wires, a grid
# of sources against destinations, or one row per path the sound takes.
audio-view-patchbay = Patchbay
audio-view-matrix = Matriz
audio-view-lanes = Faixas
# The matrix's top-left corner: rows are where sound comes from, columns
# where it goes.
audio-matrix-corner = De ↓ · Para →
# Over the Lanes view, which shows links but does not make them.
audio-lanes-note = Cada faixa segue o som de onde ele começa até onde termina. Os links são feitos no Patchbay ou na Matriz.
audio-lanes-empty = Nada está conectado com esses filtros
## otto-mixer — Effects: equalisers, limiters, compressors and noise
## suppression the audio service hosts, each sitting on a device. The list
## beside the editor is about 230 px wide; band cards are about 130 px wide.

audio-pane-effects = Efeitos
audio-effects-service-down = Os efeitos só existem enquanto o serviço de áudio está em execução.
# List headings, shown in small capitals.
audio-effects-outputs = Efeitos de saída
audio-effects-inputs = Efeitos de entrada
audio-effects-none = Nenhum ainda
audio-effects-new = Novo efeito
# Under an effect's name in the list, e.g. "Equaliser · Headphones".
audio-effects-caption = { $kind } · { $place }
# The list caption of an effect that is switched off.
audio-effects-caption-off = { $caption } · Desligado
# Where an effect that sits on another effect is, e.g. "after Headphone EQ".
audio-effects-after = depois de { $name }
audio-effects-kind-equaliser = Equalizador
audio-effects-kind-limiter = Limitador
audio-effects-kind-compressor = Compressor
audio-effects-kind-noise = Supressão de ruído
audio-effects-about-equaliser = Molda o som com até dez bandas ou com um perfil de fone de ouvido do AutoEQ.
audio-effects-about-limiter = Mantém os picos abaixo de um teto, para que nada fique mais alto do que você definiu.
audio-effects-about-compressor = Equilibra trechos altos e baixos, para uma escuta estável.
audio-effects-about-noise = Remove o ruído de fundo de uma voz. Para microfones.
audio-effects-kind-voice = Limpeza de voz
audio-effects-about-voice = Remove o que os alto-falantes tocam, para que os outros não se ouçam, e, se quiser, ruído constante, cliques do teclado, ronco e volume irregular. Para microfones.
audio-effects-kind-speaker = Correção de alto-falantes
audio-effects-about-speaker = Ajusta os alto-falantes com um arquivo de resposta ao impulso, como o ajuste que o fabricante de um notebook fornece. Pode cortar os graves antes.
# A kind whose plugin is missing, in the new effect form. $package is a
# distribution package name; keep it as it is.
audio-effects-missing = Precisa de { $package }, que não está instalado
# Over an effect whose plugin is missing.
audio-effects-missing-made = Este efeito precisa de { $package }, que não está instalado, então o serviço de áudio não consegue criá-lo.
audio-effects-new-heading = Novo efeito
# Whether the effect is for what plays (output) or what is recorded (input).
audio-effects-side = Para
audio-effects-side-output = Saída
audio-effects-side-input = Entrada
# The device the new effect sits on.
audio-effects-device = Dispositivo
audio-effects-no-device = Nenhum dispositivo
audio-effects-add = Adicionar efeito
audio-effects-cancel = Cancelar
# Beside the switch that turns the effect on and off.
audio-effects-on = Ligado
audio-effects-remove = Remover
audio-effects-import = Importar
# The equaliser's preset pop-up, showing the preset last applied.
audio-effects-preset-custom = Personalizado
audio-effects-preset-flat = Plano
audio-effects-preset-import = Importar arquivo AutoEQ…
# A preset imported from an AutoEQ file named after the headphones.
audio-effects-preset-autoeq = { $name } (AutoEQ)
audio-effects-import-title = Importar um perfil AutoEQ
# File dialog filters.
audio-effects-import-filter = Perfis AutoEQ (ParametricEQ.txt)
audio-effects-import-all = Todos os arquivos
audio-effects-imported =
    { $count ->
        [one] Uma banda importada.
        [many] { $count } bandas importadas.
       *[other] { $count } bandas importadas.
    }
audio-effects-imported-skipped =
    { $count ->
        [one] Uma banda importada
        [many] { $count } bandas importadas
       *[other] { $count } bandas importadas
    }; { $skipped ->
        [one] um filtro ficou de fora.
        [many] { $skipped } filtros ficaram de fora.
       *[other] { $skipped } filtros ficaram de fora.
    }
audio-effects-import-failed = Esse arquivo não é um perfil ParametricEQ do AutoEQ.
audio-effects-import-unreadable = Não foi possível ler esse arquivo.
# The first step of the chain line when nothing plays through the effect.
audio-effects-chain-no-apps = Nenhum app
# Heading of the frequency response curve, in small capitals.
audio-effects-response = Resposta
# The gain applied before the bands.
audio-effects-preamp = Pré-amp
audio-effects-band = Banda { $number }
audio-effects-band-low-shelf = Low shelf
audio-effects-band-peak = Pico
audio-effects-band-high-shelf = High shelf
audio-effects-band-low-pass = Passa-baixa
audio-effects-band-high-pass = Passa-alta
# Band card rows: frequency, gain and Q (the band's width). Keep them short.
audio-effects-freq = Freq.
audio-effects-gain = Ganho
audio-effects-q = Q
audio-effects-add-band = Adicionar banda
audio-effects-hint = Arraste um ponto da curva para mover uma banda; role sobre ele para mudar a largura. Arraste um valor para o lado para mudá-lo. Cada mudança é ouvida na hora.
# Units. $value is already formatted, with its sign.
audio-effects-db = { $value } dB
audio-effects-hz = { $value } Hz
audio-effects-khz = { $value } kHz
audio-effects-seconds = { $value } s
# A compression ratio, e.g. "4.0:1".
audio-effects-ratio = { $value }:1
audio-effects-percent = { $value } %
audio-effects-param-input-gain = Ganho de entrada
audio-effects-param-limit = Teto
audio-effects-param-release = Liberação
audio-effects-param-threshold = Limiar
audio-effects-param-ratio = Razão
audio-effects-param-attack = Ataque
audio-effects-param-knee = Joelho
audio-effects-param-makeup = Ganho de compensação
# How sure noise suppression must be that it hears a voice before it lets
# sound through.
audio-effects-param-voice-threshold = Limiar de voz
# How long sound keeps going through after the voice stops.
audio-effects-param-grace = Retenção
audio-effects-param-strength = Intensidade
audio-effects-param-rumble = Cortar ronco
audio-effects-param-auto-gain = Igualar o volume
audio-effects-param-clicks = Cliques do teclado
audio-effects-level-in = Microfone
audio-effects-level-out = Limpo
audio-effects-listen = Ouvir
audio-effects-listen-hint = Use fones, senão o microfone ouve a si mesmo
# Noise suppression's Cleaned row: whether it lets the mic through.
audio-effects-gate-open = Microfone aberto
audio-effects-gate-closed = Mudo
# Tips under the noise suppression and voice cleanup controls.
audio-effects-hint-strength = Diminua para deixar voltar um pouco do som do ambiente se sua voz soar processada demais.
audio-effects-hint-threshold = O quanto ele precisa ter certeza de que você está falando antes de abrir o microfone. Fique em silêncio e aumente até Limpo mostrar Mudo; diminua se suas primeiras palavras forem cortadas.
audio-effects-hint-grace = Quanto tempo o microfone fica aberto depois que você para. Aumente se o fim das palavras for cortado.
audio-effects-hint-cleaned = A parte cinza é o som removido.
# Example effects the offscreen preview shows when none are saved.
audio-effects-sample-eq = EQ do fone
audio-effects-sample-mic = Limpeza do microfone
audio-effects-sample-preset = WH-1000XM5 (AutoEQ)
# Speaker correction: the impulse response file it plays through, and
# Choose File… to pick one.
audio-effects-impulse = Resposta ao impulso
audio-effects-impulse-none = Nenhuma ainda, o som passa como está
audio-effects-choose-file = Escolher arquivo…
audio-effects-impulse-title = Escolher uma resposta ao impulso
# File dialog filter.
audio-effects-impulse-filter = Respostas ao impulso (.irs, .wav, .flac)
audio-effects-impulse-failed = Não foi possível copiar essa resposta ao impulso.
# $file is the impulse response's file name.
audio-effects-impulse-gone = { $file } não está na pasta de dados do Otto, então o serviço de áudio não consegue criar este efeito. Escolha o arquivo de novo.
# A switch and a frequency slider: sound below the frequency is cut.
audio-effects-param-highpass = Cortar graves abaixo de
audio-effects-param-output-gain = Ganho de saída
# Importing an EasyEffects output preset into a speaker correction.
audio-effects-import-easyeffects = Importar predefinição do EasyEffects…
audio-effects-easyeffects-title = Importar uma predefinição do EasyEffects
# File dialog filter.
audio-effects-easyeffects-filter = Predefinições do EasyEffects (.json)
audio-effects-easyeffects-failed = Esse arquivo não é uma predefinição de saída do EasyEffects com convolvedor.
# $file is the impulse response the preset names.
audio-effects-easyeffects-find-kernel = A resposta ao impulso da predefinição, { $file }, não está ao lado dela. Escolha-a para concluir a importação.
audio-effects-easyeffects-stopped = Importação interrompida: a predefinição precisa da sua resposta ao impulso.
audio-effects-easyeffects-imported = Predefinição importada com { $file }.
audio-effects-easyeffects-imported-limiter = Predefinição importada com { $file }, seguida de um limitador.
# $imported is one of the two lines above; $skipped lists the preset's
# effects this one doesn't do, from the names below.
audio-effects-easyeffects-skipped = { $imported } Ignorado: { $skipped }.
audio-effects-ee-bass-enhancer = realce de graves
audio-effects-ee-multiband-compressor = compressor multibanda
audio-effects-ee-stereo-tools = ferramentas estéreo
audio-effects-ee-limiter = limitador
audio-effects-ee-filter = filtro

audio-pane-mixer = Mixer
audio-pane-status = Status
audio-sidebar-advanced = Avançado
audio-status-line-on = Serviço de áudio ativo
audio-status-line-off = Serviço de áudio desligado
audio-status-short-device-missing = { $device } não está conectado
audio-status-short-no-output = { $app } está sem saída
audio-status-short-dropouts = Falhas em { $device }
audio-status-short-clipping = { $name } está saturando
audio-status-line-more = { $first } +{ $count }
audio-kind-hdmi = HDMI
audio-kind-virtual = Virtual
audio-mixer-title = Mixer
audio-mixer-intro = Onde o som toca, em que volume, e quais apps o usam.
audio-mixer-service-down = Regras de apps e abaixar o som em chamadas só funcionam enquanto o serviço de áudio está rodando.
audio-mixer-outputs = Saídas
audio-mixer-apps = Apps tocando
audio-mixer-inputs = Entradas
audio-mixer-calls-heading = Durante chamadas
audio-mixer-no-tuning = Sem ajuste
audio-mixer-tuning-off = { $name } (desligado)
audio-mixer-used-by = Usado por { $apps }
audio-mixer-not-used = Nenhum app grava daqui
audio-mixer-no-outputs = Nenhuma saída encontrada
audio-mixer-no-inputs = Nenhuma entrada encontrada
audio-mixer-nothing-playing = Nada tocando agora.
audio-mixer-follow-default = Seguir o padrão
audio-mixer-default-output = Padrão ({ $name })
audio-mixer-always-here = Sempre tocar { $app } aqui
audio-mixer-calls-lower = Quando um app usa o microfone, abaixar os outros apps para
audio-status-title = Status
audio-effects-not-in-use = Sem uso
audio-devices-details = Perfil, codec e portas
audio-devices-sound = Som
audio-devices-sound-intro = Como esta saída soa, para cada app que toca nela.
audio-devices-tuning = Ajuste
audio-devices-compare = Comparar
audio-devices-loudness = Intensidade
audio-devices-protect = Evitar distorção
audio-devices-tuning-none = Nenhum
audio-devices-tuning-edit = Editar…
audio-devices-tuning-new = Novo equalizador
audio-devices-tuning-new-name = EQ de { $device }
audio-devices-compare-off = Sem ajuste
audio-devices-compare-on = Ajustado
audio-devices-bt-title = Melhor som ou microfone
audio-devices-bt-about = Pelo Bluetooth, fones tocam com o melhor som só com o microfone desligado. O perfil de headset liga o microfone, mas o som cai para qualidade de ligação.
audio-devices-bt-best = Melhor som
audio-devices-bt-headset = Headset com microfone
audio-devices-bt-switch = Mudar para headset quando uma chamada precisar do microfone, e voltar depois
audio-status-intro = O que precisa da sua atenção, e para onde o som está indo agora.
audio-status-worth-a-look = Vale uma olhada
audio-status-nothing = Nada precisa da sua atenção.
audio-status-playing = Tocando agora
audio-status-facts = Dados
audio-status-service-off = O serviço de áudio está desligado, então regras, efeitos e conexões salvas não são mantidos.
audio-status-rule-missing = { $app } deve tocar em { $device }, que não está conectado.
audio-status-stream-missing = { $app } foi enviado para um dispositivo que não está conectado.
audio-status-dropouts =
    { $count ->
        [one] 1 falha em { $device } nos últimos 10 minutos.
       *[other] { $count } falhas em { $device } nos últimos 10 minutos.
    }
audio-status-raise-buffer = Usar { $frames } quadros
audio-status-boost = { $name } aumenta até { $db } dB, então partes altas podem distorcer.
audio-status-lower-preamp = Baixar o pré-amp em { $db } dB
audio-status-not-playing-anywhere = Ainda não conectado
audio-status-fact-dropouts = Falhas, últimos 10 minutos
audio-status-dropouts-count = { $count }
audio-status-fact-delay = Atraso
audio-status-delay = { $ms } ms ({ $frames } quadros a { $rate })
audio-status-fact-service = Serviço de áudio
audio-status-service-is-on = Rodando
audio-status-service-is-off = Desligado
audio-status-fact-airplay = AirPlay
audio-status-airplay-off = Desligado
audio-status-airplay-no-module = Ligado, mas o módulo AirPlay do PipeWire não está instalado
audio-status-airplay-no-avahi = Ligado, mas o Avahi não está rodando
audio-status-airplay-found =
    { $count ->
        [0] Ligado, procurando alto-falantes
        [one] Ligado, 1 alto-falante encontrado
       *[other] Ligado, { $count } alto-falantes encontrados
    }
audio-virtual-recording-mix = Mix de gravação
audio-virtual-recording-mix-add = Mix para gravação
audio-virtual-hears-none = Ainda não ouve nada. Os apps aparecem aqui enquanto tocam.
audio-engine-low-latency = Baixa latência


## Sleep, hibernate, restart and shut down

settings-sleep = Modo de repouso
settings-sleep-detail = Vale para a inatividade, a tampa, o botão de energia e os itens de repouso dos menus
settings-sleep-detail-hibernate = Vale para a inatividade, a tampa, o botão de energia e os itens de repouso dos menus. Hiberna após { $duration } em repouso
settings-sleep-detail-hibernate-unknown = Vale para a inatividade, a tampa, o botão de energia e os itens de repouso dos menus. Hiberna após um tempo em repouso, definido pelo sistema
settings-sleep-detail-no-hibernate = Este computador não pode hibernar, então ele suspende
settings-group-plugged-in = Na tomada
settings-group-on-battery = Na bateria
settings-group-sleep = Repouso
settings-screen-off-after = Desligar a tela após
settings-sleep-after = Repousar após
settings-hibernate-after = Hibernar após
settings-choice-sleep-suspend = Suspender
settings-choice-sleep-suspend-then-hibernate = Suspender e depois hibernar
settings-choice-sleep-hibernate = Hibernar
bar-otto-sleep = Repousar
bar-otto-hibernate = Hibernar
bar-otto-restart = Reiniciar…
bar-otto-shut-down = Desligar…
bar-restart-title = Reiniciar agora?
bar-restart-body = O que não estiver salvo nos seus apps será perdido.
bar-restart-grant = Reiniciar
bar-shutdown-title = Desligar agora?
bar-shutdown-body = O que não estiver salvo nos seus apps será perdido.
bar-shutdown-grant = Desligar
schema-power-management-sleep-label = Modo de repouso
schema-power-management-sleep-description = Como o computador repousa: na inatividade, ao fechar a tampa, pelo botão de energia e pelos botões de repouso. Segurando Cmd num botão de repouso, ele hiberna, ou suspende se Hibernar estiver escolhido.
schema-power-management-hibernate-delay-label = Hibernar após
schema-power-management-hibernate-delay-description = Quanto tempo o computador fica em repouso antes de hibernar, quando o Modo de repouso é Suspender e depois hibernar.
schema-power-management-ac-lock-label = Bloquear após
schema-power-management-ac-lock-description = Segundos sem atividade antes de a sessão ser bloqueada na tomada. 0 nunca bloqueia.
schema-power-management-ac-screen-off-label = Desligar as telas após
schema-power-management-ac-screen-off-description = Segundos sem atividade antes de as telas se desligarem na tomada. 0 nunca.
schema-power-management-ac-sleep-label = Repousar após
schema-power-management-ac-sleep-description = Segundos sem atividade antes de o computador repousar na tomada, conforme o Modo de repouso. 0 nunca.
schema-power-management-battery-lock-label = Bloquear após
schema-power-management-battery-lock-description = Segundos sem atividade antes de a sessão ser bloqueada na bateria. 0 nunca bloqueia.
schema-power-management-battery-screen-off-label = Desligar as telas após
schema-power-management-battery-screen-off-description = Segundos sem atividade antes de as telas se desligarem na bateria. 0 nunca.
schema-power-management-battery-sleep-label = Repousar após
schema-power-management-battery-sleep-description = Segundos sem atividade antes de o computador repousar na bateria, conforme o Modo de repouso. 0 nunca.
greeter-power-hibernate-denied = Hibernação não permitida
greeter-power-hibernate-failed = Não foi possível hibernar
lock-power-hibernate-denied = Hibernação não permitida
lock-power-hibernate-failed = Não foi possível hibernar: { $error }
