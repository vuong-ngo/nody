//! File: `tests/app.rs`
//! Description: Tests for `nody::app_banner`, `nody::run`, and `nody::App` state
//! transitions, scroll bounds, progress calculation, and terminal resize invariants.

use std::io::Write;
use std::path::PathBuf;

use nody::app::viewport_dimensions;
use nody::{Action, App, AppError, Cli, LoadedFile, app_banner, run};
use tempfile::NamedTempFile;

fn sample_file(line_count: usize) -> LoadedFile {
    let content = (1..=line_count)
        .map(|i| format!("Line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    LoadedFile {
        path: PathBuf::from("sample.md"),
        display_name: "sample.md".to_owned(),
        content,
    }
}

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

#[test]
fn viewport_dimensions_handles_normal_and_tiny_terminals() {
    assert_eq!(viewport_dimensions(80, 24), (78, 21));
    assert_eq!(viewport_dimensions(2, 3), (0, 0));
    assert_eq!(viewport_dimensions(0, 0), (0, 0));
}

#[test]
fn initial_state_for_long_document_starts_at_top() {
    // 80x13 terminal -> inner viewport height = 10; 30 lines -> max_scroll = 20.
    let app = App::new(sample_file(30), 80, 13);
    assert_eq!(app.viewport_width(), 78);
    assert_eq!(app.viewport_height(), 10);
    assert_eq!(app.total_lines(), 30);
    assert_eq!(app.max_scroll(), 20);
    assert_eq!(app.scroll_offset(), 0);
    assert_eq!(app.current_line(), 1);
    assert_eq!(app.scroll_percent(), 0);
    assert!(!app.should_quit());
}

#[test]
fn empty_document_reports_zero_progress_and_stays_clamped() {
    let mut app = App::new(sample_file(0), 80, 20);
    assert_eq!(app.total_lines(), 0);
    assert_eq!(app.current_line(), 0);
    assert_eq!(app.scroll_percent(), 0);

    app.update(Action::ScrollDown);
    app.update(Action::JumpBottom);
    app.update(Action::PageDown);
    assert_eq!(app.scroll_offset(), 0);
    assert_eq!(app.current_line(), 0);
    assert_eq!(app.scroll_percent(), 0);
}

#[test]
fn short_document_fitting_in_viewport_reports_100_percent() {
    let mut app = App::new(sample_file(5), 80, 20);
    assert_eq!(app.max_scroll(), 0);
    assert_eq!(app.current_line(), 1);
    assert_eq!(app.scroll_percent(), 100);

    app.update(Action::ScrollDown);
    app.update(Action::JumpBottom);
    assert_eq!(app.scroll_offset(), 0);
    assert_eq!(app.scroll_percent(), 100);
}

#[test]
fn scroll_down_up_and_jumps_respect_bounds() {
    // Inner viewport height = 10, total_lines = 30 -> max_scroll = 20.
    let mut app = App::new(sample_file(30), 80, 13);

    // Scrolling up at top stays at 0.
    app.update(Action::ScrollUp);
    assert_eq!(app.scroll_offset(), 0);

    // Single line down/up.
    app.update(Action::ScrollDown);
    assert_eq!(app.scroll_offset(), 1);
    assert_eq!(app.current_line(), 2);

    // Half page down (+5 -> offset 6).
    app.update(Action::HalfPageDown);
    assert_eq!(app.scroll_offset(), 6);

    // Full page down (+10 -> offset 16).
    app.update(Action::PageDown);
    assert_eq!(app.scroll_offset(), 16);

    // Scrolling past bottom clamps to max_scroll (20, 100%).
    app.update(Action::PageDown);
    assert_eq!(app.scroll_offset(), 20);
    assert_eq!(app.current_line(), 21);
    assert_eq!(app.scroll_percent(), 100);

    // Half page up (-5 -> offset 15), full page up (-10 -> offset 5).
    app.update(Action::HalfPageUp);
    assert_eq!(app.scroll_offset(), 15);
    app.update(Action::PageUp);
    assert_eq!(app.scroll_offset(), 5);

    // JumpBottom and JumpTop.
    app.update(Action::JumpBottom);
    assert_eq!(app.scroll_offset(), 20);
    assert_eq!(app.scroll_percent(), 100);

    app.update(Action::JumpTop);
    assert_eq!(app.scroll_offset(), 0);
    assert_eq!(app.scroll_percent(), 0);
}

#[test]
fn resize_reclamps_scroll_offset_when_terminal_grows() {
    // Start with viewport height 10 on 30-line doc -> jump to bottom (offset = 20).
    let mut app = App::new(sample_file(30), 80, 13);
    app.update(Action::JumpBottom);
    assert_eq!(app.scroll_offset(), 20);

    // Grow terminal height to 28 -> inner height = 25 -> new max_scroll = 5.
    app.update(Action::Resize {
        width: 100,
        height: 28,
    });
    assert_eq!(app.viewport_width(), 98);
    assert_eq!(app.viewport_height(), 25);
    assert_eq!(app.scroll_offset(), 5);
    assert_eq!(app.scroll_percent(), 100);

    // Grow taller than document -> offset clamps to 0, still 100%.
    app.update(Action::Resize {
        width: 100,
        height: 50,
    });
    assert_eq!(app.scroll_offset(), 0);
    assert_eq!(app.scroll_percent(), 100);

    // Shrink to tiny terminal (0x0) without underflow or panic.
    app.update(Action::Resize {
        width: 0,
        height: 0,
    });
    assert_eq!(app.viewport_width(), 0);
    assert_eq!(app.viewport_height(), 0);
    assert_eq!(app.scroll_offset(), 0);
}

#[test]
fn quit_action_marks_app_for_exit() {
    let mut app = App::new(sample_file(10), 80, 24);
    assert!(!app.should_quit());

    app.update(Action::Quit);
    assert!(app.should_quit());
}
