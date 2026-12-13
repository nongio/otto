//! The `otto-files` binary. Everything of substance lives in the library —
//! see `lib.rs` — so the picker's D-Bus service and the browser window are
//! two entry points into one body of code rather than two programs.

use std::path::PathBuf;

/// The runtime is not decoration: otto-kit only starts the colour-scheme and
/// icon-theme watchers when one is current, and without them
/// `current_icon_theme()` stays empty. An empty theme name makes every icon
/// lookup search `hicolor` alone, which ships no `folder` or mimetype icons —
/// so the whole listing draws without icons. The theme comes from Otto's own
/// settings, surfaced through the settings portal, or from the desktop's own
/// setting elsewhere — see `otto_kit::icon_theme`.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // First, before the tokio runtime starts a thread and before anything
    // connects to Wayland. The sandboxed decode worker is *this binary*
    // re-executed, so without this line a preview would start a second file
    // browser instead of decoding a file. Returns immediately on a normal
    // start; never returns at all when this process is a worker.
    otto_peek::run_worker_if_requested();

    // Before the first string is read, and before the Wayland connection: the
    // sidebar and the column headings are built during startup. Asks the
    // compositor rather than reading LANG, so "Preferred languages" moves the
    // file browser too.
    otto_kit::i18n::init_from_desktop();

    tokio::runtime::Runtime::new()?.block_on(run())
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    otto_kit::logging::init("info");

    // `--recognise <path>…` reads the words out of pictures and remembers
    // them, then exits: the background pass's work asked for directly, so a
    // folder can be made searchable — and Get Info given an answer — without
    // opening a window on it and waiting for the pass to get there.
    if let Some(at) = std::env::args().position(|a| a == "--recognise") {
        let paths: Vec<PathBuf> = std::env::args_os()
            .skip(at + 1)
            .map(PathBuf::from)
            .collect();
        if paths.is_empty() {
            eprintln!("usage: otto-files --recognise <picture or folder>…");
            std::process::exit(2);
        }
        if !otto_files::app::recognise_paths(&paths) {
            std::process::exit(1);
        }
        return Ok(());
    }

    // `--picker` is how the bus activates us: no window until a request
    // arrives, and the process outlives each one so a run of picks shares a
    // warm icon and thumbnail cache.
    if std::env::args().any(|a| a == "--picker") {
        return otto_files::app::run_picker().await;
    }

    // `--file-manager` is how the bus activates us for
    // `org.freedesktop.FileManager1`: no window, each call starts a Files.
    if std::env::args().any(|a| a == "--file-manager") {
        otto_files::file_manager_service::serve().await?;
        return Ok(());
    }

    // A launcher that brought us up with an activation token passes it on,
    // so the Files that ends up showing the window may come forward with it.
    let token = std::env::var("XDG_ACTIVATION_TOKEN").ok();

    // `--trash` is the Trash window: the same view layer with none of the
    // browser's chrome. Its own .desktop entry launches us this way.
    //
    // `trash:///` opens it too. The rest of the desktop says "the trash" with
    // that URI — it is how every other file manager is asked for it, and what
    // `xdg-open` hands a scheme handler — and refusing it would make Otto the
    // one file manager that cannot be asked. It is accepted as a way in, not
    // as a location: the Trash is a shell, not somewhere the browser can
    // navigate to (see `specs/file-browser.md`), so both spellings land in the
    // same window and neither becomes a path in the location bar.
    if std::env::args().any(|a| a == "--trash" || is_trash_uri(&a)) {
        return run_windows(otto_files::app::Request::Trash {
            empty: false,
            token,
        })
        .await;
    }

    // `--desk` is the folder on the desktop: the icon grid on a layer surface
    // below every window. The compositor starts it when the session's desk
    // setting is on; see `specs/desk.md`.
    if std::env::args().any(|a| a == "--desk") {
        return otto_files::app::run_desk();
    }

    // The Trash window with its Empty Trash question already asked — the
    // desktop entry's `empty` action, which the dock offers on the Trash icon.
    if std::env::args().any(|a| a == "--empty-trash") {
        return run_windows(otto_files::app::Request::Trash { empty: true, token }).await;
    }

    // A folder, files to select, or a search to open on; see `launch`.
    let home = otto_files::model::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    let cwd = std::env::current_dir().unwrap_or_else(|_| home.clone());
    let args = otto_files::launch::parse(std::env::args_os().skip(1));
    let start = otto_files::launch::resolve(&args, &home, &cwd, otto_files::launch::Probe::disk);
    for warning in &start.warnings {
        eprintln!("otto-files: {warning}");
    }

    run_windows(otto_files::app::Request::Browse {
        args: std::env::args_os().skip(1).collect(),
        cwd,
        token,
    })
    .await
}

/// Show the window `request` asks for: in the Files already running, or as
/// the first window of this one. See `otto_files::app::run_windows`.
async fn run_windows(request: otto_files::app::Request) -> Result<(), Box<dyn std::error::Error>> {
    use otto_files::app::Claim;

    // Held for the life of the process: the bus name goes with it.
    let _service = match otto_files::app::claim_or_forward(&request).await {
        Ok(Claim::Forwarded) => return Ok(()),
        Ok(Claim::Owner(connection)) => Some(connection),
        Err(err) => {
            tracing::warn!(%err, "no session bus; this Files stands alone");
            None
        }
    };
    otto_files::stash::watch();
    otto_files::app::run_windows(request)
}

/// Whether `arg` is the freedesktop trash URI, in any of the spellings that
/// reach a scheme handler: `trash:`, `trash://`, `trash:///` and a path under
/// it. The scheme is compared without case, as URI schemes are.
fn is_trash_uri(arg: &str) -> bool {
    let Some(rest) = arg.get(..6) else {
        return false;
    };
    rest.eq_ignore_ascii_case("trash:")
}

#[cfg(test)]
mod tests {
    use super::is_trash_uri;

    #[test]
    fn the_trash_uri_is_recognised_however_it_is_spelled() {
        for uri in [
            "trash:",
            "trash://",
            "trash:///",
            "TRASH:///",
            "trash:///sub",
        ] {
            assert!(is_trash_uri(uri), "{uri} should open the Trash");
        }
        for other in ["file:///home", "--trash", "trash", "/home/trash"] {
            assert!(!is_trash_uri(other), "{other} should not open the Trash");
        }
    }
}
