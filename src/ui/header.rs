use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    text::{Line, Text},
    widgets::{Block, BorderType, Paragraph},
};

use crate::utils::shorten_path::shorten_path;

pub fn render(frame: &mut Frame, area: Rect, current_dir: &std::path::Path) {
    let version = env!("CARGO_PKG_VERSION");
    let current_dir = shorten_path(current_dir);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title("Header");

    let content = Paragraph::new(Text::from(vec![
        Line::from("Ducky CLI"),
        Line::from(format!("Version: {version}")),
        Line::from(current_dir),
    ]))
    .block(block)
    .alignment(Alignment::Center);

    frame.render_widget(content, area);
}
