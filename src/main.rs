use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    DefaultTerminal, Frame,
    layout::*,
    style::{Color, Style},
    widgets::{Block, BorderType, Paragraph},
};

fn main() -> std::io::Result<()> {
    // 1. Khởi tạo terminal (bật raw mode, vào alternate screen)
    let mut terminal = ratatui::init();

    // 2. Chạy vòng lặp chính
    let result = run(&mut terminal);

    // 3. Khôi phục terminal (tắt raw mode, thoát alternate screen)
    ratatui::restore();

    result
}

fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut count: i32 = 0;
    loop {
        // Vẽ UI mỗi frame
        terminal.draw(|frame| render(frame, count))?;

        // Chờ phím, bấm phím bất kỳ thì thoát
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => break Ok(()),
                _ => count += 1,
            }
        }
    }
}

fn render(frame: &mut Frame, count: i32) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(6),
        Constraint::Length(6),
        Constraint::Fill(1),
    ])
    .areas(frame.area());

    let header_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title("Header");
    frame.render_widget(header_block, header);

    let body_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title("Body");
    frame.render_widget(body_block, body);

    let footer_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Blue))
        .title("Footer");
    let footer_content = Paragraph::new(count.to_string()).block(footer_block);
    frame.render_widget(footer_content, footer);
}
