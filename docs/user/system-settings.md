# System-wide settings

Otto's settings belong to whoever is logged in. A change you make in Settings
goes into your own configuration, `~/.config/otto/config.toml`, and doesn't ask
for a password. On a computer several people use, an administrator can also
save settings for everyone, and lock the ones other users shouldn't change.

## Saving a pane for everyone

Every pane in Settings with settings of its own ends with a row, **For everyone
on this computer**, and a **Save System-Wide…** button.

1. Set the pane up the way you want it.
2. Click **Save System-Wide…**. A sheet lists the pane's settings with the
   values that will be saved.
3. Tick **Don't let other users change these** if they should stay as they are.
4. Click **Save for Everyone**, and type an administrator's password when asked.

The values go into `/etc/otto/config.toml`, which every user's session reads
before their own file. If you're already an administrator in this session,
polkit remembers the password for a few minutes.

Everyone else starts with these values. They can still change them for
themselves, unless you locked them.

To unlock a pane's settings, open the sheet again, untick the box and save.

## What other users see

- **A setting they've changed themselves** says "Overrides the system-wide
  setting:" and the system-wide value under its name. The **Reset** button next
  to it drops their own value and goes back to the system-wide one.
- **A locked setting** shows its value as plain text with "Set by your
  administrator" under it, and can't be changed. A value for it in their own
  file is ignored.

## Settings that are only system-wide

The login screen's **Greeter** and **Greeter arguments** (in Lock & Login) only
work system-wide: the greeter runs before anyone has logged in, so it never
reads a user's file. Changing either asks for an administrator's password
straight away.

**Hibernate after** (in Power, shown when Sleep mode is *Suspend, then
hibernate*) is the same: how long the computer sleeps before it hibernates is
systemd's `HibernateDelaySec`, one value for the whole computer. Saving it
also writes `/etc/systemd/sleep.conf.d/50-otto.conf`.

## Editing the file by hand

`/etc/otto/config.toml` is an ordinary configuration file, the lowest layer of
the ones described in [Configuration](configuration.md). Settings keeps your
comments when it writes to it.

Locks are a top-level list of setting names, above the first `[section]`:

```toml
locked = ["dock.size", "dock.position", "lock.auto_lock_timeout"]

[dock]
size = 1.2
position = "left"

[lock]
auto_lock_timeout = 600
```

A name can be a whole section, like `"dock"`, which locks everything in it. A
`locked` list in any other file (a user's own config, say) is ignored, with a
warning in the log.

Hand edits take effect at the next login.

## Under the hood

Settings asks the compositor, which runs `/usr/lib/otto/otto-system-config`
through `pkexec`. That small helper edits `/etc/otto/config.toml` and nothing
else, under the polkit action `org.otto.settings.system`. To change who may use
it, write a polkit rule for that action.
