mod app;
mod event;
mod terminal;
mod ui;
mod utils;

fn main() -> std::io::Result<()> {
    let mut terminal = terminal::init();

    let result = app::run(&mut terminal);

    terminal::restore();

    result
}
