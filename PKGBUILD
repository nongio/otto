# Maintainer: Riccardo Canalicchio <riccardo.canalicchio@gmail.com>

pkgname=otto-bin
pkgver=1.10.0
# Cargo's version (names the release tarball) and the git tag. They differ
# from pkgver for a prerelease: '-' is illegal in pkgver, and pacman sorts
# a '~' suffix *after* the plain version rather than before it.
_ver=1.10.0
_tag=v1.10.0
pkgrel=1
pkgdesc="A Wayland desktop built around smooth animations, gestures and careful detail"
url="https://github.com/nongio/otto"
# Otto is MIT. The package also carries the MacTahoe icon theme (GPL-3.0),
# PDFium (BSD-3-Clause, Apache-2.0) and the Solar glyphs (CC-BY-4.0).
license=("MIT" "GPL-3.0-only" "BSD-3-Clause" "Apache-2.0" "CC-BY-4.0")
arch=("x86_64")
provides=("otto")
conflicts=("otto")
depends=(
    "dbus"
    "fontconfig"
    "freetype2"
    "glib2"
    "glibc"
    "gst-plugins-base-libs"
    "gstreamer"
    "herdr"
    "herdr-app"
    "herdr-core"
    "inter-font"
    "libgcc"
    "libglvnd"
    "libinput"
    "libpipewire"
    "libstdc++"
    "libxkbcommon"
    "mesa"
    "noto-fonts"
    "pam"
    "pipewire"
    "pixman"
    "polkit"
    "seatd"
    "systemd-libs"
    # otto-stt links libvulkan; the compositor loads it only when it can.
    "vulkan-icd-loader"
    "wayland"
    "xorg-xwayland"
)
optdepends=(
    "networkmanager: the network indicator, its menu and the Network pane in Settings"
    "xdg-desktop-portal: desktop integration"
    "fprintd: fingerprint unlock for otto-lock, otto-greeter and otto-authorize"
    "greetd: login manager otto --login hosts a greeter for"
    "gst-plugin-pipewire: otto-rdp video capture"
    "gst-plugins-bad: otto-rdp hardware H.264 (VA-API)"
    "gst-plugins-base: Peek video playback (the playbin element)"
    "gst-plugins-good: Peek playback of MP4 and Matroska"
    "gst-libav: Peek playback of H.264 and AAC"
    "ffmpegthumbnailer: video thumbnails and poster frames in Files and Peek"
    "libvips: HEIC and AVIF photos in Files and Peek"
    "localsearch: file search and the Recent listing in otto-files"
    "vulkan-intel: the Vulkan renderer on Intel GPUs"
    "vulkan-radeon: the Vulkan renderer on AMD GPUs"
    "ewwii: the desktop widgets in Settings ▸ Appearance"
    "python: the desktop widgets' scripts"
    "otf-libertinus: the desktop widgets' titles"
    "noto-fonts-emoji: colour emoji in the emoji picker"
    "pipewire-pulse: output and input devices in Settings ▸ Sound"
    "libpulse: pactl, which Settings ▸ Sound drives"
)
source=("https://github.com/nongio/otto/releases/download/$_tag/otto-$_ver-x86_64.tar.gz")
# A template: scripts/packaging/make-arch-tarball.sh fills in the checksum of
# the tarball it builds, and a release publishes that copy beside it.
sha256sums=("SKIP")
# Files pacman must never clobber: a modified config becomes .pacnew on
# upgrade and .pacsave on removal, instead of being silently overwritten or
# deleted when swapping between the otto-bin/otto-git/otto-nightly-bin variants.
backup=("etc/otto/config.toml" "etc/pam.d/otto-lock")

