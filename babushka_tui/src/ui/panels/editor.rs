use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, Paragraph, Widget};

use crate::ui::theme::Theme;

pub struct EditorPanel<'a> {
    focused: bool,
    theme: &'a Theme,
}

impl<'a> EditorPanel<'a> {
    pub fn new(focused: bool, theme: &'a Theme) -> Self {
        Self { focused, theme }
    }
}

impl Widget for EditorPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let border = if self.focused {
            self.theme.accent
        } else {
            self.theme.muted
        };

        let lines = [
            "  No buffers open.",
            "",
            "  Tab        cycle focus",
            "  j/k        move selection",
            "  ?          help",
            "  q          quit",
        ]
        .into_iter()
        .map(Into::into)
        .collect::<Vec<_>>();

        let paragraph = Paragraph::new(lines)
            .block(Block::bordered().title(" Babushka ").border_style(border))
            .style(Style::new().fg(self.theme.file));

        paragraph.render(area, buf);
    }
}
