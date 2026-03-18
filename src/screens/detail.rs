use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::Paragraph,
};

use crate::app::App;

pub fn render_detail(app: &App, frame: &mut ratatui::Frame) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Fill(1), Constraint::Length(1)])
        .split(frame.area());

    if let Some(selected_id) = &app.selected_id {
        if let Some(todo) = app.todos.iter().find(|t| &t.id == selected_id) {
            let content = if todo.note.is_empty() {
                format!("[{}] {}\n\nNote: (empty)", todo.status, todo.title)
            } else {
                format!(
                    "[{}] {}\n\n{}\n\nNote:\n{}",
                    todo.status, todo.title, todo.note, todo.note
                )
            };
            frame.render_widget(Paragraph::new(content), chunks[0]);
        }
    } else {
        frame.render_widget(Paragraph::new("No todo selected"), chunks[0]);
    }

    frame.render_widget(
        Paragraph::new("space: toggle | c: edit note | esc: back"),
        chunks[1],
    );
}
