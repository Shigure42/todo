use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::Paragraph,
};

use crate::app::App;
use ratatui_textarea::TextArea;

pub fn render_create_todo(_app: &App, frame: &mut ratatui::Frame, textarea: &TextArea<'static>) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(frame.area());

    frame.render_widget(Paragraph::new("New Todo"), chunks[0]);
    frame.render_widget(textarea, chunks[1]);
    frame.render_widget(Paragraph::new("enter: save | esc: cancel"), chunks[2]);
}
