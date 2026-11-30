use crossterm::event::{self, Event, KeyCode};

pub enum AppEvent {
    Quit,
    Icryment,
    None,
}

pub fn read_key() -> std::io::Result<AppEvent> {
    match event::read()? {
        Event::Key(key) => match key.code {
            KeyCode::Char('q') => Ok(AppEvent::Quit),
            _ => Ok(AppEvent::Icryment),
        },

        Event::Resize(_, _) => Ok(AppEvent::None),

        _ => Ok(AppEvent::None),
    }
}
