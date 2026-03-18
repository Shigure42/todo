use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::Paragraph,
};

pub fn render_delete_confirm(frame: &mut ratatui::Frame) {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(5),
            Constraint::Fill(1),
        ])
        .split(frame.area());

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(20),
            Constraint::Fill(1),
        ])
        .split(vertical[1]);

    let text = Paragraph::new("delete?\ny: yes | n: no");
    let block = ratatui::widgets::Block::bordered().title("Confirm");
    frame.render_widget(text.block(block), horizontal[1]);
}
