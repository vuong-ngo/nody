//! File: `tests/ui.rs`
//! Description: Headless `ratatui::backend::TestBackend` rendering tests for
//! `nody::ui::draw` verifying Markdown styling, scrolling, status bar, and small terminals.

use std::path::PathBuf;

use nody::ui::{draw, draw_document};
use nody::{Action, App, LoadedFile};
use ratatui::Terminal;
use ratatui::backend::TestBackend;

fn render_app_to_text(app: &App, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("create test terminal");
    terminal.draw(|frame| draw(frame, app)).expect("draw frame");

    buffer_to_string(terminal.backend().buffer(), width, height)
}

fn buffer_to_string(buffer: &ratatui::buffer::Buffer, width: u16, height: u16) -> String {
    let mut lines = Vec::with_capacity(usize::from(height));
    for y in 0..height {
        let mut row = String::new();
        for x in 0..width {
            row.push_str(buffer[(x, y)].symbol());
        }
        lines.push(row);
    }
    lines.join("\n")
}

#[test]
fn renders_markdown_heading_content_and_status_bar() {
    let file = LoadedFile {
        path: PathBuf::from("README.md"),
        display_name: "README.md".to_owned(),
        content: "# Hello nody\n\nTiếng Việt **hoạt động** tốt.\n".to_owned(),
    };

    let app = App::new(file, 80, 10);
    let screen = render_app_to_text(&app, 80, 10);
    assert!(screen.contains("README.md"));
    assert!(screen.contains("# Hello nody"));
    assert!(screen.contains("Tiếng Việt hoạt động tốt."));
    assert!(!screen.contains("**hoạt động**"));
    assert!(screen.contains("Line 1/3 (100%)"));
    assert!(screen.contains("j/k: scroll  g/G: top/end  q: quit"));
}

#[test]
fn renders_scrolled_lines_and_updates_status_percentage() {
    let content = (1..=20)
        .map(|i| format!("- Row number {i:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let file = LoadedFile {
        path: PathBuf::from("long.md"),
        display_name: "long.md".to_owned(),
        content,
    };

    // Terminal height 8 -> inner viewport height 5 (rows 0..5 visible initially).
    let mut app = App::new(file, 80, 8);
    let top_screen = render_app_to_text(&app, 80, 8);
    assert!(top_screen.contains("• Row number 01"));
    assert!(!top_screen.contains("• Row number 20"));
    assert!(top_screen.contains("Line 1/20 (0%)"));

    app.update(Action::JumpBottom);
    let bottom_screen = render_app_to_text(&app, 80, 8);
    assert!(!bottom_screen.contains("• Row number 01"));
    assert!(bottom_screen.contains("• Row number 16"));
    assert!(bottom_screen.contains("• Row number 20"));
    assert!(bottom_screen.contains("Line 16/20 (100%)"));
}

#[test]
fn renders_empty_document_with_zero_lines() {
    let file = LoadedFile {
        path: PathBuf::from("empty.md"),
        display_name: "empty.md".to_owned(),
        content: String::new(),
    };

    let backend = TestBackend::new(60, 6);
    let mut terminal = Terminal::new(backend).expect("create test terminal");
    terminal
        .draw(|frame| draw_document(frame, &file))
        .expect("draw frame");

    let screen = buffer_to_string(terminal.backend().buffer(), 60, 6);
    assert!(screen.contains("empty.md"));
    assert!(screen.contains("Line 0/0 (0%)"));
}

#[test]
fn renders_without_panicking_on_very_small_terminal() {
    let file = LoadedFile {
        path: PathBuf::from("notes.md"),
        display_name: "notes.md".to_owned(),
        content: "A very long line that exceeds the narrow terminal viewport width\n".to_owned(),
    };

    let app = App::new(file, 20, 4);
    let screen = render_app_to_text(&app, 20, 4);
    assert_eq!(screen.lines().count(), 4);
}
