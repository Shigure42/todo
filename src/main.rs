use std::path::Path;
use std::time::Duration;
use ratatui_textarea::TextArea;
use ratatui::crossterm::event::Event;

mod actions;
mod app;
mod commands;
mod db;
mod entity;
mod error;
mod input;
mod repository;
mod screens;
mod service;

use app::{App, Screen};
use commands::{create_todo, delete_todo, get_todo, list_todos, save_note, set_priority, toggle_todo};
use db::{connect, run_migrations};
use error::AppError;
use repository::TodoRepository;
use screens::{
    create_todo::render_create_todo,
    delete_confirm::render_delete_confirm,
    detail::render_detail,
    list::render_list,
    note_editor::render_note_editor,
};
use service::TodoService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db_dir = Path::new(".todo");
    if !db_dir.exists() {
        std::fs::create_dir_all(db_dir)?;
    }

    let db_url = "sqlite://.todo/todo.db?mode=rwc";
    let db = connect(db_url).await.map_err(|e| {
        eprintln!("Failed to connect to database: {}", e);
        e
    })?;

    run_migrations(&db).await.map_err(|e| {
        eprintln!("Failed to run migrations: {}", e);
        e
    })?;

    let repo = TodoRepository::new(db);
    let service = TodoService::new(repo);

    let mut terminal = ratatui::init();
    let mut app = App::new();

    load_todos(&service, &mut app).await;

    let mut note_editor_textarea: Option<TextArea<'static>> = None;
    let mut create_todo_textarea: Option<TextArea<'static>> = None;

    loop {
        terminal.draw(|f| match app.screen {
            Screen::List => {
                render_list(&mut app, f);
            }
            Screen::Detail => {
                render_detail(&app, f);
            }
            Screen::NoteEditor => {
                if let Some(ref ta) = note_editor_textarea {
                    render_note_editor(&app, f, ta);
                }
            }
            Screen::CreateTodo => {
                if let Some(ref ta) = create_todo_textarea {
                    render_create_todo(&app, f, ta);
                }
            }
            Screen::DeleteConfirm => {
                render_delete_confirm(f);
            }
        })?;

        if app.should_quit {
            break;
        }

        match ratatui::crossterm::event::poll(Duration::from_millis(50)) {
            Ok(true) => {
                if let Event::Key(key) = ratatui::crossterm::event::read()? {
                    if key.code == ratatui::crossterm::event::KeyCode::Char('c')
                        && key.modifiers.contains(ratatui::crossterm::event::KeyModifiers::CONTROL)
                    {
                        app.should_quit = true;
                    } else {
                        handle_key(
                            &mut app,
                            &key,
                            &mut note_editor_textarea,
                            &mut create_todo_textarea,
                            &service,
                        )
                        .await?;
                    }
                }
            }
            Ok(false) => {}
            Err(_) => {}
        }
    }

    ratatui::restore();
    Ok(())
}

async fn handle_key(
    app: &mut App,
    key: &ratatui::crossterm::event::KeyEvent,
    note_editor_textarea: &mut Option<TextArea<'static>>,
    create_todo_textarea: &mut Option<TextArea<'static>>,
    service: &TodoService,
) -> Result<(), AppError> {
    if let Some(action) =
        input::handle_screen_key(app, key, note_editor_textarea, create_todo_textarea)
    {
        execute_action(
            app,
            action,
            service,
            note_editor_textarea,
            create_todo_textarea,
        )
        .await?;
    } else if let Some(action) =
        input::translate_key(app, key, note_editor_textarea, create_todo_textarea)
    {
        execute_action(
            app,
            action,
            service,
            note_editor_textarea,
            create_todo_textarea,
        )
        .await?;
    }
    Ok(())
}

async fn load_todos(service: &TodoService, app: &mut App) {
    let prev_id = app.selected_id.clone();
    match list_todos(service).await {
        Ok(todos) => {
            app.todos = todos;
            if !app.todos.is_empty() {
                if let Some(ref id) = prev_id {
                    if let Some(idx) = app.todos.iter().position(|t| t.id == *id) {
                        app.list_state.select(Some(idx));
                        app.selected_id = prev_id;
                    } else {
                        app.list_state.select(Some(0));
                        app.selected_id = app.todos.first().map(|t| t.id.clone());
                    }
                } else {
                    app.list_state.select(Some(0));
                    app.selected_id = app.todos.first().map(|t| t.id.clone());
                }
            }
            app.error_message = None;
        }
        Err(e) => {
            app.error_message = Some(e.to_string());
        }
    }
}

async fn execute_action(
    app: &mut App,
    action: crate::actions::AppAction,
    service: &TodoService,
    note_editor_textarea: &mut Option<TextArea<'static>>,
    create_todo_textarea: &mut Option<TextArea<'static>>,
) -> Result<(), AppError> {
    match action {
        crate::actions::AppAction::Quit => {
            app.should_quit = true;
        }
        crate::actions::AppAction::GetTodo(id) => {
            match get_todo(service, &id).await {
                Ok(todo) => {
                    if let Some(idx) = app.todos.iter().position(|t| t.id == todo.id) {
                        app.todos[idx] = todo.clone();
                    }
                    app.selected_id = Some(todo.id.clone());
                }
                Err(e) => {
                    app.error_message = Some(e.to_string());
                }
            }
        }
        crate::actions::AppAction::CreateTodo(title) => {
            match create_todo(service, &title).await {
                Ok(()) => {
                    load_todos(service, app).await;
                    app.screen = Screen::List;
                    app.previous_screen = None;
                }
                Err(e) => {
                    app.error_message = Some(e.to_string());
                }
            }
        }
        crate::actions::AppAction::ToggleTodo(id) => {
            match toggle_todo(service, &id).await {
                Ok(()) => {
                    load_todos(service, app).await;
                }
                Err(e) => {
                    app.error_message = Some(e.to_string());
                }
            }
        }
        crate::actions::AppAction::DeleteTodo(id) => {
            match delete_todo(service, &id).await {
                Ok(()) => {
                    load_todos(service, app).await;
                    app.screen = Screen::List;
                    app.previous_screen = None;
                }
                Err(e) => {
                    app.error_message = Some(e.to_string());
                }
            }
        }
        crate::actions::AppAction::SaveNote(id, note) => {
            match save_note(service, &id, &note).await {
                Ok(()) => {
                    load_todos(service, app).await;
                    app.screen = Screen::Detail;
                    *note_editor_textarea = None;
                }
                Err(e) => {
                    app.error_message = Some(e.to_string());
                }
            }
        }
        crate::actions::AppAction::SetPriority(id, priority) => {
            match set_priority(service, &id, &priority).await {
                Ok(()) => {
                    let prev_id = app.selected_id.clone();
                    load_todos(service, app).await;
                    if let Some(ref prev) = prev_id {
                        if let Some(idx) = app.todos.iter().position(|t| t.id == *prev) {
                            app.list_state.select(Some(idx));
                        }
                    }
                }
                Err(e) => {
                    app.error_message = Some(e.to_string());
                }
            }
        }
        crate::actions::AppAction::CloseNoteEditor => {
            app.screen = Screen::Detail;
            *note_editor_textarea = None;
        }
        crate::actions::AppAction::CloseCreateTodo => {
            app.screen = Screen::List;
            app.previous_screen = None;
            *create_todo_textarea = None;
        }
    }
    Ok(())
}
