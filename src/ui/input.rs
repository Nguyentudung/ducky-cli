use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, BorderType, Paragraph},
};

pub fn render(frame: &mut Frame, area: Rect) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title("Input");

    let input = Paragraph::new("Type something...").block(block);

    frame.render_widget(input, area);
}
