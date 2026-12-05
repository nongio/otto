# otto-system-config

`otto-system-config` writes Otto's system-wide configuration, `/etc/otto/config.toml`. The compositor runs it through `pkexec` when the Settings app saves something for every user, after an administrator's password (polkit action `org.otto.settings.system`). It reads one request on standard input (keys to set, keys to remove, keys to lock and unlock) and edits that file, keeping its comments, in a single atomic rename. Setting `power_management.hibernate_delay` also writes systemd-sleep's drop-in `/etc/systemd/sleep.conf.d/50-otto.conf` (`HibernateDelaySec`), and removing it removes the drop-in. It is installed to `/usr/lib/otto/otto-system-config`, not on `PATH`.

- **Layer:** app. Used by nothing (a program); the compositor runs it as a process.

## Dependencies
- **Internal:** none.
- **External:** `toml_edit` (comment-preserving edits), `libc` (`geteuid`). Nothing else, on purpose: it runs as root.

## Develop
- Tests: `cargo test -p otto-system-config`. They run the request against a temporary file through `run`, never against `/etc`.
- Do not run it by hand on a real system to try a change; the compositor's side is `SetSystem` in `src/settings_service.rs`.

## Where things are
- `src/main.rs` is all of it: the request format and exit statuses are in its module doc.

## Rules
- It edits `/etc/otto/config.toml`, plus systemd-sleep's `/etc/systemd/sleep.conf.d/50-otto.conf` when a request sets or removes `power_management.hibernate_delay`, and nothing else. Both paths are constants; it takes no arguments and reads no environment. Keep it that way: a path from the caller would make it "write any file as root".
- Keep it small enough to read in one sitting. No new dependencies.
- The polkit action's `org.freedesktop.policykit.exec.path` annotation (`resources/polkit/org.otto.settings.policy`) must name the installed path, and every packaging recipe installs both.
- The top-level key it manages, `locked`, is the one the compositor's loader reads (`LOCKED_KEY` in `src/config/mod.rs`).
- Exit statuses stay clear of 126 and 127, which are `pkexec`'s own.

## See also
- [Plan](../../docs/developer/settings-user-vs-system-plan.md), [settings D-Bus contract](../../docs/developer/settings-dbus-api.md), [Settings spec](../../specs/settings-app.md).
- User guide: [System-wide settings](../../docs/user/system-settings.md).
