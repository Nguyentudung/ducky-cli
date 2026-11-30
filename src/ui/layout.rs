use ratatui::layout::{Constraint, Layout, Rect};

pub fn split(area: Rect) -> [Rect; 4] {
    Layout::vertical([
        Constraint::Length(6), // Header
        Constraint::Min(5),    // Chat / Body
        Constraint::Length(3), // Input
        Constraint::Length(1), // Footer
    ])
    .areas(area)
}
