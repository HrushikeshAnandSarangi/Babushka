mod app;
mod event;
mod project;
mod ui;

use color_eyre::Result;

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

#[tokio::main]
async fn run(terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
    let mut app = app::App::new();
    let mut events = event::EventLoop::new()?;

    while !app.quit {
        terminal.draw(|frame| ui::render(&app, frame))?;
        if let Some(ev) = events.next().await {
            app.handle(ev);
        }
    }
    Ok(())
}
