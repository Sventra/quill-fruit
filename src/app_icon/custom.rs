//! A custom app icon: a picture the person chose, kept as a square PNG in
//! the app's data folder (`app_icons/`), named by its content so a new
//! picture never shows an old one from a cache. The file's name is stored
//! in `AppearancePrefs::app_icon_custom`.
#![deny(clippy::indexing_slicing)]

use std::path::{Path, PathBuf};

/// The side of the stored picture, px: enough for the Dock at 2x.
pub const SIDE: u32 = 512;

/// The largest file accepted, so a mistaken pick of a huge file does not
/// sit decoding for long.
pub const MAX_SOURCE_BYTES: u64 = 32 * 1024 * 1024;

/// The folder under the app's data root that holds the pictures.
pub const FOLDER: &str = "app_icons";

const PREFIX: &str = "custom-";
const SUFFIX: &str = ".png";
/// Hex digits of the content hash in a file name.
const HASH_DIGITS: usize = 16;

/// Why a picture could not become the icon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportError {
    /// The file could not be read.
    Read,
    /// Over [`MAX_SOURCE_BYTES`].
    TooLarge,
    /// Not a picture this build can decode.
    NotAPicture,
    /// The copy could not be written.
    Write,
}

/// The folder of custom pictures under `app_root`.
pub fn folder(app_root: &Path) -> PathBuf {
    app_root.join(FOLDER)
}

/// Whether `name` is a file name [`import`] writes: `custom-<hex>.png`,
/// nothing else, so a hand-edited setting cannot point outside the folder.
pub fn is_file_name(name: &str) -> bool {
    name.strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(SUFFIX))
        .is_some_and(|hash| {
            hash.len() == HASH_DIGITS && hash.bytes().all(|b| b.is_ascii_hexdigit())
        })
}

/// The stored picture's path, for a stored name that is one.
pub fn path(app_root: &Path, name: &str) -> Option<PathBuf> {
    is_file_name(name).then(|| folder(app_root).join(name))
}

/// The file name for a picture's PNG bytes.
pub fn file_name(png: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(png);
    let hex: String = digest
        .iter()
        .take(HASH_DIGITS / 2)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{PREFIX}{hex}{SUFFIX}")
}

/// Any picture's bytes as the icon's PNG: the centred square, scaled to
/// [`SIDE`] px, transparency kept.
#[cfg(feature = "ui")]
pub fn square_png(bytes: &[u8]) -> Result<Vec<u8>, ImportError> {
    let decoded = image::load_from_memory(bytes)
        .map_err(|_| ImportError::NotAPicture)?
        .into_rgba8();
    let side = decoded.width().min(decoded.height());
    if side == 0 {
        return Err(ImportError::NotAPicture);
    }
    let x = (decoded.width() - side) / 2;
    let y = (decoded.height() - side) / 2;
    let square = image::imageops::crop_imm(&decoded, x, y, side, side).to_image();
    let scaled =
        image::imageops::resize(&square, SIDE, SIDE, image::imageops::FilterType::Lanczos3);
    let mut png = Vec::new();
    scaled
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .map_err(|_| ImportError::Write)?;
    Ok(png)
}

/// Make the picture at `source` the custom icon's file in `folder`: read,
/// square and scale it, and write it under its content name (through a
/// temporary file, so a half-written picture is never found). Returns the
/// name to store. Slow: run off the UI thread.
#[cfg(feature = "ui")]
pub fn import(folder: &Path, source: &Path) -> Result<String, ImportError> {
    let size = std::fs::metadata(source)
        .map_err(|_| ImportError::Read)?
        .len();
    if size > MAX_SOURCE_BYTES {
        return Err(ImportError::TooLarge);
    }
    let bytes = std::fs::read(source).map_err(|_| ImportError::Read)?;
    let png = square_png(&bytes)?;
    let name = file_name(&png);
    std::fs::create_dir_all(folder).map_err(|_| ImportError::Write)?;
    let target = folder.join(&name);
    let partial = folder.join(format!("{name}.partial"));
    std::fs::write(&partial, &png).map_err(|_| ImportError::Write)?;
    std::fs::rename(&partial, &target).map_err(|_| {
        let _ = std::fs::remove_file(&partial);
        ImportError::Write
    })?;
    Ok(name)
}

/// Delete the pictures in `folder` other than `keep` (earlier choices and
/// leftovers of an import that stopped). Best effort: a file that cannot
/// go now goes on a later import.
pub fn remove_others(folder: &Path, keep: &str) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let ours = name.starts_with(PREFIX);
        if ours && name != keep {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}
