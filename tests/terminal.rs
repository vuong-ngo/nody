//! File: `tests/terminal.rs`
//! Description: Tests for `nody::should_quit_on_key` verifying key codes,
//! modifiers, and key-event kind filtering across platforms.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use nody::should_quit_on_key;

#[test]
fn quits_on_lowercase_q_press() {
    let key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    assert!(should_quit_on_key(key));
}

#[test]
fn quits_on_escape_press() {
    let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
    assert!(should_quit_on_key(key));
}

#[test]
fn quits_on_ctrl_c_press() {
    let key = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(should_quit_on_key(key));
}

#[test]
fn ignores_non_quit_keys_and_plain_c() {
    for key in [
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('Q'), KeyModifiers::SHIFT),
        KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    ] {
        assert!(!should_quit_on_key(key));
    }
}

#[test]
fn ignores_key_release_and_repeat_events() {
    let release_q = KeyEvent::new_with_kind(
        KeyCode::Char('q'),
        KeyModifiers::NONE,
        KeyEventKind::Release,
    );
    let repeat_q =
        KeyEvent::new_with_kind(KeyCode::Char('q'), KeyModifiers::NONE, KeyEventKind::Repeat);

    assert!(!should_quit_on_key(release_q));
    assert!(!should_quit_on_key(repeat_q));
}
