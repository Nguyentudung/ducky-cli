use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    DefaultTerminal, Frame,
    layout::*,
    style::{Color, Style},
    text::{Line, Text},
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
    let current_dir = std::env::current_dir()?;
    loop {
        // Vẽ UI mỗi frame
        terminal.draw(|frame| render(frame, count, &current_dir))?;

        // Chờ phím, bấm phím bất kỳ thì thoát
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => break Ok(()),
                _ => count += 1,
            }
        }
    }
}

fn render(frame: &mut Frame, count: i32, current_dir: &std::path::Path) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(6),
        Constraint::Length(6),
        Constraint::Min(3),
    ])
    .areas(frame.area());

    let _version = env!("CARGO_PKG_VERSION");
    let current_dir = shorten_path(&current_dir);
    let header_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title("Header");
    let header_content = Paragraph::new(Text::from(vec![
        Line::from("Ducky CLI"),
        Line::from(format!("Version: {}", &_version)),
        Line::from(current_dir),
    ]))
    .block(header_block)
    .alignment(Alignment::Center);
    frame.render_widget(header_content, header);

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

fn shorten_path(path: &std::path::Path) -> String {
    let Some(home) = dirs::home_dir() else {
        return path.display().to_string();
    };

    if path == home {
        return "~".to_string();
    }

    match path.strip_prefix(&home) {
        Ok(relative) => format!("~/{}", relative.display()),
        Err(_) => path.display().to_string(),
    }
}
