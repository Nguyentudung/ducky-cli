pub mod chat;
pub mod footer;
pub mod header;
pub mod input;
pub mod layout;

use ratatui::Frame;

pub fn render(frame: &mut Frame, count: i32, current_dir: &std::path::Path) {
    let areas = layout::split(frame.area());

    header::render(frame, areas[0], current_dir);
    chat::render(frame, areas[1]);
    input::render(frame, areas[2]);
    footer::render(frame, areas[3], count);
}
