//! File: `src/ui.rs`
//! Description: Stateless `ratatui` rendering for the minimal `nody` TUI shell
//! (document viewport with border title and single-line bottom status bar).

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::loader::LoadedFile;

/// Renders the minimal TUI layout for a loaded document onto `frame`.
pub fn draw_document(frame: &mut Frame<'_>, file: &LoadedFile) {
    let areas = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).split(frame.area());
    let viewport_area = areas[0];
    let status_area = areas[1];

    let title = format!(" {} ", file.display_name);
    let body = Paragraph::new(file.content.as_str())
        .block(Block::default().borders(Borders::ALL).title(title));
    frame.render_widget(body, viewport_area);

    let line_count = file.content.lines().count();
    let status_text = format!(
        " {}  |  {} lines  |  q / Esc / Ctrl+C: quit ",
        file.display_name, line_count
    );
    let status_bar =
        Paragraph::new(status_text).style(Style::default().add_modifier(Modifier::REVERSED));
    frame.render_widget(status_bar, status_area);
}
