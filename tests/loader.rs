//! File: `tests/loader.rs`
//! Description: Tests for `nody::load_file` covering UTF-8, Unicode, empty files,
//! BOM/CRLF normalization, symlinks, and filesystem error cases.

use std::fs;
use std::io::Write;

use nody::{AppError, load_file};
use tempfile::{NamedTempFile, tempdir};

#[test]
fn loads_valid_utf8_markdown_file() {
    let mut temp = NamedTempFile::new().expect("create temp file");
    let expected = "# Hello nody\n\nBody text.\n";
    temp.write_all(expected.as_bytes()).expect("write markdown");

    let loaded = load_file(temp.path()).expect("should load valid file");
    assert_eq!(loaded.path, temp.path());
    assert_eq!(loaded.content, expected);
    assert_ne!(loaded.display_name, "");
}

#[test]
fn loads_empty_file_cleanly() {
    let temp = NamedTempFile::new().expect("create empty temp file");

    let loaded = load_file(temp.path()).expect("empty file should load");
    assert_eq!(loaded.content, "");
}

#[test]
fn preserves_vietnamese_cjk_and_emoji_text() {
    let mut temp = NamedTempFile::new().expect("create temp file");
    let expected = "# Tài liệu Markdown 🚀\n\nTiếng Việt có dấu & 日本語テスト.\n";
    temp.write_all(expected.as_bytes()).expect("write unicode");

    let loaded = load_file(temp.path()).expect("should preserve unicode");
    assert_eq!(loaded.content, expected);
}

#[test]
fn strips_utf8_bom_and_normalizes_crlf_line_endings() {
    let mut temp = NamedTempFile::new().expect("create temp file");
    let raw = "\u{feff}# Title\r\n\r\nLine 1\r\nLine 2\r\n";
    temp.write_all(raw.as_bytes()).expect("write CRLF with BOM");

    let loaded = load_file(temp.path()).expect("should normalize text");
    assert_eq!(loaded.content, "# Title\n\nLine 1\nLine 2\n");
}

#[test]
fn returns_file_not_found_for_missing_path() {
    let dir = tempdir().expect("create temp dir");
    let missing = dir.path().join("nonexistent.md");

    let err = load_file(&missing).expect_err("missing file must error");
    assert!(matches!(err, AppError::FileNotFound { path } if path == missing));
}

#[test]
fn returns_is_directory_when_path_is_a_folder() {
    let dir = tempdir().expect("create temp dir");

    let err = load_file(dir.path()).expect_err("directory path must error");
    assert!(matches!(err, AppError::IsDirectory { path } if path == dir.path()));
}

#[test]
fn returns_invalid_utf8_for_binary_file() {
    let mut temp = NamedTempFile::new().expect("create temp file");
    temp.write_all(&[0x80, 0xff, 0xfe, 0x00, 0x99])
        .expect("write invalid UTF-8 bytes");

    let err = load_file(temp.path()).expect_err("binary bytes must fail UTF-8 check");
    assert!(matches!(err, AppError::InvalidUtf8 { path, .. } if path == temp.path()));
}

#[cfg(unix)]
#[test]
fn follows_symlink_to_valid_markdown_file() {
    use std::os::unix::fs::symlink;

    let dir = tempdir().expect("create temp dir");
    let target = dir.path().join("note.md");
    let link = dir.path().join("alias.md");
    fs::write(&target, "# Linked Note\n").expect("write target file");
    symlink(&target, &link).expect("create symlink");

    let loaded = load_file(&link).expect("should follow symlink");
    assert_eq!(loaded.display_name, "alias.md");
    assert_eq!(loaded.content, "# Linked Note\n");
}

#[cfg(unix)]
#[test]
fn returns_permission_denied_for_unreadable_file() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().expect("create temp dir");
    let secret = dir.path().join("unreadable.md");
    fs::write(&secret, "# Secret\n").expect("write file");
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o000))
        .expect("remove read permissions");

    // Skip assertion if running as root, since root bypasses DAC read bits.
    if fs::read(&secret).is_err() {
        let err = load_file(&secret).expect_err("unreadable file must fail");
        assert!(matches!(err, AppError::PermissionDenied { path } if path == secret));
    }

    // Restore permissions so tempdir cleanup succeeds reliably.
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o600)).expect("restore permissions");
}
