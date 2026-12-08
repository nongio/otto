#!/bin/sh
# rendered by otto-agents from codex-program-status.sh; edits are overwritten
#
# Tells the terminal what Codex is doing, as an OSC 7501 program status: the
# report Claude Code makes on its own. herdr-core reads it off the terminal,
# so a herdr terminal shows Codex working, waiting or done wherever it was
# started, by Otto or by hand in a shell. At the start of a session it also
# labels the herdr terminal with Codex's session id (`otto.codex_thread`), so
# Otto finds the session's transcript.
#
# Usage: codex-program-status.sh working|blocked|idle|done
# Codex passes the hook's input as JSON on standard input.
#
# herdr's own Codex integration reports inside a herdr-app pane
# (`HERDR_ENV=1`); there the status stays quiet.
#
# Codex runs its hooks without a controlling terminal, so /dev/tty is not
# there: the report goes to the terminal Codex itself writes to, its parent's
# standard output.

input=$(cat 2>/dev/null) || input=
[ -n "${HC_TERMINAL_ID:-}" ] || exit 0
case "${1:-}" in working|blocked|idle|done) ;; *) exit 0 ;; esac

if [ "$1" = idle ] && command -v hc >/dev/null 2>&1; then
  thread=$(printf '%s' "$input" | tr -d '\n' |
    sed -n 's/.*"session_id"[[:space:]]*:[[:space:]]*"\([0-9A-Za-z-]*\)".*/\1/p')
  [ -n "$thread" ] && hc label "$HC_TERMINAL_ID" "otto.codex_thread=$thread" >/dev/null 2>&1
fi

[ "${HERDR_ENV:-}" = "1" ] && exit 0
out=/proc/$PPID/fd/1
[ -t 1 ] && out=/dev/stdout
case "$(readlink "$out" 2>/dev/null)" in /dev/pts/*|/dev/tty*) ;; *) exit 0 ;; esac
printf '\033]7501;state=%s:app=codex\007' "$1" >"$out" 2>/dev/null || true
exit 0
