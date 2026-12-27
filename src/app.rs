//! File: `src/app.rs`
//! Description: Unidirectional application state (`App`) managing rendered Markdown
//! lines, viewport size, bounded scroll offsets, progress percentage, and resize re-wrapping.

use crate::action::Action;
use crate::loader::LoadedFile;
use crate::markdown::{self, Document};

const STATUS_BAR_HEIGHT: u16 = 1;
const BORDER_HORIZONTAL: u16 = 2;
const BORDER_VERTICAL: u16 = 2;

/// Computes the inner scrollable document viewport `(width, height)` for a terminal size.
///
/// Accounts for the single-line bottom status bar and the outer document border.
pub fn viewport_dimensions(terminal_width: u16, terminal_height: u16) -> (usize, usize) {
    let inner_width = usize::from(terminal_width.saturating_sub(BORDER_HORIZONTAL));
    let inner_height =
        usize::from(terminal_height.saturating_sub(STATUS_BAR_HEIGHT + BORDER_VERTICAL));
    (inner_width, inner_height)
}

/// Interactive viewer state driven exclusively by [`Action`] events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    file: LoadedFile,
    document: Document,
    scroll_offset: usize,
    viewport_width: usize,
    viewport_height: usize,
    should_quit: bool,
}

impl App {
    /// Creates a new viewer state with `file` rendered for the given terminal size.
    pub fn new(file: LoadedFile, terminal_width: u16, terminal_height: u16) -> Self {
        let (viewport_width, viewport_height) =
            viewport_dimensions(terminal_width, terminal_height);
        let render_width = u16::try_from(viewport_width).unwrap_or(u16::MAX);
        let document = markdown::render(&file.content, render_width);

        Self {
            file,
            document,
            scroll_offset: 0,
            viewport_width,
            viewport_height,
            should_quit: false,
        }
    }

    /// Returns the loaded Markdown file being viewed.
    pub fn file(&self) -> &LoadedFile {
        &self.file
    }

    /// Returns the currently rendered Markdown [`Document`] wrapped to the viewport width.
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// Returns the total number of rendered lines in the current document.
    pub fn total_lines(&self) -> usize {
        self.document.line_count()
    }

    /// Returns the zero-based top visible line offset (always clamped to `0..=max_scroll()`).
    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    /// Returns the scroll offset saturated to `u16` for `ratatui::widgets::Paragraph::scroll`.
    pub fn scroll_offset_u16(&self) -> u16 {
        u16::try_from(self.scroll_offset).unwrap_or(u16::MAX)
    }

    /// Returns the inner viewport width in columns.
    pub fn viewport_width(&self) -> usize {
        self.viewport_width
    }

    /// Returns the inner viewport height in rows.
    pub fn viewport_height(&self) -> usize {
        self.viewport_height
    }

    /// Returns `true` once an [`Action::Quit`] transition has been processed.
    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    /// Returns the maximum valid scroll offset for the current document and viewport height.
    pub fn max_scroll(&self) -> usize {
        self.total_lines().saturating_sub(self.viewport_height)
    }

    /// Returns the 1-based line number shown at the top of the viewport (`0` for empty documents).
    pub fn current_line(&self) -> usize {
        if self.total_lines() == 0 {
            0
        } else {
            self.scroll_offset.saturating_add(1)
        }
    }

    /// Returns reading progress as an integer percentage (`0..=100`).
    ///
    /// Empty documents report `0%`; non-empty documents that fit completely in the viewport
    /// report `100%`.
    pub fn scroll_percent(&self) -> u8 {
        if self.total_lines() == 0 {
            return 0;
        }
        let max_scroll = self.max_scroll();
        if max_scroll == 0 {
            return 100;
        }
        let scaled = (self.scroll_offset as u128 * 100) / (max_scroll as u128);
        u8::try_from(scaled.min(100)).unwrap_or(100)
    }

    /// Applies a single [`Action`] to mutate state while preserving all scroll invariants.
    pub fn update(&mut self, action: Action) {
        match action {
            Action::ScrollDown => self.scroll_down(1),
            Action::ScrollUp => self.scroll_up(1),
            Action::HalfPageDown => self.scroll_down(self.half_page_step()),
            Action::HalfPageUp => self.scroll_up(self.half_page_step()),
            Action::PageDown => self.scroll_down(self.full_page_step()),
            Action::PageUp => self.scroll_up(self.full_page_step()),
            Action::JumpTop => self.scroll_offset = 0,
            Action::JumpBottom => self.scroll_offset = self.max_scroll(),
            Action::Resize { width, height } => {
                let (viewport_width, viewport_height) = viewport_dimensions(width, height);
                let width_changed = viewport_width != self.viewport_width;
                self.viewport_width = viewport_width;
                self.viewport_height = viewport_height;
                if width_changed {
                    let render_width = u16::try_from(viewport_width).unwrap_or(u16::MAX);
                    self.document = markdown::render(&self.file.content, render_width);
                }
                self.clamp_scroll();
            }
            Action::Quit => self.should_quit = true,
        }
    }

    fn half_page_step(&self) -> usize {
        (self.viewport_height / 2).max(1)
    }

    fn full_page_step(&self) -> usize {
        self.viewport_height.max(1)
    }

    fn scroll_down(&mut self, lines: usize) {
        self.scroll_offset = self.scroll_offset.saturating_add(lines);
        self.clamp_scroll();
    }

    fn scroll_up(&mut self, lines: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(lines);
    }

    fn clamp_scroll(&mut self) {
        self.scroll_offset = self.scroll_offset.min(self.max_scroll());
    }
}
