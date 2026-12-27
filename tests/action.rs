//! File: `tests/action.rs`
//! Description: Comprehensive tests for `nody::action::from_key_event` and `from_event`
//! verifying Vim keybindings, modifiers, resize events, and release/repeat filtering.

use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use nody::Action;
use nody::action::{from_event, from_key_event};

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn maps_single_line_scroll_keys() {
    assert_eq!(
        from_key_event(press(KeyCode::Char('j'))),
        Some(Action::ScrollDown)
    );
    assert_eq!(
        from_key_event(press(KeyCode::Down)),
        Some(Action::ScrollDown)
    );
    assert_eq!(
        from_key_event(press(KeyCode::Char('k'))),
        Some(Action::ScrollUp)
    );
    assert_eq!(from_key_event(press(KeyCode::Up)), Some(Action::ScrollUp));
}

#[test]
fn maps_half_page_and_full_page_keys() {
    assert_eq!(
        from_key_event(press(KeyCode::Char('d'))),
        Some(Action::HalfPageDown)
    );
    assert_eq!(
        from_key_event(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL)),
        Some(Action::HalfPageDown)
    );
    assert_eq!(
        from_key_event(press(KeyCode::Char('u'))),
        Some(Action::HalfPageUp)
    );
    assert_eq!(
        from_key_event(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)),
        Some(Action::HalfPageUp)
    );
    assert_eq!(
        from_key_event(press(KeyCode::PageDown)),
        Some(Action::PageDown)
    );
    assert_eq!(
        from_key_event(press(KeyCode::Char(' '))),
        Some(Action::PageDown)
    );
    assert_eq!(from_key_event(press(KeyCode::PageUp)), Some(Action::PageUp));
}

#[test]
fn maps_top_and_bottom_jump_keys() {
    assert_eq!(
        from_key_event(press(KeyCode::Char('g'))),
        Some(Action::JumpTop)
    );
    assert_eq!(from_key_event(press(KeyCode::Home)), Some(Action::JumpTop));
    assert_eq!(
        from_key_event(KeyEvent::new(KeyCode::Char('G'), KeyModifiers::SHIFT)),
        Some(Action::JumpBottom)
    );
    assert_eq!(
        from_key_event(KeyEvent::new(KeyCode::Char('G'), KeyModifiers::NONE)),
        Some(Action::JumpBottom)
    );
    assert_eq!(
        from_key_event(press(KeyCode::End)),
        Some(Action::JumpBottom)
    );
}

#[test]
fn maps_quit_keys_only_on_press() {
    assert_eq!(
        from_key_event(press(KeyCode::Char('q'))),
        Some(Action::Quit)
    );
    assert_eq!(from_key_event(press(KeyCode::Esc)), Some(Action::Quit));
    assert_eq!(
        from_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Some(Action::Quit)
    );

    let repeat_q =
        KeyEvent::new_with_kind(KeyCode::Char('q'), KeyModifiers::NONE, KeyEventKind::Repeat);
    let release_q = KeyEvent::new_with_kind(
        KeyCode::Char('q'),
        KeyModifiers::NONE,
        KeyEventKind::Release,
    );
    assert_eq!(from_key_event(repeat_q), None);
    assert_eq!(from_key_event(release_q), None);
}

#[test]
fn navigation_keys_accept_repeat_but_ignore_release() {
    let repeat_j =
        KeyEvent::new_with_kind(KeyCode::Char('j'), KeyModifiers::NONE, KeyEventKind::Repeat);
    let release_j = KeyEvent::new_with_kind(
        KeyCode::Char('j'),
        KeyModifiers::NONE,
        KeyEventKind::Release,
    );
    assert_eq!(from_key_event(repeat_j), Some(Action::ScrollDown));
    assert_eq!(from_key_event(release_j), None);
}

#[test]
fn ignores_unbound_keys_and_maps_resize_events() {
    assert_eq!(from_key_event(press(KeyCode::Char('x'))), None);
    assert_eq!(from_key_event(press(KeyCode::Enter)), None);
    assert_eq!(
        from_event(&Event::Resize(120, 40)),
        Some(Action::Resize {
            width: 120,
            height: 40,
        })
    );
    assert_eq!(from_event(&Event::FocusGained), None);
}
