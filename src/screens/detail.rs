use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::Color,
    widgets::Paragraph,
};

use crate::app::App;
use crate::entity::todo_item::priority_char;

pub fn render_detail(app: &App, frame: &mut ratatui::Frame) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Fill(1), Constraint::Length(1)])
        .split(frame.area());

    if let Some(selected_id) = &app.selected_id {
        if let Some(todo) = app.todos.iter().find(|t| &t.id == selected_id) {
            let time_info = if todo.status == "completed" {
                if let Some(completed_at) = &todo.completed_at {
                    format!(
                        "Created: {} | Completed: {}",
                        todo.created_at.format("%Y-%m-%d %H:%M:%S"),
                        completed_at.format("%Y-%m-%d %H:%M:%S")
                    )
                } else {
                    format!("Created: {}", todo.created_at.format("%Y-%m-%d %H:%M:%S"))
                }
            } else {
                format!("Created: {}", todo.created_at.format("%Y-%m-%d %H:%M:%S"))
            };

            let style = if todo.status == "completed" {
                ratatui::style::Style::new().fg(Color::DarkGray)
            } else {
                ratatui::style::Style::new()
            };

            let content = if todo.note.is_empty() {
                format!(
                    "[{}] [{}] {}\n\n{}\n\nComment: (empty)",
                    priority_char(todo.priority),
                    todo.status,
                    todo.title,
                    time_info
                )
            } else {
                format!(
                    "[{}] [{}] {}\n\n{}\n\nComment:\n{}",
                    priority_char(todo.priority),
                    todo.status,
                    todo.title,
                    time_info,
                    todo.note
                )
            };
            frame.render_widget(Paragraph::new(content).style(style), chunks[0]);
        }
    } else {
        frame.render_widget(Paragraph::new("No todo selected"), chunks[0]);
    }

    frame.render_widget(
        Paragraph::new("space: toggle | e: edit | enter: back"),
        chunks[1],
    );
}
