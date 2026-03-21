use std::time::Duration;

use ratatui::crossterm::event::{Event, KeyEvent};

use crate::app::App;
use crate::app::Screen;
use crate::domain::TodoService;
use crate::error::AppError;
use crate::screens;
use crate::screens::editor::EditorMode;

use super::handler;
use super::keymap;

pub async fn run(
    app: &mut App,
    service: &TodoService,
    exe_dir: &std::path::Path,
) -> Result<(), AppError> {
    let mut terminal = ratatui::init();

    loop {
        terminal
            .draw(|f| match app.screen {
                Screen::List => screens::list::render_list(app, f),
                Screen::Detail => screens::detail::render_detail(app, f),
                Screen::NoteEditor => {
                    if let Some(ref ta_cell) = app.note_editor {
                        screens::editor::render_editor(
                            f,
                            EditorMode::Edit,
                            &ta_cell.borrow(),
                            "enter: newline | ctrl+s: save | esc: cancel",
                        );
                    }
                }
                Screen::CreateTodo => {
                    if let Some(ref ta_cell) = app.create_todo_editor {
                        screens::editor::render_editor(
                            f,
                            EditorMode::Create,
                            &ta_cell.borrow(),
                            "enter: newline | ctrl+s: save | esc: cancel",
                        );
                    }
                }
                Screen::DeleteConfirm => {
                    match app.previous_screen.as_ref() {
                        Some(Screen::Detail) => screens::detail::render_detail(app, f),
                        _ => screens::list::render_list(app, f),
                    }
                    let selected_title = app
                        .selected_id
                        .as_ref()
                        .and_then(|id| app.todos.iter().find(|t| t.id == *id))
                        .map(|t| t.title.as_str());
                    screens::delete_confirm::render_delete_confirm(f, selected_title);
                }
            })
            .map_err(|e| AppError::Init(format!("draw failed: {}", e)))?;

        if app.should_quit {
            break;
        }

        if let Some(key) = read_key().await? {
            if key.code == ratatui::crossterm::event::KeyCode::Char('c')
                && key
                    .modifiers
                    .contains(ratatui::crossterm::event::KeyModifiers::CONTROL)
            {
                app.should_quit = true;
                continue;
            }

            if let Some(action) = keymap::handle_screen_key(app, &key) {
                handler::execute(app, action, service, exe_dir).await?;
            } else if let Some(action) = keymap::translate_key(app, &key) {
                handler::execute(app, action, service, exe_dir).await?;
            }
        }
    }

    ratatui::restore();
    Ok(())
}

async fn read_key() -> Result<Option<KeyEvent>, AppError> {
    loop {
        match ratatui::crossterm::event::poll(Duration::from_millis(50)) {
            Ok(true) => {
                if let Event::Key(key) =
                    ratatui::crossterm::event::read().map_err(|e| AppError::Init(e.to_string()))?
                {
                    return Ok(Some(key));
                }
            }
            Ok(false) => return Ok(None),
            Err(_) => return Ok(None),
        }
    }
}
