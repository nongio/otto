#!/usr/bin/env bash
# Assert that an installed Otto package put everything where the desktop
# expects to find it. Run *inside* the container, after the package manager
# has installed the package — the point is to check the installed filesystem,
# not the archive, so a mis-declared destination or a missing asset fails here
# rather than on a user's machine.
#
#   verify-install.sh deb    # Debian/Ubuntu layout
#   verify-install.sh rpm    # Fedora/RHEL layout
#   verify-install.sh arch   # Arch layout (otto-bin / otto-git / nightly)
#
# The flavours genuinely differ, and the differences are deliberate:
#   - the deb and the Arch package ship otto-files' raster icons, the rpm
#     only the SVG
#   - the deb ships otto-lock.pam as an example under /usr/share/doc, because
#     Debian's stack is `common-auth`; the rpm and the Arch package install it
#     to /etc/pam.d, because their stack is the `system-auth` it includes
#   - Arch puts the licence under /usr/share/licenses/$pkgname, not
#     /usr/share/doc/otto
set -uo pipefail

flavour="${1:?usage: verify-install.sh deb|rpm|arch}"
fail=0

check() {
    local path="$1" kind="${2:-file}"
    case "$kind" in
        exec) [[ -x "$path" ]] || { echo "MISSING or not executable: $path"; fail=1; return; } ;;
        *)    [[ -f "$path" ]] || { echo "MISSING: $path"; fail=1; return; } ;;
    esac
    echo "  ok  $path"
}

echo "== binaries =="
for b in otto otto-bar otto-islands otto-lock otto-authorize otto-settings otto-files \
         otto-launcher otto-emoji otto-stash otto-dictate otto-stt otto-canvas otto-peek otto-preview otto-media-worker otto-msg otto-setup otto-search otto-greeter otto-rdp otto-agents \
         otto-mixer otto-mixer-service; do
    check "/usr/bin/$b" exec
done
# Arch keeps helper binaries out of /usr/libexec, in the package's own
# /usr/lib directory.
if [[ "$flavour" == arch ]]; then
    portal=/usr/lib/otto/xdg-desktop-portal-otto
else
    portal=/usr/libexec/xdg-desktop-portal-otto
fi
check "$portal" exec
check /usr/share/polkit-1/actions/org.otto.settings.policy
# The pkexec helper the policy names, wherever the format keeps helpers.
check /usr/lib/otto/otto-system-config exec
check /usr/share/polkit-1/actions/org.otto.network.policy
check /usr/bin/otto-look exec
# PDFium, which Studio fills and marks up PDFs with.
check /usr/lib/otto/libpdfium.so

echo "== session and applications =="
check /usr/share/wayland-sessions/otto.desktop
check /usr/share/applications/otto-files.desktop
check /usr/share/applications/otto-settings.desktop
check /usr/share/applications/otto-preview.desktop
check /usr/share/applications/otto-mixer.desktop
# The Trash window is otto-files behind its own entry, so it gets its own
# icon in the dock and the applications list. Every package must ship it.
check /usr/share/applications/otto-trash.desktop

echo "== portal backend =="
check /usr/share/xdg-desktop-portal/portals/otto.portal
check /usr/share/dbus-1/services/org.freedesktop.impl.portal.desktop.otto.service
# The D-Bus service file names this unit in SystemdService=; shipping one
# without the other leaves the portal bus-activatable but unstartable.
check /usr/lib/systemd/user/xdg-desktop-portal-otto.service
# Both activation files have to name the binary where it was installed.
for f in /usr/share/dbus-1/services/org.freedesktop.impl.portal.desktop.otto.service \
         /usr/lib/systemd/user/xdg-desktop-portal-otto.service; do
    if [[ -f "$f" ]] && ! grep -q "$portal" "$f"; then
        echo "WRONG PATH: $f does not start $portal"
        fail=1
    fi
done

echo "== agent service =="
check /usr/lib/systemd/user/otto-agents.service

echo "== dictation service =="
check /usr/share/dbus-1/services/org.otto.Dictation.service

echo "== session target =="
# Otto starts it as the session; it binds graphical-session.target, which
# the session's user units want.
check /usr/lib/systemd/user/otto-session.target

echo "== audio routing service =="
check /usr/lib/systemd/user/otto-mixer-service.service
# On for every user: a vendor link in graphical-session.target.wants, which
# has to resolve to the unit beside it.
wants=/usr/lib/systemd/user/graphical-session.target.wants/otto-mixer-service.service
if [[ -L "$wants" && "$(readlink -f "$wants")" == /usr/lib/systemd/user/otto-mixer-service.service ]]; then
    echo "  ok  $wants"
