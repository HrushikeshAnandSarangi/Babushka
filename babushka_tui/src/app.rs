use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::event::Event;
use crate::project::Workspace;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Explorer,
    Editor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
}

pub struct ExplorerState {
    pub selected: usize,
}

pub struct App {
    pub mode: Mode,
    pub focus: Focus,
    pub workspace: Workspace,
    pub explorer: ExplorerState,
    pub help_open: bool,
    pub quit: bool,
    pub size: (u16, u16),
}

impl App {
    pub fn new() -> Self {
        Self {
            mode: Mode::Normal,
            focus: Focus::Explorer,
            workspace: Workspace::discover(),
            explorer: ExplorerState { selected: 0 },
            help_open: false,
            quit: false,
            size: (0, 0),
        }
    }

    pub fn handle(&mut self, ev: Event) {
        match ev {
            Event::Key(key) => self.handle_key(key),
            Event::Tick => {}
            Event::Resize(w, h) => self.size = (w, h),
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if self.help_open {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => self.help_open = false,
                _ => {}
            }
            return;
        }
        match key.code {
            KeyCode::Char('q') if !key.modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Char('?') | KeyCode::Char('/') => self.help_open = true,
            KeyCode::Tab => self.cycle_focus(),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            _ => {}
        }
    }

    fn cycle_focus(&mut self) {
        self.focus = match self.focus {
            Focus::Explorer => Focus::Editor,
            Focus::Editor => Focus::Explorer,
        };
    }

    fn move_selection(&mut self, delta: isize) {
        if self.focus != Focus::Explorer {
            return;
        }
        let len = self.workspace.entries.len() as isize;
        if len == 0 {
            return;
        }
        let next = (self.explorer.selected as isize + delta).clamp(0, len - 1) as usize;
        self.explorer.selected = next;
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyModifiers};

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn quit_key_sets_quit() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('q')));
        assert!(app.quit);
    }

    #[test]
    fn ctrl_c_sets_quit() {
        let mut app = App::new();
        app.handle_key(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
        ));
        assert!(app.quit);
    }

    #[test]
    fn tab_cycles_focus() {
        let mut app = App::new();
        assert_eq!(app.focus, Focus::Explorer);
        app.handle_key(key(KeyCode::Tab));
        assert_eq!(app.focus, Focus::Editor);
        app.handle_key(key(KeyCode::Tab));
        assert_eq!(app.focus, Focus::Explorer);
    }

    #[test]
    fn selection_stays_in_bounds() {
        let mut app = App::new();
        for _ in 0..100 {
            app.handle_key(key(KeyCode::Down));
        }
        let max = app.workspace.entries.len().saturating_sub(1);
        assert!(app.explorer.selected <= max);
        for _ in 0..100 {
            app.handle_key(key(KeyCode::Up));
        }
        assert_eq!(app.explorer.selected, 0);
    }

    #[test]
    fn help_opens_and_closes() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('?')));
        assert!(app.help_open);
        app.handle_key(key(KeyCode::Esc));
        assert!(!app.help_open);
    }
}
