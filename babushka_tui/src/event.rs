use std::time::Duration;

use color_eyre::Result;
use crossterm::event::{self, Event as CrosstermEvent, KeyEvent};
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy)]
pub enum Event {
    Key(KeyEvent),
    Tick,
    Resize(u16, u16),
}

pub struct EventLoop {
    rx: mpsc::Receiver<Event>,
    tick: tokio::time::Interval,
}

impl EventLoop {
    pub fn new() -> Result<Self> {
        let (tx, rx) = mpsc::channel(128);
        std::thread::Builder::new()
            .name("babushka-events".into())
            .spawn(move || loop {
                let keep_reading = match event::read() {
                    Ok(CrosstermEvent::Key(key)) => send(&tx, Event::Key(key)),
                    Ok(CrosstermEvent::Resize(w, h)) => send(&tx, Event::Resize(w, h)),
                    Ok(_) => true,
                    Err(_) => false,
                };
                if !keep_reading {
                    break;
                }
            })?;
        Ok(Self {
            rx,
            tick: tokio::time::interval(Duration::from_millis(250)),
        })
    }

    pub async fn next(&mut self) -> Option<Event> {
        tokio::select! {
            maybe = self.rx.recv() => maybe,
            _ = self.tick.tick() => Some(Event::Tick),
        }
    }
}

fn send(tx: &mpsc::Sender<Event>, ev: Event) -> bool {
    tx.blocking_send(ev).is_ok()
}
