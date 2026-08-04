use ratatui::style::Color;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub accent: Color,
    pub muted: Color,
    pub selection_bg: Color,
    pub directory: Color,
    pub file: Color,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            accent: Color::Cyan,
            muted: Color::DarkGray,
            selection_bg: Color::Indexed(237),
            directory: Color::Blue,
            file: Color::White,
        }
    }
}