package() {
    # The tarball directory is named after Cargo's version, which is not
    # pkgver: '-' is illegal in pkgver, so 1.0.0-rc.1 becomes 1.0.0rc1.
    cd "$srcdir/otto-$_ver"
    
    # Install binaries
    install -Dm755 target/release/otto "$pkgdir/usr/bin/otto"
    install -Dm755 target/release/otto-bar "$pkgdir/usr/bin/otto-bar"
    install -Dm755 target/release/otto-islands "$pkgdir/usr/bin/otto-islands"
    install -Dm755 target/release/otto-lock "$pkgdir/usr/bin/otto-lock"
    install -Dm755 target/release/otto-authorize "$pkgdir/usr/bin/otto-authorize"
    # The polkit action for saving settings system-wide; older tarballs
    # predate it.
    if [ -f resources/polkit/org.otto.settings.policy ]; then
        install -Dm644 resources/polkit/org.otto.settings.policy \
            "$pkgdir/usr/share/polkit-1/actions/org.otto.settings.policy"
    fi
    # The helper that writes /etc/otto/config.toml, run through pkexec; the
    # policy above names this path. Older tarballs predate it.
    if [ -f target/release/otto-system-config ]; then
        install -Dm755 target/release/otto-system-config \
            "$pkgdir/usr/lib/otto/otto-system-config"
    fi
    # The polkit action for showing a saved Wi-Fi password.
    if [ -f resources/polkit/org.otto.network.policy ]; then
        install -Dm644 resources/polkit/org.otto.network.policy \
            "$pkgdir/usr/share/polkit-1/actions/org.otto.network.policy"
    fi
    install -Dm755 target/release/otto-greeter "$pkgdir/usr/bin/otto-greeter"
    install -Dm755 target/release/otto-rdp "$pkgdir/usr/bin/otto-rdp"
    install -Dm755 target/release/otto-settings "$pkgdir/usr/bin/otto-settings"
    install -Dm755 target/release/otto-files "$pkgdir/usr/bin/otto-files"
    install -Dm755 target/release/otto-launcher "$pkgdir/usr/bin/otto-launcher"
    install -Dm755 target/release/otto-emoji "$pkgdir/usr/bin/otto-emoji"
    install -Dm755 target/release/otto-stash "$pkgdir/usr/bin/otto-stash"
    install -Dm755 target/release/otto-dictate "$pkgdir/usr/bin/otto-dictate"
    # The dictation service, started by D-Bus on the first dictation; older
    # tarballs predate it.
    if [ -f target/release/otto-stt ]; then
        install -Dm755 target/release/otto-stt "$pkgdir/usr/bin/otto-stt"
        install -Dm644 components/otto-stt/org.otto.Dictation.service \
            "$pkgdir/usr/share/dbus-1/services/org.otto.Dictation.service"
    fi
    install -Dm755 target/release/otto-canvas "$pkgdir/usr/bin/otto-canvas"
    install -Dm755 target/release/otto-peek "$pkgdir/usr/bin/otto-peek"
    install -Dm755 target/release/otto-preview "$pkgdir/usr/bin/otto-preview"
    install -Dm755 target/release/otto-msg "$pkgdir/usr/bin/otto-msg"
    install -Dm755 target/release/otto-setup "$pkgdir/usr/bin/otto-setup"
    install -Dm755 target/release/otto-search "$pkgdir/usr/bin/otto-search"
    install -Dm755 target/release/otto-agents "$pkgdir/usr/bin/otto-agents"
    # The audio patchbay and its service; older tarballs predate them.
    if [ -f target/release/otto-mixer ]; then
        install -Dm755 target/release/otto-mixer "$pkgdir/usr/bin/otto-mixer"
        install -Dm755 target/release/otto-mixer-service "$pkgdir/usr/bin/otto-mixer-service"
        install -Dm644 resources/otto-mixer.desktop \
            "$pkgdir/usr/share/applications/otto-mixer.desktop"
        install -Dm644 components/otto-mixer/otto-mixer-service.service \
            "$pkgdir/usr/lib/systemd/user/otto-mixer-service.service"
        # On for every user, the way PipeWire ships its sockets: a link in the
        # vendor graphical-session.target.wants. `systemctl --user mask
        # otto-mixer-service` turns it off.
        install -dm755 "$pkgdir/usr/lib/systemd/user/graphical-session.target.wants"
        ln -s ../otto-mixer-service.service \
            "$pkgdir/usr/lib/systemd/user/graphical-session.target.wants/otto-mixer-service.service"
    fi
    # The target Otto starts as the session; older tarballs predate it.
    if [ -f resources/otto-session.target ]; then
        install -Dm644 resources/otto-session.target \
            "$pkgdir/usr/lib/systemd/user/otto-session.target"
    fi
    # Aliases: the launcher opens in ask or agents mode under these names.
    ln -s otto-launcher "$pkgdir/usr/bin/otto-ask"
    # Peek's playback worker: otto-files looks for it beside itself.
    install -Dm755 target/release/otto-media-worker "$pkgdir/usr/bin/otto-media-worker"
    install -Dm755 resources/bin/otto-look "$pkgdir/usr/bin/otto-look"
    # Arch keeps helper binaries in /usr/lib/otto rather than /usr/libexec;
    # the D-Bus and systemd files that name it are rewritten to match below.
    install -Dm755 target/release/xdg-desktop-portal-otto \
        "$pkgdir/usr/lib/otto/xdg-desktop-portal-otto"
    
    # Install documentation
    install -Dm644 README.md "$pkgdir/usr/share/doc/otto/README.md"
    install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
    install -Dm644 components/xdg-desktop-portal-otto/portals.conf.example \
        "$pkgdir/usr/share/doc/otto/portals.conf.example"
    
    # Install configuration
    # Both the live config and the example it was copied from. config.toml is
    # in backup(), so an upgrade leaves a modified one alone and writes
    # .pacnew beside it; only removing the package (switching between the
    # otto-bin, otto-git and otto-nightly-bin variants) moves it to .pacsave.
    # Shipping it matters: with no config at all Otto falls back to
    # compiled-in defaults, which is an empty dock and no bookmarks.
    install -Dm644 otto_config.example.toml "$pkgdir/etc/otto/config.toml"
    install -Dm644 otto_config.example.toml "$pkgdir/etc/otto/config.example.toml"
    # PAM stack otto-lock authenticates against; without it PAM falls through
    # to `other`, which denies everything.
    install -Dm644 components/otto-lock/otto-lock.pam "$pkgdir/etc/pam.d/otto-lock"
    
    # Install desktop files
    install -Dm644 resources/otto.desktop "$pkgdir/usr/share/wayland-sessions/otto.desktop"
    install -Dm644 resources/otto-files.desktop "$pkgdir/usr/share/applications/otto-files.desktop"
    # The Trash window: the same binary behind its own entry, so it gets its
    # own icon in the dock and the applications list.
    install -Dm644 resources/otto-trash.desktop "$pkgdir/usr/share/applications/otto-trash.desktop"
    install -Dm644 resources/otto-settings.desktop \
        "$pkgdir/usr/share/applications/otto-settings.desktop"
    install -Dm644 resources/otto-preview.desktop \
        "$pkgdir/usr/share/applications/otto-preview.desktop"

    # Install icons
    _icons=components/otto-files/resources/icons/hicolor
    for _size in 16x16 24x24 32x32 48x48 64x64 128x128 256x256 512x512; do
        install -Dm644 "$_icons/$_size/apps/otto-files.png" \
            "$pkgdir/usr/share/icons/hicolor/$_size/apps/otto-files.png"
    done
    install -Dm644 "$_icons/scalable/apps/otto-files.svg" \
        "$pkgdir/usr/share/icons/hicolor/scalable/apps/otto-files.svg"

    # The default wallpaper, which the shipped config names. Release
    # tarballs from before it was added do not carry it.
    if [ -f resources/wallpaper.jpg ]; then
        install -Dm644 resources/wallpaper.jpg "$pkgdir/usr/share/otto/wallpaper.jpg"
    fi

    # The Solar glyphs Otto's own interface draws (CC BY 4.0), with their
    # attribution. Release tarballs from before they were added do not carry
    # them; the apps then draw the theme's icons.
    if [ -d resources/icons/solar ]; then
        install -Dm644 -t "$pkgdir/usr/share/otto/icons/solar/linear" \
            resources/icons/solar/linear/*.svg
        install -Dm644 -t "$pkgdir/usr/share/otto/icons/solar/bold" \
            resources/icons/solar/bold/*.svg
        install -Dm644 resources/icons/solar/LICENSE "$pkgdir/usr/share/otto/icons/solar/LICENSE"
        install -Dm644 resources/icons/solar/LICENSE \
            "$pkgdir/usr/share/licenses/$pkgname/Solar-LICENSE"
    fi

    # Otto-MacTahoe, the default icon theme (MacTahoe, GPL-3.0). Its symlinks
    # come as a list (see scripts/packaging/fetch-icon-theme.sh); extracting
    # it here makes pacman own them like any other file. Release
    # tarballs from before it was added do not carry it.
    if [ -d icon-theme ]; then
        install -d "$pkgdir/usr/share/icons"
        cp -r --no-preserve=ownership \
            icon-theme/Otto-MacTahoe \
            icon-theme/Otto-MacTahoe-light \
            icon-theme/Otto-MacTahoe-dark \
            "$pkgdir/usr/share/icons/"
        for _links in icon-theme/links-*.tar.gz; do
            tar -xzf "$_links" -C "$pkgdir/usr/share/icons" --no-same-owner
        done
        install -Dm644 icon-theme/COPYING "$pkgdir/usr/share/licenses/$pkgname/MacTahoe-COPYING"
        install -Dm644 icon-theme/SOURCE "$pkgdir/usr/share/licenses/$pkgname/MacTahoe-SOURCE"
    fi
    # PDFium (BSD-3-Clause / Apache-2.0), which Studio fills and marks up
    # PDFs with. Release tarballs from before it was added do not carry it.
    if [ -d pdfium ]; then
        install -Dm755 pdfium/libpdfium.so "$pkgdir/usr/lib/otto/libpdfium.so"
        install -Dm644 pdfium/LICENSE "$pkgdir/usr/share/licenses/$pkgname/PDFium-LICENSE"
        cp -r --no-preserve=ownership pdfium/licenses \
            "$pkgdir/usr/share/licenses/$pkgname/PDFium-licenses"
    fi
    install -Dm644 components/xdg-desktop-portal-otto/otto.portal \
        "$pkgdir/usr/share/xdg-desktop-portal/portals/otto.portal"
    install -Dm644 \
        components/xdg-desktop-portal-otto/org.freedesktop.impl.portal.desktop.otto.service \
        "$pkgdir/usr/share/dbus-1/services/org.freedesktop.impl.portal.desktop.otto.service"
    # The v1.0.0-rc1 tarball shipped without this unit, and the D-Bus service
    # file above names it in SystemdService=. Synthesise it when it is absent
    # so the portal still activates; drop the fallback once every supported
    # release tarball carries the file.
    _unit=components/xdg-desktop-portal-otto/xdg-desktop-portal-otto.service
    if [ ! -f "$_unit" ]; then
        _unit="$srcdir/xdg-desktop-portal-otto.service"
        cat > "$_unit" <<'UNIT'
[Unit]
Description=Portal service (Otto implementation)
PartOf=graphical-session.target
After=graphical-session.target

[Service]
Type=dbus
BusName=org.freedesktop.impl.portal.desktop.otto
ExecStart=/usr/libexec/xdg-desktop-portal-otto
Restart=on-failure
UNIT
    fi
    install -Dm644 "$_unit" "$pkgdir/usr/lib/systemd/user/xdg-desktop-portal-otto.service"
    sed -i "s|/usr/libexec/xdg-desktop-portal-otto|/usr/lib/otto/xdg-desktop-portal-otto|" \
        "$pkgdir/usr/share/dbus-1/services/org.freedesktop.impl.portal.desktop.otto.service" \
        "$pkgdir/usr/lib/systemd/user/xdg-desktop-portal-otto.service"
    # The agent service, off until the user enables it:
    # systemctl --user enable --now otto-agents
    install -Dm644 components/otto-agents/otto-agents.service \
        "$pkgdir/usr/lib/systemd/user/otto-agents.service"

    # Agent skills. One plugin directory — `.claude-plugin/plugin.json`, a
    # `skills/` tree and an `agents/` file — that an agent running on this
    # desktop reads when it is asked to configure Otto or to extend Files.
    # Installed whole rather than file by file, so a skill gaining a reference
    # page or the plugin gaining an agent needs no packaging change, and by
    # mode, so an executable example script stays executable.
    _plugins="resources/plugins/otto"
    [ -d "$_plugins" ] || { echo "missing $_plugins" >&2; return 1; }
    while IFS= read -r _file; do
        if [ -x "$_file" ]; then _mode=755; else _mode=644; fi
        install -D -m$_mode "$_file" \
            "$pkgdir/usr/share/otto/plugins/${_file#resources/plugins/}"
    done < <(find "$_plugins" -type f)

    # Otto's look for herdr-app: a layout, two themes and a sessions mod, laid
    # out as herdr's config folder is. `otto-agents plugins install` copies it
    # into that folder, which is the only place herdr reads.
    _herdr="resources/herdr"
    [ -d "$_herdr" ] || { echo "missing $_herdr" >&2; return 1; }
    while IFS= read -r _file; do
        install -D -m644 "$_file" "$pkgdir/usr/share/otto/herdr/${_file#resources/herdr/}"
    done < <(find "$_herdr" -type f)

    # The desktop widgets: one ewwii configuration, which Otto copies to the
    # user's cache and runs when a widget is chosen. Installed whole and by
    # mode, like the plugin above, so its scripts stay executable.
    _widgets="resources/widgets"
    [ -d "$_widgets" ] || { echo "missing $_widgets" >&2; return 1; }
    while IFS= read -r _file; do
        if [ -x "$_file" ]; then _mode=755; else _mode=644; fi
        install -D -m$_mode "$_file" \
            "$pkgdir/usr/share/otto/widgets/${_file#resources/widgets/}"
    done < <(find "$_widgets" -type f)
}
