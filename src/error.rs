//! File: `src/error.rs`
//! Description: Structured application error types (`AppError`) covering missing
//! files, directories, permissions, UTF-8 decoding, and I/O failures.

use std::io;
use std::path::PathBuf;
use std::str::Utf8Error;

use thiserror::Error;

/// Top-level error type returned by `nody` operations.
#[derive(Debug, Error)]
pub enum AppError {
    /// The requested file path does not exist on disk.
    #[error("file not found: {}", .path.display())]
    FileNotFound {
        /// Missing file path.
        path: PathBuf,
    },

    /// The provided path points to a directory rather than a regular file.
    #[error("path is a directory, expected a file: {}", .path.display())]
    IsDirectory {
        /// Directory path passed by the user.
        path: PathBuf,
    },

    /// The process lacks permission to access or read the requested file.
    #[error("permission denied while reading file: {}", .path.display())]
    PermissionDenied {
        /// Unreadable file path.
        path: PathBuf,
    },

    /// The file bytes are not valid UTF-8 text.
    #[error("file is not valid UTF-8: {}", .path.display())]
    InvalidUtf8 {
        /// Path of the non-UTF-8 file.
        path: PathBuf,
        /// Underlying UTF-8 decoding error.
        #[source]
        source: Utf8Error,
    },

    /// Any other I/O error encountered while reading a file.
    #[error("failed to read file '{}': {source}", .path.display())]
    Io {
        /// Path associated with the I/O failure.
        path: PathBuf,
        /// Underlying operating system I/O error.
        #[source]
        source: io::Error,
    },

    /// Failed to write output to the destination stream.
    #[error("failed to write output: {source}")]
    Output {
        /// Underlying stream write error.
        #[source]
        source: io::Error,
    },

    /// Terminal initialization, rendering, event reading, or cleanup failed.
    #[error("terminal I/O error: {source}")]
    Terminal {
        /// Underlying terminal I/O error.
        #[source]
        source: io::Error,
    },
}
