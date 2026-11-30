use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, BorderType, Paragraph},
};

pub fn render(frame: &mut Frame, area: Rect, count: i32) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Blue))
        .title("Footer");

    let footer = Paragraph::new(format!("Count: {count} | Press q to quit")).block(block);

    frame.render_widget(footer, area);
}
