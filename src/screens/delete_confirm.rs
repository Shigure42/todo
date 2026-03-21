use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Clear, Paragraph},
};

fn centered_modal(area: Rect, width: u16, height: u16) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(height),
            Constraint::Fill(1),
        ])
        .split(area);

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(width),
            Constraint::Fill(1),
        ])
        .split(vertical[1]);

    horizontal[1]
}

pub fn render_delete_confirm(frame: &mut ratatui::Frame, todo_title: Option<&str>) {
    let modal = centered_modal(frame.area(), 36, 7);
    frame.render_widget(Clear, modal);

    let block = Block::default()
        .title(" Confirm Delete ")
        .title_alignment(Alignment::Left)
        .borders(Borders::ALL)
        .border_style(Style::new().fg(Color::White));

    let title = todo_title.unwrap_or("(unknown)");
    let text = Paragraph::new(format!("Delete this todo?\n\n{}\n\ny: yes   n: no", title))
        .alignment(Alignment::Center)
        .block(block);

    frame.render_widget(text, modal);
}
