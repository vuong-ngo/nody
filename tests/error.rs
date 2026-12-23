//! File: `tests/error.rs`
//! Description: Tests verifying `AppError` display formatting and preserved
//! underlying `Error::source` chains.

use std::error::Error;
use std::path::PathBuf;

use nody::AppError;

#[test]
fn file_not_found_formats_clear_message() {
    let err = AppError::FileNotFound {
        path: PathBuf::from("missing.md"),
    };
    assert_eq!(err.to_string(), "file not found: missing.md");
    assert!(err.source().is_none());
}

#[test]
fn is_directory_formats_clear_message() {
    let err = AppError::IsDirectory {
        path: PathBuf::from("docs"),
    };
    assert_eq!(
        err.to_string(),
        "path is a directory, expected a file: docs"
    );
}

#[test]
fn invalid_utf8_preserves_error_source() {
    let invalid_bytes = vec![0xff, 0xfe];
    let utf8_err = std::str::from_utf8(&invalid_bytes).expect_err("bytes are invalid UTF-8");
    let err = AppError::InvalidUtf8 {
        path: PathBuf::from("binary.md"),
        source: utf8_err,
    };
    assert_eq!(err.to_string(), "file is not valid UTF-8: binary.md");
    assert!(err.source().is_some());
}

#[test]
fn terminal_error_preserves_io_source() {
    let io_err = std::io::Error::other("broken tty");
    let err = AppError::Terminal { source: io_err };
    assert_eq!(err.to_string(), "terminal I/O error: broken tty");
    assert!(err.source().is_some());
}
