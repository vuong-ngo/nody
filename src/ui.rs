//! File: `src/ui.rs`
//! Description: Stateless `ratatui` rendering for `nody` — draws styled Markdown
//! lines in the scrollable document viewport and the bottom progress status bar.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::app::App;
use crate::loader::LoadedFile;

/// Renders the scrollable styled Markdown viewport and status bar from read-only `app` state.
pub fn draw(frame: &mut Frame<'_>, app: &App) {
    let areas = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).split(frame.area());
    let viewport_area = areas[0];
    let status_area = areas[1];

    let title = format!(" {} ", app.file().display_name);
    let body = Paragraph::new(app.document().lines().to_vec())
        .block(Block::default().borders(Borders::ALL).title(title))
        .scroll((app.scroll_offset_u16(), 0));
    frame.render_widget(body, viewport_area);

    let status_text = format!(
        " {}  |  Line {}/{} ({}%)  |  j/k: scroll  g/G: top/end  q: quit ",
        app.file().display_name,
        app.current_line(),
        app.total_lines(),
        app.scroll_percent(),
    );
    let status_bar =
        Paragraph::new(status_text).style(Style::default().add_modifier(Modifier::REVERSED));
    frame.render_widget(status_bar, status_area);
}

/// Convenience helper rendering a static `LoadedFile` at scroll offset `0`.
pub fn draw_document(frame: &mut Frame<'_>, file: &LoadedFile) {
    let area = frame.area();
    let app = App::new(file.clone(), area.width, area.height);
    draw(frame, &app);
}
