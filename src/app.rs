use crate::{
    event::{AppEvent, read_key},
    ui,
};

pub struct App {
    input: String,
}

impl App {
    pub fn new() -> Self {
        Self {
            input: String::new(),
        }
    }

    pub fn input(&self) -> &str {
        &self.input
    }

    pub fn input_mut(&mut self) -> &mut str {
        &mut self.input
    }
}

pub fn run(terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
    let mut count: i32 = 0;
    let current_dir = std::env::current_dir()?;

    loop {
        terminal.draw(|frame| {
            ui::render(frame, count, &current_dir);
        })?;

        match read_key()? {
            AppEvent::Quit => break,
            AppEvent::Icryment => count += 1,
            AppEvent::None => {}
        }
    }

    Ok(())
}
