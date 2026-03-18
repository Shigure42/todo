use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::Paragraph,
};

use crate::app::App;
use ratatui_textarea::TextArea;

pub fn render_note_editor(app: &App, frame: &mut ratatui::Frame, textarea: &TextArea<'static>) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(frame.area());

    if let Some(selected_id) = &app.selected_id {
        if let Some(todo) = app.todos.iter().find(|t| &t.id == selected_id) {
            frame.render_widget(Paragraph::new(todo.title.as_str()), chunks[0]);
        }
    }

    frame.render_widget(textarea, chunks[1]);
    frame.render_widget(Paragraph::new("ctrl+s: save | esc: cancel"), chunks[2]);
}
