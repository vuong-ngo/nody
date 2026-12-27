//! File: `src/action.rs`
//! Description: Pure mapping from terminal input events (`crossterm::event::Event`)
//! into domain navigation and lifecycle actions (`Action`).

use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// High-level user or terminal intent handled by [`crate::App::update`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Scroll down by one line.
    ScrollDown,
    /// Scroll up by one line.
    ScrollUp,
    /// Scroll down by half of the visible viewport height.
    HalfPageDown,
    /// Scroll up by half of the visible viewport height.
    HalfPageUp,
    /// Scroll down by one full viewport height.
    PageDown,
    /// Scroll up by one full viewport height.
    PageUp,
    /// Jump to the first line of the document.
    JumpTop,
    /// Jump to the bottom of the document.
    JumpBottom,
    /// Update cached viewport dimensions after a terminal resize.
    Resize {
        /// New terminal width in columns.
        width: u16,
        /// New terminal height in rows.
        height: u16,
    },
    /// Exit the interactive TUI cleanly.
    Quit,
}

/// Converts a raw terminal [`Event`] into a domain [`Action`], if applicable.
pub fn from_event(event: &Event) -> Option<Action> {
    match *event {
        Event::Key(key) => from_key_event(key),
        Event::Resize(width, height) => Some(Action::Resize { width, height }),
        _ => None,
    }
}

/// Converts a terminal [`KeyEvent`] into a domain [`Action`], if bound.
///
/// Key release events are always ignored. Quit keys require an explicit press event
/// (ignoring key repeat), while navigation keys accept both press and repeat.
pub fn from_key_event(key: KeyEvent) -> Option<Action> {
    if key.kind == KeyEventKind::Release {
        return None;
    }

    if matches!(
        (key.code, key.modifiers),
        (KeyCode::Char('q'), KeyModifiers::NONE)
            | (KeyCode::Esc, _)
            | (KeyCode::Char('c'), KeyModifiers::CONTROL)
    ) {
        return (key.kind == KeyEventKind::Press).then_some(Action::Quit);
    }

    match (key.code, key.modifiers) {
        (KeyCode::Char('j') | KeyCode::Down, KeyModifiers::NONE) => Some(Action::ScrollDown),
        (KeyCode::Char('k') | KeyCode::Up, KeyModifiers::NONE) => Some(Action::ScrollUp),
        (KeyCode::Char('d'), KeyModifiers::NONE | KeyModifiers::CONTROL) => {
            Some(Action::HalfPageDown)
        }
        (KeyCode::Char('u'), KeyModifiers::NONE | KeyModifiers::CONTROL) => {
            Some(Action::HalfPageUp)
        }
        (KeyCode::PageDown | KeyCode::Char(' '), KeyModifiers::NONE) => Some(Action::PageDown),
        (KeyCode::PageUp, KeyModifiers::NONE) => Some(Action::PageUp),
        (KeyCode::Char('g') | KeyCode::Home, KeyModifiers::NONE) => Some(Action::JumpTop),
        (KeyCode::Char('G'), KeyModifiers::NONE | KeyModifiers::SHIFT)
        | (KeyCode::End, KeyModifiers::NONE) => Some(Action::JumpBottom),
        _ => None,
    }
}
