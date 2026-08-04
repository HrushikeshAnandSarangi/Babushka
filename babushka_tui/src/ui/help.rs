use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};

use crate::ui::theme::Theme;

pub fn render(frame: &mut ratatui::Frame, theme: &Theme) {
    let popup = centered_rect(60, 40, frame.area());
    let lines = [
        "Babushka keys",
        "",
        "q       quit",
        "?       toggle help",
        "Tab     cycle focus between panels",
        "j / k   move selection in Explorer",
        "up/down move selection in Explorer",
        "",
        "The focused panel border is highlighted.",
    ]
    .into_iter()
    .map(Into::into)
    .collect::<Vec<_>>();

    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::bordered().title(" Help "))
            .style(Style::new().fg(theme.file))
            .wrap(Wrap { trim: true }),
        popup,
    );
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let [_, v, _] =
        Layout::vertical([Constraint::Percentage((100 - percent_y) / 2), Constraint::Percentage(percent_y), Constraint::Percentage((100 - percent_y) / 2)]).areas(area);
    let [_, h, _] =
        Layout::horizontal([Constraint::Percentage((100 - percent_x) / 2), Constraint::Percentage(percent_x), Constraint::Percentage((100 - percent_x) / 2)]).areas(v);
    h
}
