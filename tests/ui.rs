//! File: `tests/ui.rs`
//! Description: Headless `ratatui::backend::TestBackend` rendering tests for
//! `nody::ui::draw_document` verifying title, content, status bar, and small viewports.

use std::path::PathBuf;

use nody::LoadedFile;
use nody::ui::draw_document;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

fn render_to_text(file: &LoadedFile, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("create test terminal");
    terminal
        .draw(|frame| draw_document(frame, file))
        .expect("draw frame");

    let buffer = terminal.backend().buffer();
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
fn renders_title_content_and_status_bar() {
    let file = LoadedFile {
        path: PathBuf::from("README.md"),
        display_name: "README.md".to_owned(),
        content: "# Hello nody\n\nTiếng Việt hoạt động tốt.\n".to_owned(),
    };

    let screen = render_to_text(&file, 80, 10);
    assert!(screen.contains("README.md"));
    assert!(screen.contains("# Hello nody"));
    assert!(screen.contains("Tiếng Việt hoạt động tốt."));
    assert!(screen.contains("3 lines"));
    assert!(screen.contains("q / Esc / Ctrl+C: quit"));
}

#[test]
fn renders_empty_document_with_zero_lines() {
    let file = LoadedFile {
        path: PathBuf::from("empty.md"),
        display_name: "empty.md".to_owned(),
        content: String::new(),
    };

    let screen = render_to_text(&file, 60, 6);
    assert!(screen.contains("empty.md"));
    assert!(screen.contains("0 lines"));
}

#[test]
fn renders_without_panicking_on_very_small_terminal() {
    let file = LoadedFile {
        path: PathBuf::from("notes.md"),
        display_name: "notes.md".to_owned(),
        content: "A very long line that exceeds the narrow terminal viewport width\n".to_owned(),
    };

    let screen = render_to_text(&file, 20, 4);
    assert_eq!(screen.lines().count(), 4);
}