else
    echo "MISSING or dangling: $wants"; fail=1
fi
for a in otto-ask; do
    if [[ "$(readlink "/usr/bin/$a")" == otto-launcher ]]; then
        echo "  ok  /usr/bin/$a -> otto-launcher"
    else
        echo "MISSING alias: /usr/bin/$a -> otto-launcher"; fail=1
    fi
done

echo "== configuration =="
check /etc/otto/config.toml

echo "== agent skills =="
# The plugin an agent on this desktop loads from. A skill with no SKILL.md is
# a skill nothing can find, and the starter script has to stay executable.
# Arch only for now: the three PKGBUILDs install it, the deb and the rpm do
# not ship it yet.
if [[ "$flavour" == arch ]]; then
    check /usr/share/otto/plugins/otto/.claude-plugin/plugin.json
    check /usr/share/otto/plugins/otto/agents/otto.md
    check /usr/share/otto/plugins/otto/skills/otto-help/SKILL.md
    check /usr/share/otto/plugins/otto/skills/otto-help/references/configure.md
    # The user guides travel with the skill; the agent reads them and links them.
    check /usr/share/otto/plugins/otto/skills/otto-help/references/docs/dock.md
    check /usr/share/otto/plugins/otto/skills/otto-help/references/desktop.md
    check /usr/share/otto/plugins/otto/skills/otto-help/references/files/starter exec
    check /usr/share/otto/plugins/otto/skills/otto-help/scripts/files-command exec
    check /usr/share/otto/plugins/otto/skills/otto-help/scripts/open exec
else
    echo "  (not packaged for $flavour, skipped)"
fi

