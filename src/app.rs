use crate::{
    event::{AppEvent, read_key},
    ui,
};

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
