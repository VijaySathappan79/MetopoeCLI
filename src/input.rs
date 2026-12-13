use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// A game-intent, decoupled from the raw key that produced it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Pause,
    Restart,
    Quit,
    Back,
    Theme,
    Sound,
    Scores,
    Settings,
    HowToPlay,
    None,
}

pub fn action(key: KeyEvent) -> Action {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('c') | KeyCode::Char('C') => Action::Quit,
            _ => Action::None,
        };
    }

    match key.code {
        KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => Action::Up,
        KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => Action::Down,
        KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => Action::Left,
        KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => Action::Right,
        KeyCode::Enter | KeyCode::Char(' ') => Action::Confirm,
        KeyCode::Char('p') | KeyCode::Char('P') => Action::Pause,
        KeyCode::Char('r') | KeyCode::Char('R') => Action::Restart,
        KeyCode::Char('q') | KeyCode::Char('Q') => Action::Quit,
        KeyCode::Char('t') | KeyCode::Char('T') => Action::Theme,
        KeyCode::Char('m') | KeyCode::Char('M') => Action::Sound,
        KeyCode::Char('l') | KeyCode::Char('L') => Action::Scores,
        KeyCode::Char('g') | KeyCode::Char('G') => Action::Settings,
        KeyCode::Char('h') | KeyCode::Char('H') => Action::HowToPlay,
        KeyCode::Esc => Action::Back,
        _ => Action::None,
    }
}
