mod help;
mod layout;
mod panels;
mod theme;

use ratatui::Frame;

use crate::app::{App, Focus};
use crate::ui::panels::{EditorPanel, ExplorerPanel, StatusBar};

pub fn render(app: &App, frame: &mut Frame) {
    let areas = layout::areas(frame.area());
    let theme = theme::Theme::dark();

    frame.render_widget(
        ExplorerPanel::new(
            &app.workspace,
            app.explorer.selected,
            app.focus == Focus::Explorer,
            &theme,
        ),
        areas.explorer,
    );
    frame.render_widget(
        EditorPanel::new(app.focus == Focus::Editor, &theme),
        areas.editor,
    );
    frame.render_widget(StatusBar::new(app, &theme), areas.status);

    if app.help_open {
        help::render(frame, &theme);
    }
}
