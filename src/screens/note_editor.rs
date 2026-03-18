use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::screens::layout::vstack;
use ratatui_textarea::TextArea;

pub fn render_note_editor(app: &App, frame: &mut ratatui::Frame, textarea: &TextArea<'static>) {
    let [header, body, footer] = vstack(frame.area());

    if let Some(selected_id) = &app.selected_id {
        if let Some(todo) = app.todos.iter().find(|t| &t.id == selected_id) {
            frame.render_widget(Paragraph::new(todo.title.as_str()), header);
        }
    }

    frame.render_widget(textarea, body);
    frame.render_widget(Paragraph::new("ctrl+s: save | esc: cancel"), footer);
}
