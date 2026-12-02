# Plan: user settings vs system settings

Status: implemented on `feat/settings-system-scope`. Raised while testing
PR #427 (idle timeouts). The behaviour is specified in
[settings-app.md](../../specs/settings-app.md#user-and-system-settings).

## The problem

The Settings app has no line between the user's own preferences and the
machine's policy. Every change is written to `~/.config/otto/config.toml`,
and a fixed list of keys (`PROTECTED` in `src/settings/schema.rs`) asks
polkit (`org.otto.settings.lock`) before the write.

That prompt protects nothing real: the file belongs to the user, so any
program running as the user can edit it directly (`src/settings/polkit.rs`
says so). The user gets a password prompt for their own preferences, and the
machine gets no actual policy. It showed up as soon as the idle-lock timeout
became a slider: every release of the "Lock after" slider asked for the
password.

## Decisions

1. **Every change saves to the user by default, with no prompt.** `PROTECTED`,
   the `org.otto.settings.lock` action and `src/settings/polkit.rs`'s
   per-change prompt go away. Lock keys become ordinary user settings.
2. **Any setting can also be saved system-wide.** Each Settings pane gets a
   "Save System-Wide…" button. It writes the pane's current values to
   `/etc/otto/config.toml` after an administrator password. A few keys only
   make sense there (`login.greeter_*`: the greeter session never reads a
   user's `~/.config`); the schema marks those `system`-only, and their rows
   save system-wide directly.
3. **Writing `/etc` goes through a pkexec helper.** A small binary,
   `/usr/lib/otto/otto-system-config`, run by the compositor through
   `pkexec`, behind the polkit action `org.otto.settings.system`
   (`auth_admin_keep`, `org.freedesktop.policykit.exec.path` annotation). No
   daemon. It only edits `/etc/otto/config.toml` (keys, removals, locks),
   preserving comments, writing atomically (0644, root-owned).
4. **The user file wins, unless the key is locked.** The loader keeps reading
   `/etc` first and the user file on top. `/etc/otto/config.toml` may carry a
   top-level `locked = ["dock.size", …]`; a locked key is dropped from every
   layer above `/etc` while merging. `locked` in any other layer is ignored
   with a warning.
5. **Overrides are visible.** When a user value differs from a system-wide
   value, the row says so ("Overrides the system-wide setting: <value>") with
   an action that goes back to it (Reset, which removes the user key). A
   locked row is read-only and says "Set by your administrator".
6. **Reset falls back to the system value**, not the built-in one.

## Wire (org.otto.Settings)

- `Describe` entries: `scope` (`any` | `system`) replaces `confirm`. New
  per-row fields: `system_value` (when `/etc` sets it), `locked` (bool),
  `overrides_system` (bool: the user layer sets a value that differs).
  `default` reports the system value when there is one.
- `SetSystem(a{sv} values, as lock, as unlock)` writes through the helper,
  then reloads the config. Validated against the schema before the helper
  runs. Refused for a key that is not in the schema.
- `Set`/`Reset` refuse a locked key and a `system`-only key.

## Settings app

- Panes stay organised by topic. "Save System-Wide…" opens a small sheet:
  what will be saved, a "Don't let other users change these" check (reflects
  the pane's current locks; unchecking unlocks), then the password.
- Rows show the override note and the locked state described above.

## Work

- Schema: per-key scope; drop `PROTECTED`.
- Helper binary + polkit policy + packaging (PKGBUILD, PKGBUILD-git, deb,
  Nix module).
- Loader: locks; per-layer values for `system_value` / `overrides_system`.
- Service: `SetSystem`, refusals, `Describe` fields.
- Settings UI: button + sheet, override note, locked rows.
- Specs: `specs/settings-app.md`, `specs/lock-screen.md`; user docs for
  system-wide settings and locks.
