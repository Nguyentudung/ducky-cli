use ratatui::layout::{Constraint, Layout, Rect};

pub fn split(area: Rect) -> [Rect; 3] {
    Layout::vertical([
        Constraint::Length(5), // Header
        Constraint::Length(3), // Chat
        Constraint::Min(1),    // Footer
    ])
    .areas(area)
}
