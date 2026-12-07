//! Fetching a catalogue model into the speech folder.
//!
//! The file is written beside its final name, under a name of its own
//! ending in `.part` so two downloads of one file don't share it, checked
//! against the catalogue's size and SHA-256, and only then renamed, so a
//! model on disk under its own name is always whole. A cancelled or failed
//! download leaves nothing behind.

// Rust guideline compliant 2026-02-21

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};

use crate::catalog::Model;

/// How much is read between progress reports and cancellation checks.
const CHUNK: usize = 256 * 1024;
/// How long the connection may sit silent before the download fails.
const STALL: Duration = Duration::from_secs(30);

/// Fetches `model` into `dir`, calling `progress` with the bytes written so
/// far and the file's size. Answers `false` when `cancelled` was set.
///
/// # Errors
///
/// When the server can't be reached or refuses, the folder can't be written,
/// or the file isn't the one the catalogue describes.
pub(crate) fn fetch(
    model: &Model,
    dir: &Path,
    cancelled: &AtomicBool,
    mut progress: impl FnMut(u64, u64),
) -> Result<bool> {
    fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let target = dir.join(&model.file.filename);
    remove_stale_parts(&target);
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let part = part_path(
        &target,
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
    );
    let result = write_part(model, &part, cancelled, &mut progress);
    match result {
        Ok(true) => {
            fs::rename(&part, &target)
                .with_context(|| format!("moving the download to {}", target.display()))?;
            Ok(true)
        }
        Ok(false) => {
            let _ = fs::remove_file(&part);
            Ok(false)
        }
        Err(error) => {
            let _ = fs::remove_file(&part);
            Err(error)
        }
    }
}

/// Where a download of `target` is written: its name, the process and the
/// download's number in it, then `.part`.
fn part_path(target: &Path, process: u32, number: u64) -> PathBuf {
    let mut name = target.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{process}-{number}.part"));
    target.with_file_name(name)
}

/// Removes what downloads of `target` by an earlier otto-stt left behind,
/// when it stopped halfway.
fn remove_stale_parts(target: &Path) {
    let (Some(dir), Some(name)) = (target.parent(), target.file_name()) else {
        return;
    };
    let ours = format!("{}.{}-", name.to_string_lossy(), std::process::id());
    let theirs = format!("{}.", name.to_string_lossy());
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        if file.starts_with(&theirs) && file.ends_with(".part") && !file.starts_with(&ours) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn write_part(
    model: &Model,
    part: &Path,
    cancelled: &AtomicBool,
    progress: &mut impl FnMut(u64, u64),
) -> Result<bool> {
    let size = model.file.size;
    let agent = ureq::Agent::config_builder()
        .timeout_connect(Some(STALL))
        .timeout_recv_body(Some(STALL))
        .build()
        .new_agent();
    let url = model.url();
    tracing::info!(model = %model.id, %url, size, "downloading");
    let response = agent
        .get(&url)
        .call()
        .with_context(|| format!("fetching {url}"))?;
    let mut body = response.into_body();
    // One byte over the size, so a longer file shows as one.
    let mut reader = body.with_config().limit(size + 1).reader();
    let mut file =
        fs::File::create(part).with_context(|| format!("creating {}", part.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; CHUNK];
    let mut written = 0u64;
    progress(0, size);
    loop {
        if cancelled.load(Ordering::Relaxed) {
            return Ok(false);
        }
        let read = reader.read(&mut buffer).context("reading the download")?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        file.write_all(&buffer[..read])
            .with_context(|| format!("writing {}", part.display()))?;
        written += read as u64;
        progress(written, size);
    }
    file.sync_all().context("flushing the download")?;
    if written != size {
        bail!("the download is {written} bytes, not {size}");
    }
    let digest = hex(&hasher.finalize());
    if !digest.eq_ignore_ascii_case(&model.file.sha256) {
        bail!("the download's checksum doesn't match the catalogue");
    }
    Ok(true)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_is_written_as_lowercase_hex() {
        assert_eq!(
            hex(&Sha256::digest(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn each_download_has_a_part_file_of_its_own_beside_the_model() {
        assert_eq!(
            part_path(Path::new("/m/a.gguf"), 7, 2),
            PathBuf::from("/m/a.gguf.7-2.part")
        );
    }
}
