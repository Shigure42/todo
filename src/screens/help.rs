use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::Paragraph,
};

pub fn render_help(frame: &mut ratatui::Frame) {
    let help_text = r#"j/k ↑↓ : select
space: toggle
n: new | d: del
c: edit note
a: filter
q: quit
?: help"#;

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(10),
            Constraint::Fill(1),
        ])
        .split(frame.area());

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(30),
            Constraint::Fill(1),
        ])
        .split(vertical[1]);

    frame.render_widget(Paragraph::new(help_text), horizontal[1]);
}