echo "== background widgets =="
# The ewwii configuration Otto copies to the cache and runs. ewwii and Python
# are optional, so the files have to be there whatever is installed, and the
# scripts have to stay executable.
w=/usr/share/otto/widgets/ewwii
check "$w/ewwii.nbcl"
check "$w/ewwii.scss"
check "$w/scripts/month.py" exec
check "$w/generators/focus-grid.py" exec
check "$w/generators/lines-grid.py" exec
# What Otto does with them at a first login: a copy in a fresh cache, every
# generator run there with the usable size. Only where Python is installed.
if command -v python3 >/dev/null; then
    tmp=$(mktemp -d)
    cp -r "$w/." "$tmp/"
    if (cd "$tmp" && for g in generators/*; do "$g" 1440 930 >/dev/null || exit 1; done \
            && scripts/month.py month >/dev/null) \
       && [[ -f "$tmp/focus/grid@2x.png" && -f "$tmp/lines/grid@2x.png" ]]; then
        echo "  ok  the widgets' generators and scripts run"
    else
        echo "FAILED: the widgets' generators or scripts"; fail=1
    fi
    rm -rf "$tmp"
else
    echo "  (no python3, scripts not run)"
fi

echo "== herdr-app look =="
# The layout, themes and sessions mod otto-agents copies into herdr's folder.
h=/usr/share/otto/herdr
check "$h/layouts/otto.json"
check "$h/themes/otto-dark.json"
check "$h/themes/otto-light.json"
check "$h/mods/otto-sessions/main.js"
check "$h/mods/otto-sessions/mod.json"
check "$h/mods/otto-spaces/main.js"
check "$h/mods/otto-spaces/icons/folder.svg"

echo "== documentation =="
check /usr/share/doc/otto/README.md
check /usr/share/doc/otto/portals.conf.example
if [[ "$flavour" == arch ]]; then
    # Arch's convention; $pkgname varies across the three variants.
    ls /usr/share/licenses/otto*/LICENSE >/dev/null 2>&1 \
        && echo "  ok  /usr/share/licenses/otto*/LICENSE" \
        || { echo "MISSING: /usr/share/licenses/otto*/LICENSE"; fail=1; }
else
    check /usr/share/doc/otto/LICENSE
fi

echo "== icons =="
check /usr/share/icons/hicolor/scalable/apps/otto-files.svg
if [[ "$flavour" != rpm ]]; then
    for px in 16 24 32 48 64 128 256 512; do
        check "/usr/share/icons/hicolor/${px}x${px}/apps/otto-files.png"
    done
fi

echo "== interface glyphs (Solar) =="
# The glyphs the apps' toolbars and menus draw, and the attribution CC BY
# asks for. Without them the apps fall back to the theme's icons.
s=/usr/share/otto/icons/solar
check "$s/LICENSE"
check "$s/linear/zoom-in-symbolic.svg"
check "$s/linear/otto-pen-symbolic.svg"
check "$s/bold/otto-pen-symbolic.svg"

echo "== wallpaper =="
# The shipped config names it as background_image.
check /usr/share/otto/wallpaper.jpg

echo "== icon theme (Otto-MacTahoe) =="
for theme in Otto-MacTahoe Otto-MacTahoe-light Otto-MacTahoe-dark; do
    check "/usr/share/icons/$theme/index.theme"
done
# Through a link to a file, through a link to a directory, and the cursor the
# config names (left_ptr is a link): the deb and rpm create these on install
# from a list rather than shipping them.
check /usr/share/icons/Otto-MacTahoe/apps/scalable/org.mozilla.firefox.svg
check /usr/share/icons/Otto-MacTahoe-light/apps/scalable/firefox.svg
check /usr/share/icons/Otto-MacTahoe/cursors/left_ptr

echo "== PAM =="
if [[ "$flavour" == deb ]]; then
    check /usr/share/doc/otto/otto-lock.pam.example
else
    check /etc/pam.d/otto-lock
fi

echo "== desktop entry is valid =="
if command -v desktop-file-validate >/dev/null; then
    for d in /usr/share/applications/otto-files.desktop \
             /usr/share/applications/otto-trash.desktop \
             /usr/share/applications/otto-settings.desktop \
             /usr/share/applications/otto-preview.desktop \
             /usr/share/applications/otto-mixer.desktop; do
        [[ -f "$d" ]] || continue   # already reported missing above
        desktop-file-validate "$d" && echo "  ok  $d" || fail=1
    done
    # The session entry is validated separately. desktop-file-validate checks
    # against the *application* entry spec, where `DesktopNames` is not a
    # registered key — but it is exactly what a Wayland session entry is
    # supposed to carry, and what session managers read (GNOME's and KDE's
    # session files carry it too). Treat that one complaint as expected and
    # fail on anything else.
    session=/usr/share/wayland-sessions/otto.desktop
    if [[ -f "$session" ]]; then
        out=$(desktop-file-validate "$session" 2>&1 | grep -v 'key "DesktopNames"')
        if [[ -n "$out" ]]; then
            echo "$out"; fail=1
        else
            echo "  ok  $session"
        fi
    fi
else
    echo "  (desktop-file-validate not installed, skipped)"
fi

echo "== Exec= targets resolve =="
# A session entry pointing at a binary the package does not ship is the
# classic packaging break: the session shows up in the greeter and dies.
for d in /usr/share/wayland-sessions/otto.desktop \
         /usr/share/applications/otto-files.desktop \
         /usr/share/applications/otto-trash.desktop \
         /usr/share/applications/otto-settings.desktop \
         /usr/share/applications/otto-preview.desktop \
         /usr/share/applications/otto-mixer.desktop; do
    [[ -f "$d" ]] || continue   # already reported missing above
    exe=$(sed -n 's/^Exec=\([^ ]*\).*/\1/p' "$d" | head -1)
    [[ -n "$exe" ]] || { echo "no Exec= in $d"; fail=1; continue; }
    if [[ "$exe" == /* ]]; then
        [[ -x "$exe" ]] || { echo "Exec= target missing: $exe (from $d)"; fail=1; continue; }
    else
        command -v "$exe" >/dev/null || { echo "Exec= target not on PATH: $exe (from $d)"; fail=1; continue; }
    fi
    echo "  ok  $d -> $exe"
done

echo "== runtime dependencies =="
# Otto spawns Xwayland at startup for X11 applications; every package
# declares it, so its absence means the dependency was dropped. A locally
# built package (OTTO_SKIP_RUN) may be installed without its dependencies —
# the rpm test uses `--nodeps` — so there it proves nothing.
if [[ "${OTTO_SKIP_RUN:-0}" == 1 ]]; then
    echo "  (skipped: locally built package, installed without dependencies)"
elif command -v Xwayland >/dev/null; then
    echo "  ok  Xwayland"
else
    echo "MISSING: Xwayland not on PATH (declared dependency not installed)"; fail=1
fi

echo "== shared libraries resolve =="
# The real dependency test. A package can declare every dependency it likes;
# what matters is whether the dynamic loader finds them on a machine that has
# installed nothing but this package. Any "not found" here is a dependency the
# package failed to declare.
#
# Only meaningful for a CI-built package. The deb's dependency list is
# `$auto` plus an explicit tail, and `$auto` is dpkg-shlibdeps' work — build
# the deb anywhere without dpkg-shlibdeps (an Arch workstation, say) and it
# contributes nothing, so half the libraries go undeclared through no fault
# of the packaging. OTTO_SKIP_RUN marks that case; layout is still checked.
if [[ "${OTTO_SKIP_RUN:-0}" == 1 ]]; then
    echo "  (skipped: locally built package, dependency list is not authoritative)"
else
for b in /usr/bin/otto /usr/bin/otto-bar /usr/bin/otto-islands /usr/bin/otto-lock /usr/bin/otto-authorize \
         /usr/bin/otto-settings /usr/bin/otto-files /usr/bin/otto-launcher /usr/bin/otto-emoji /usr/bin/otto-stash /usr/bin/otto-dictate /usr/bin/otto-stt /usr/bin/otto-canvas /usr/bin/otto-msg /usr/bin/otto-setup /usr/bin/otto-search \
         /usr/bin/otto-peek /usr/bin/otto-preview /usr/bin/otto-media-worker \
         /usr/bin/otto-greeter /usr/bin/otto-rdp /usr/bin/otto-agents \
         /usr/bin/otto-mixer /usr/bin/otto-mixer-service \
         "$portal"; do
    [[ -x "$b" ]] || continue   # already reported missing above
    # `version \`GLIBC_2.44' not found` is the foreign-glibc case above, not a
    # missing dependency — the library was found, it is just older than the
    # build machine's. Drop those lines when runs are being skipped.
    missing=$(ldd "$b" 2>/dev/null | grep 'not found' \
        | { [[ "${OTTO_SKIP_RUN:-0}" == 1 ]] && grep -v 'GLIBC_' || cat; } \
        | awk '{print $1}' | sort -u)
    if [[ -n "$missing" ]]; then
        echo "UNRESOLVED in $b:"
        echo "$missing" | sed 's/^/      /'
        fail=1
    else
        echo "  ok  $b"
    fi
done
fi

echo "== binaries run =="
# A locally built package carries binaries linked against the build machine's
# glibc, which is newer than the target distribution's — they cannot run here,
# and that says nothing about the packaging under test. OTTO_SKIP_RUN=1 (set
# by test-installers.sh for OTTO_LOCAL=1) checks layout and declared
# dependencies only. The release packages always run this section.
if [[ "${OTTO_SKIP_RUN:-0}" == 1 ]]; then
    echo "  (skipped: locally built binaries, foreign glibc)"
else
# --version loads the binary and every library it links, then exits: enough
# to prove the install is runnable without a seat, a GPU or a compositor.
"/usr/bin/otto" --version || { echo "otto --version failed"; fail=1; }
for b in otto-bar otto-islands otto-lock otto-authorize otto-settings otto-files \
         otto-launcher otto-emoji otto-stash otto-dictate otto-stt otto-canvas otto-peek otto-preview otto-media-worker otto-msg otto-setup otto-search otto-greeter otto-rdp otto-agents \
         otto-mixer otto-mixer-service; do
    [[ -x "/usr/bin/$b" ]] || continue
    # Not every component parses --version; a component that instead prints
    # usage and exits non-zero has still loaded successfully. Only a loader
    # failure (127, or a message from ld.so) is a real failure.
    #
    # With no display in the environment, so that a component which takes
    # the flag for an ordinary start cannot join a live session (run on a
    # desktop this once started a second otto-bar), and with a timeout, so
    # that one which does not exit cannot stall the check.
    out=$(env -u WAYLAND_DISPLAY -u DISPLAY timeout 30 "/usr/bin/$b" --version 2>&1); rc=$?
    if grep -qiE 'error while loading shared libraries|cannot open shared object' <<<"$out"; then
        echo "LOADER FAILURE: $b: $out"; fail=1
    elif (( rc == 127 )); then
        echo "NOT EXECUTABLE: $b (exit 127): $out"; fail=1
    else
        echo "  ok  $b (exit $rc)"
    fi
done
fi

if (( fail )); then
    echo "FAILED: $flavour install is incomplete"
    exit 1
fi
if [[ "${OTTO_SKIP_RUN:-0}" == 1 ]]; then
    echo "PASS: $flavour layout complete (linkage and run checks skipped)"
else
    echo "PASS: $flavour install complete, linked and runnable"
fi
