use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{List, ListItem},
};

use crate::app::App;
use crate::entity::todo_item::priority_char;
use crate::screens::layout::vstack;

pub fn render_list(app: &mut App, frame: &mut ratatui::Frame) {
    let [header, body, footer] = vstack(frame.area());

    render_header(app, frame, header);
    render_todo_list(app, frame, body);
    render_footer(app, frame, footer);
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

fn render_todo_list(app: &mut App, frame: &mut ratatui::Frame, area: Rect) {
    if app.todos.is_empty() {
        frame.render_widget(ratatui::widgets::Paragraph::new("No todos"), area);
        return;
    }

    let items: Vec<ListItem> = app
        .todos
        .iter()
        .map(|todo| {
            let status = if todo.status == "completed" {
                "✓"
            } else {
                "○"
            };
            let style = if todo.status == "completed" {
                Style::new().fg(Color::DarkGray)
            } else {
                Style::new()
            };
            ListItem::new(format!(
                "{} {}  {}",
                status,
                priority_char(todo.priority),
                todo.title
            ))
            .style(style)
        })
        .collect();

    let list = List::new(items)
        .highlight_style(ratatui::style::Style::new().reversed())
        .highlight_symbol("> ");

    frame.render_stateful_widget(list, area, &mut app.list_state);
}

fn render_footer(_app: &App, frame: &mut ratatui::Frame, area: Rect) {
    frame.render_widget(
        ratatui::widgets::Paragraph::new(
            "j/k↑↓ select | space✓ | e: edit | p priority | n new | d: del",
        ),
        area,
    );
}
