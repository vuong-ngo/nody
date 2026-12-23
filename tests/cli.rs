//! File: `tests/cli.rs`
//! Description: CLI argument parsing tests and end-to-end binary execution tests
//! verifying flags, output, diagnostics, and exit codes (`0`, `1`, `2`).

use std::io::Write;
use std::path::PathBuf;

use assert_cmd::cargo::cargo_bin_cmd;
use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};
use nody::Cli;
use predicates::prelude::*;
use tempfile::{NamedTempFile, tempdir};

// --- Argument parser tests ---

#[test]
fn verify_clap_definition() {
    Cli::command().debug_assert();
}

#[test]
fn parses_regular_file_path() {
    let cli = Cli::try_parse_from(["nody", "README.md"]).expect("valid CLI arguments");
    assert_eq!(cli.file, PathBuf::from("README.md"));
}

#[test]
fn parses_unicode_path_with_spaces() {
    let cli =
        Cli::try_parse_from(["nody", "notes/tài liệu tiếng việt.md"]).expect("valid Unicode path");
    assert_eq!(cli.file, PathBuf::from("notes/tài liệu tiếng việt.md"));
}

#[test]
fn rejects_missing_file_argument() {
    let err = Cli::try_parse_from(["nody"]).expect_err("missing FILE should fail");
    assert_eq!(err.kind(), ErrorKind::MissingRequiredArgument);
}

#[test]
fn rejects_extra_positional_arguments() {
    let err = Cli::try_parse_from(["nody", "a.md", "b.md"])
        .expect_err("multiple positional arguments should fail");
    assert_eq!(err.kind(), ErrorKind::UnknownArgument);
}

#[test]
fn rejects_unknown_flag() {
    let err = Cli::try_parse_from(["nody", "--does-not-exist", "README.md"])
        .expect_err("unknown flag should fail");
    assert_eq!(err.kind(), ErrorKind::UnknownArgument);
}

#[test]
fn handles_help_and_version_flags() {
    let help_err = Cli::try_parse_from(["nody", "--help"]).expect_err("--help exits early");
    assert_eq!(help_err.kind(), ErrorKind::DisplayHelp);

    let version_err =
        Cli::try_parse_from(["nody", "--version"]).expect_err("--version exits early");
    assert_eq!(version_err.kind(), ErrorKind::DisplayVersion);
}

// --- Binary end-to-end tests ---

#[test]
fn help_flag_prints_usage_and_exits_zero() {
    cargo_bin_cmd!("nody")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage:"))
        .stdout(predicate::str::contains("<FILE>"));
}

#[test]
fn version_flag_prints_package_version_and_exits_zero() {
    let expected = format!("nody {}", env!("CARGO_PKG_VERSION"));
    cargo_bin_cmd!("nody")
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(expected));
}

#[test]
fn missing_file_argument_exits_with_code_two() {
    cargo_bin_cmd!("nody")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("<FILE>"));
}

#[test]
fn unknown_flag_exits_with_code_two() {
    cargo_bin_cmd!("nody")
        .args(["--unknown-flag", "README.md"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--unknown-flag"));
}

#[test]
fn reads_valid_markdown_file_with_unicode_and_exits_zero() {
    let mut file = NamedTempFile::new().expect("create temp file");
    let content = "# Nody CLI\n\nXin chào tiếng Việt 🚀\n";
    file.write_all(content.as_bytes()).expect("write markdown");

    cargo_bin_cmd!("nody")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::eq(content))
        .stderr(predicate::str::is_empty());
}

#[test]
fn reads_empty_markdown_file_and_exits_zero() {
    let file = NamedTempFile::new().expect("create empty temp file");

    cargo_bin_cmd!("nody")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::is_empty());
}

#[test]
fn normalizes_crlf_and_bom_when_reading_file() {
    let mut file = NamedTempFile::new().expect("create temp file");
    file.write_all("\u{feff}# Heading\r\nLine 2\r\n".as_bytes())
        .expect("write CRLF markdown");

    cargo_bin_cmd!("nody")
        .arg(file.path())
        .assert()
        .success()
        .stdout(predicate::eq("# Heading\nLine 2\n"));
}

#[test]
fn nonexistent_file_prints_error_and_exits_one() {
    let dir = tempdir().expect("create temp dir");
    let missing = dir.path().join("does-not-exist.md");

    cargo_bin_cmd!("nody")
        .arg(&missing)
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("error: file not found:"));
}

#[test]
fn directory_path_prints_error_and_exits_one() {
    let dir = tempdir().expect("create temp dir");

    cargo_bin_cmd!("nody")
        .arg(dir.path())
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains(
            "error: path is a directory, expected a file:",
        ));
}

#[test]
fn invalid_utf8_file_prints_error_and_exits_one() {
    let mut file = NamedTempFile::new().expect("create temp file");
    file.write_all(&[0xff, 0xfe, 0x00, 0x80])
        .expect("write invalid UTF-8");

    cargo_bin_cmd!("nody")
        .arg(file.path())
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("error: file is not valid UTF-8:"));
}
