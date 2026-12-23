//! File: `tests/app.rs`
//! Description: Library-level tests for `nody::app_banner` and `nody::run`
//! orchestration and error propagation.

use std::io::Write;
use std::path::PathBuf;

use nody::{AppError, Cli, app_banner, run};
use tempfile::NamedTempFile;

#[test]
fn app_banner_includes_name_and_version() {
    let banner = app_banner();
    assert!(banner.starts_with("nody v"));
}

#[test]
fn run_writes_loaded_file_content_to_output() {
    let mut temp = NamedTempFile::new().expect("create temp file");
    temp.write_all(b"# Title\nHello world\n")
        .expect("write content");

    let cli = Cli {
        file: temp.path().to_path_buf(),
    };
    let mut buffer = Vec::new();
    run(&cli, &mut buffer).expect("run should succeed");

    assert_eq!(
        String::from_utf8(buffer).expect("valid utf-8"),
        "# Title\nHello world\n"
    );
}

#[test]
fn run_propagates_loader_errors() {
    let cli = Cli {
        file: PathBuf::from("definitely-does-not-exist-nody.md"),
    };
    let mut buffer = Vec::new();

    let err = run(&cli, &mut buffer).expect_err("missing file should fail");
    assert!(matches!(err, AppError::FileNotFound { .. }));
    assert_eq!(buffer, b"");
}
