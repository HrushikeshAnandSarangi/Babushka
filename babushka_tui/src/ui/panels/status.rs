use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Paragraph, Widget};

use crate::app::{App, Focus, Mode};
use crate::ui::theme::Theme;

pub struct StatusBar<'a> {
    app: &'a App,
    theme: &'a Theme,
}

impl<'a> StatusBar<'a> {
    pub fn new(app: &'a App, theme: &'a Theme) -> Self {
        Self { app, theme }
    }
}

impl Widget for StatusBar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mode = match self.app.mode {
            Mode::Normal => " NORMAL ",
        };
        let focus = match self.app.focus {
            Focus::Explorer => "Explorer",
            Focus::Editor => "Editor",
        };
        let root = self.app.workspace.root.to_string_lossy();
        let left = format!("{mode} {focus:<10} {root}");
        let right = " ? help  q quit ";

        let width = area.width as usize;
        let pad = width.saturating_sub(left.len() + right.len());
        let line = format!("{left}{:>width$}{right}", "", width = pad);

        Paragraph::new(line)
            .style(Style::new().fg(self.theme.file).bg(self.theme.selection_bg))
            .render(area, buf);
    }
}
