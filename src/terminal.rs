//! File: `src/terminal.rs`
//! Description: RAII terminal session lifecycle (`TerminalSession`) with panic-safe
//! raw-mode and alternate-screen restoration, plus core quit-key detection.

use std::io::{self, Stdout};
use std::panic;
use std::sync::Once;

use crossterm::event::KeyEvent;
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::backend::CrosstermBackend;
use ratatui::{Frame, Terminal};

use crate::action::{self, Action};
use crate::error::AppError;

static PANIC_HOOK_ONCE: Once = Once::new();

/// RAII guard owning raw mode and the alternate screen for an interactive TUI session.
///
/// Dropping `TerminalSession` restores the user's terminal automatically if
/// [`TerminalSession::restore`] has not already been called.
pub struct TerminalSession {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    active: bool,
}

impl TerminalSession {
    /// Installs the panic-safe terminal hook, enables raw mode, and enters the alternate screen.
    pub fn enter() -> Result<Self, AppError> {
        install_panic_hook();
        enable_raw_mode().map_err(|source| AppError::Terminal { source })?;

        let mut stdout = io::stdout();
        if let Err(source) = execute!(stdout, EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(AppError::Terminal { source });
        }

        let backend = CrosstermBackend::new(stdout);
        let mut terminal = match Terminal::new(backend) {
            Ok(terminal) => terminal,
            Err(source) => {
                restore_terminal_best_effort();
                return Err(AppError::Terminal { source });
            }
        };

        if let Err(source) = terminal.clear() {
            restore_terminal_best_effort();
            return Err(AppError::Terminal { source });
        }

        Ok(Self {
            terminal,
            active: true,
        })
    }

    /// Returns the current terminal dimensions `(width, height)` in cells.
    pub fn size(&self) -> Result<(u16, u16), AppError> {
        let rect = self
            .terminal
            .size()
            .map_err(|source| AppError::Terminal { source })?;
        Ok((rect.width, rect.height))
    }

    /// Draws a single frame using the provided stateless render closure.
    pub fn draw(&mut self, render: impl FnOnce(&mut Frame<'_>)) -> Result<(), AppError> {
        self.terminal
            .draw(render)
            .map(|_| ())
            .map_err(|source| AppError::Terminal { source })
    }

    /// Explicitly leaves the alternate screen, disables raw mode, and restores the cursor.
    pub fn restore(&mut self) -> Result<(), AppError> {
        if !self.active {
            return Ok(());
        }
        self.active = false;

        let raw_result = disable_raw_mode();
        let screen_result = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let cursor_result = self.terminal.show_cursor();

        raw_result
            .and(screen_result)
            .and(cursor_result)
            .map_err(|source| AppError::Terminal { source })
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        if self.active {
            self.active = false;
            restore_terminal_best_effort();
        }
    }
}

/// Returns `true` when `key` represents an intentional quit command (`q`, `Esc`, or `Ctrl+C`).
pub fn should_quit_on_key(key: KeyEvent) -> bool {
    matches!(action::from_key_event(key), Some(Action::Quit))
}

fn install_panic_hook() {
    PANIC_HOOK_ONCE.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |panic_info| {
            restore_terminal_best_effort();
            previous(panic_info);
        }));
    });
}

fn restore_terminal_best_effort() {
    let _ = disable_raw_mode();
    let mut stdout = io::stdout();
    let _ = execute!(stdout, LeaveAlternateScreen, crossterm::cursor::Show);
}
