use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, List, ListItem, ListState, StatefulWidget, Widget};

use crate::project::Workspace;
use crate::ui::theme::Theme;

pub struct ExplorerPanel<'a> {
    workspace: &'a Workspace,
    selected: usize,
    focused: bool,
    theme: &'a Theme,
}

impl<'a> ExplorerPanel<'a> {
    pub fn new(workspace: &'a Workspace, selected: usize, focused: bool, theme: &'a Theme) -> Self {
        Self {
            workspace,
            selected,
            focused,
            theme,
        }
    }
}

impl Widget for ExplorerPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let border = if self.focused {
            self.theme.accent
        } else {
            self.theme.muted
        };

        let items: Vec<ListItem> = self
            .workspace
            .entries
            .iter()
            .map(|entry| {
                let name = entry
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                if self.workspace.is_dir_entry(entry) {
                    ListItem::new(format!("{name}/")).style(Style::new().fg(self.theme.directory))
                } else {
                    ListItem::new(name).style(Style::new().fg(self.theme.file))
                }
            })
            .collect();

        let last = items.len().saturating_sub(1);
        let mut state = ListState::default();
        state.select(Some(self.selected.min(last)));

        let list = List::new(items)
            .block(
                Block::bordered()
                    .title(format!(" {} ", self.workspace.root.display()))
                    .border_style(border)
                    .title_style(Style::new().fg(self.theme.accent).bold()),
            )
            .highlight_style(Style::new().bg(self.theme.selection_bg))
            .highlight_symbol("> ");

        StatefulWidget::render(list, area, buf, &mut state);
    }
}
