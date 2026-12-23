//! File: `src/loader.rs`
//! Description: Validates regular readable UTF-8 files, strips optional UTF-8
//! BOM prefixes, and normalizes CRLF line endings to LF.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::error::AppError;

/// A validated Markdown document loaded from disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedFile {
    /// Original path supplied by the caller.
    pub path: PathBuf,
    /// Short display label (typically the file name) for UI headers and status bars.
    pub display_name: String,
    /// Normalized UTF-8 text content (`\r\n` normalized to `\n`, optional UTF-8 BOM stripped).
    pub content: String,
}

/// Validates that `path` points to a readable regular UTF-8 file and loads its content.
pub fn load_file(path: &Path) -> Result<LoadedFile, AppError> {
    let metadata = fs::metadata(path).map_err(|err| map_io_error(path, err))?;

    if metadata.is_dir() {
        return Err(AppError::IsDirectory {
            path: path.to_path_buf(),
        });
    }

    let bytes = fs::read(path).map_err(|err| map_io_error(path, err))?;
    let raw_text = std::str::from_utf8(&bytes).map_err(|source| AppError::InvalidUtf8 {
        path: path.to_path_buf(),
        source,
    })?;

    Ok(LoadedFile {
        path: path.to_path_buf(),
        display_name: display_name_for(path),
        content: normalize_text(raw_text),
    })
}

fn map_io_error(path: &Path, err: std::io::Error) -> AppError {
    match err.kind() {
        ErrorKind::NotFound => AppError::FileNotFound {
            path: path.to_path_buf(),
        },
        ErrorKind::PermissionDenied => AppError::PermissionDenied {
            path: path.to_path_buf(),
        },
        ErrorKind::IsADirectory => AppError::IsDirectory {
            path: path.to_path_buf(),
        },
        _ => AppError::Io {
            path: path.to_path_buf(),
            source: err,
        },
    }
}

fn display_name_for(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map_or_else(|| path.display().to_string(), ToString::to_string)
}

fn normalize_text(input: &str) -> String {
    let without_bom = input.strip_prefix('\u{feff}').unwrap_or(input);
    if without_bom.contains("\r\n") {
        without_bom.replace("\r\n", "\n")
    } else {
        without_bom.to_owned()
    }
}
