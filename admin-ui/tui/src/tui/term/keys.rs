//! crossterm's key, as the screens take it.

use super::super::app::Key;

#[cfg(not(target_arch = "wasm32"))]
impl Key {
    /// crossterm's key, as the screens take it. The browser build owns its own
    /// input and does not touch crossterm's event types, so this translation
    /// exists only on the TTY side.
    #[must_use]
    pub fn from_event(event: ratatui::crossterm::event::KeyEvent) -> Option<Key> {
        use ratatui::crossterm::event::{KeyCode, KeyEventKind, KeyModifiers};

        if event.kind == KeyEventKind::Release {
            return None;
        }
        let ctrl = event.modifiers.contains(KeyModifiers::CONTROL);
        Some(match event.code {
            KeyCode::Char('c') if ctrl => Key::Interrupt,
            KeyCode::Char('u') if ctrl => Key::Clear,
            KeyCode::Char(_) if ctrl || event.modifiers.contains(KeyModifiers::ALT) => return None,
            KeyCode::Char(c) => Key::Char(c),
            KeyCode::Enter => Key::Enter,
            KeyCode::Esc => Key::Esc,
            KeyCode::Tab | KeyCode::BackTab => Key::Tab,
            KeyCode::Up => Key::Up,
            KeyCode::Down => Key::Down,
            KeyCode::Left => Key::Left,
            KeyCode::Right => Key::Right,
            KeyCode::PageUp => Key::PageUp,
            KeyCode::PageDown => Key::PageDown,
            KeyCode::Backspace | KeyCode::Delete => Key::Backspace,
            _ => return None,
        })
    }
}
