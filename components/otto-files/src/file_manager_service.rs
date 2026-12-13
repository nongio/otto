//! `org.freedesktop.FileManager1` — "Show in folder" from other applications.
//!
//! The bus activates `otto-files --file-manager` on the first call. The
//! process holds no window: each call starts a normal `otto-files` with the
//! paths, and that one forwards to the Files already running or becomes the
//! first window (`claim_or_forward`), so selection and focus behave as for
//! any other launch.

use std::path::PathBuf;
use std::process::Command;

use zbus::interface;

pub const DBUS_NAME: &str = "org.freedesktop.FileManager1";
pub const DBUS_PATH: &str = "/org/freedesktop/FileManager1";

/// The local path a `file://` URI names. Other schemes and malformed
/// escapes give `None`: the browser deals in local paths.
pub fn path_from_uri(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    if !rest.starts_with('/') {
        return None;
    }
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    use std::os::unix::ffi::OsStringExt;
    Some(PathBuf::from(std::ffi::OsString::from_vec(out)))
}

struct FileManager;

impl FileManager {
    /// Open `uris` in Files; `startup_id` becomes the activation token so
    /// the window may come forward.
    fn open(uris: &[String], startup_id: &str) {
        let paths: Vec<PathBuf> = uris.iter().filter_map(|u| path_from_uri(u)).collect();
        if paths.is_empty() {
            return;
        }
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let mut command = Command::new(exe);
        command.args(&paths);
        if !startup_id.is_empty() {
            command.env("XDG_ACTIVATION_TOKEN", startup_id);
        }
        match command.spawn() {
            // Reaped off-thread so a closed window leaves no zombie.
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
            }
            Err(err) => tracing::warn!(%err, "could not start Files for FileManager1"),
        }
    }
}

#[interface(name = "org.freedesktop.FileManager1")]
impl FileManager {
    /// Open each folder in a window.
    async fn show_folders(&self, uris: Vec<String>, startup_id: String) {
        Self::open(&uris, &startup_id);
    }

    /// Open the containing folder with each item selected.
    async fn show_items(&self, uris: Vec<String>, startup_id: String) {
        Self::open(&uris, &startup_id);
    }

    /// Files has no properties dialog for a bare path yet; showing the item
    /// is the closest answer.
    async fn show_item_properties(&self, uris: Vec<String>, startup_id: String) {
        Self::open(&uris, &startup_id);
    }
}

/// Serve the interface until the connection dies.
pub async fn serve() -> zbus::Result<()> {
    let _connection = zbus::connection::Builder::session()?
        .name(DBUS_NAME)?
        .serve_at(DBUS_PATH, FileManager)?
        .build()
        .await?;
    std::future::pending::<()>().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_uris_become_paths() {
        assert_eq!(
            path_from_uri("file:///home/a/My%20Docs/x.txt"),
            Some(PathBuf::from("/home/a/My Docs/x.txt"))
        );
        assert_eq!(
            path_from_uri("file://localhost/tmp"),
            Some(PathBuf::from("/tmp"))
        );
    }

    #[test]
    fn other_schemes_and_bad_escapes_are_refused() {
        assert_eq!(path_from_uri("https://example.com/a"), None);
        assert_eq!(path_from_uri("file://host/a"), None);
        assert_eq!(path_from_uri("file:///a%2"), None);
        assert_eq!(path_from_uri("file:///a%zz"), None);
    }
}
