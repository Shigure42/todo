use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    widgets::{List, ListItem},
};

use crate::app::App;

pub fn render_list(app: &mut App, frame: &mut ratatui::Frame) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(frame.area());

    render_header(app, frame, chunks[0]);
    render_todo_list(app, frame, chunks[1]);
    render_footer(app, frame, chunks[2]);
}

fn render_header(app: &App, frame: &mut ratatui::Frame, area: Rect) {
    let remaining = app.todos.iter().filter(|t| t.status == "pending").count();

    let header_text = if let Some(err) = &app.error_message {
        format!("[{} remaining] | Error: {}", remaining, err)
    } else {
        format!("[{} remaining]", remaining)
    };

    frame.render_widget(ratatui::widgets::Paragraph::new(header_text), area);
}

fn render_todo_list(app: &App, frame: &mut ratatui::Frame, area: Rect) {
    if app.todos.is_empty() {
        frame.render_widget(ratatui::widgets::Paragraph::new("No todos"), area);
        return;
    }

    let items: Vec<ListItem> = app
        .todos
        .iter()
        .map(|todo| {
            let mark = if todo.status == "completed" { "x" } else { " " };
            ListItem::new(format!("[{}] {}", mark, todo.title))
        })
        .collect();

    let list = List::new(items)
        .highlight_style(ratatui::style::Style::new().reversed())
        .highlight_symbol("> ");

    let mut state = app.list_state;
    frame.render_stateful_widget(list, area, &mut state);
}

fn render_footer(_app: &App, frame: &mut ratatui::Frame, area: Rect) {
    frame.render_widget(
        ratatui::widgets::Paragraph::new("j/k↑↓ select | space✓ | n new | d del | ? help"),
        area,
    );
}
