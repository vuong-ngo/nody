//! File: `tests/snapshots.rs`
//! Description: Deterministic headless TUI snapshot tests (`ratatui::backend::TestBackend`
//! + `insta`) rendering real fixtures from `tests/fixtures/` across multiple terminal sizes.

use std::path::PathBuf;

use insta::assert_snapshot;
use nody::ui::draw;
use nody::{Action, App, load_file};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use unicode_width::UnicodeWidthStr;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn render_fixture_frame(name: &str, width: u16, height: u16, actions: &[Action]) -> String {
    let file = load_file(&fixture_path(name)).expect("fixture should load cleanly");
    let mut app = App::new(file, width, height);
    let mut current_width = width;
    let mut current_height = height;

    for &action in actions {
        if let Action::Resize {
            width: new_w,
            height: new_h,
        } = action
        {
            current_width = new_w;
            current_height = new_h;
        }
        app.update(action);
    }

    let backend = TestBackend::new(current_width, current_height);
    let mut terminal = Terminal::new(backend).expect("create test terminal");
    terminal
        .draw(|frame| draw(frame, &app))
        .expect("draw frame");

    let buffer = terminal.backend().buffer();
    let mut rows = Vec::with_capacity(usize::from(current_height));
    for y in 0..current_height {
        let mut row = String::new();
        let mut x = 0_u16;
        while x < current_width {
            let sym = buffer[(x, y)].symbol();
            row.push_str(sym);
            let step = u16::try_from(UnicodeWidthStr::width(sym).max(1)).unwrap_or(1);
            x = x.saturating_add(step);
        }
        rows.push(row);
    }
    rows.join("\n")
}

#[test]
fn snapshot_showcase_80x24() {
    let frame = render_fixture_frame("showcase.md", 80, 24, &[]);
    assert_snapshot!(frame);
}

#[test]
fn snapshot_showcase_40x12() {
    let frame = render_fixture_frame("showcase.md", 40, 12, &[]);
    assert_snapshot!(frame);
}

#[test]
fn snapshot_showcase_scrolled_bottom_80x24() {
    let frame = render_fixture_frame("showcase.md", 80, 24, &[Action::JumpBottom]);
    assert_snapshot!(frame);
}

#[test]
fn snapshot_unicode_vietnamese_48x16() {
    let frame = render_fixture_frame("unicode_vietnamese.md", 48, 16, &[]);
    assert_snapshot!(frame);
}

#[test]
fn snapshot_nested_lists_60x18() {
    let frame = render_fixture_frame("nested_lists.md", 60, 18, &[]);
    assert_snapshot!(frame);
}

#[test]
fn snapshot_empty_60x8() {
    let frame = render_fixture_frame("empty.md", 60, 8, &[]);
    assert_snapshot!(frame);
}

#[test]
fn snapshot_malformed_60x14() {
    let frame = render_fixture_frame("malformed.md", 60, 14, &[]);
    assert_snapshot!(frame);
}

#[test]
fn snapshot_large_resize_transition() {
    let frame = render_fixture_frame(
        "large.md",
        80,
        20,
        &[
            Action::JumpBottom,
            Action::Resize {
                width: 50,
                height: 14,
            },
        ],
    );
    assert_snapshot!(frame);
}
