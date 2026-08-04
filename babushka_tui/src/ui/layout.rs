use ratatui::layout::{Constraint, Layout, Rect};

pub struct Areas {
    pub explorer: Rect,
    pub editor: Rect,
    pub status: Rect,
}

pub fn areas(area: Rect) -> Areas {
    let [main, status] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(area);
    let [explorer, editor] = Layout::horizontal([Constraint::Length(24), Constraint::Min(0)]).areas(main);
    Areas {
        explorer,
        editor,
        status,
    }
}
