use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::screens::layout::vstack;
use ratatui_textarea::TextArea;

pub fn render_create_todo(_app: &App, frame: &mut ratatui::Frame, textarea: &TextArea<'static>) {
    let [header, body, footer] = vstack(frame.area());

    frame.render_widget(Paragraph::new("New Todo"), header);
    frame.render_widget(textarea, body);
    frame.render_widget(Paragraph::new("enter: save | esc: cancel"), footer);
}
