use std::path::Path;
use std::time::Duration;
use tokio::sync::mpsc;
use ratatui_textarea::{Input, TextArea};
use ratatui::crossterm::event::{Event, KeyEvent};

mod action;
mod app;
mod db;
mod effect;
mod entity;
mod error;
mod repository;
mod screens;
mod service;

use action::Action;
use app::{App, FilterMode, Screen};
use db::{connect, run_migrations};
use effect::Effect;
use error::AppError;
use repository::TodoRepository;
use screens::{
    create_todo::render_create_todo, delete_confirm::render_delete_confirm,
    detail::render_detail, help::render_help, list::render_list, note_editor::render_note_editor,
};
use service::TodoService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db_dir = Path::new("todo_data");
    if !db_dir.exists() {
        std::fs::create_dir_all(db_dir)?;
    }

    let db_url = "sqlite://todo_data/todo.db?mode=rwc";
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

    let (action_tx, mut action_rx) = mpsc::channel::<Action>(100);
    let (effect_tx, mut effect_rx) = mpsc::channel::<Effect>(100);

    let service_tx = effect_tx.clone();
    tokio::spawn(async move {
        while let Some(action) = action_rx.recv().await {
            let effect = process_action(&service, action).await;
            if service_tx.send(effect).await.is_err() {
                break;
            }
        }
    });

    let mut terminal = ratatui::init();
    let mut app = App::new(action_tx.clone());

    let _ = app.send_action(Action::ListTodos(FilterMode::Active)).await;

    let mut note_editor_textarea: Option<TextArea<'static>> = None;
    let mut create_todo_textarea: Option<TextArea<'static>> = None;
    let mut pending_action: Option<Action> = None;

    loop {
        // Drain all pending effects (non-blocking)
        while let Ok(effect) = effect_rx.try_recv() {
            handle_effect(&mut app, effect).await?;
        }

        // Render current state
        terminal.draw(|f| match app.screen {
            Screen::List => {
                render_list(&mut app, f);
                if app.previous_screen == Some(Screen::HelpOverlay) {
                    render_help(f);
                }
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
            Screen::HelpOverlay => {
                render_list(&mut app, f);
                render_help(f);
            }
            Screen::DeleteConfirm => {
                render_list(&mut app, f);
                render_delete_confirm(f);
            }
        })?;

        if app.should_quit {
            break;
        }

        // Send pending action if any
        if let Some(action) = pending_action.take() {
            if action == Action::Quit {
                break;
            }
            let _ = app.send_action(action).await;
            continue;
        }

        // Use poll instead of blocking read to allow effect processing
        match ratatui::crossterm::event::poll(Duration::from_millis(50)) {
            Ok(true) => {
                if let Event::Key(key) = ratatui::crossterm::event::read()? {
                    // Check screen-specific handlers first (they modify state)
                    let screen_action = handle_screen_key(
                        &key,
                        &mut app,
                        &mut note_editor_textarea,
                        &mut create_todo_textarea,
                    );

                    if let Some(action) = screen_action {
                        pending_action = Some(action);
                        continue;
                    }

                    // Translate regular keys to actions
                    if let Some(action) = translate_key(
                        &key,
                        &mut app,
                        &mut note_editor_textarea,
                        &mut create_todo_textarea,
                    ) {
                        pending_action = Some(action);
                    }
                }
            }
            Ok(false) => {
                // Timeout - loop back to process effects
            }
            Err(_) => {
                // Terminal event error - continue
            }
        }
    }

    ratatui::restore();
    Ok(())
}

// Handle screen-specific key events that modify screen state
fn handle_screen_key(
    key: &KeyEvent,
    app: &mut App,
    note_editor_textarea: &mut Option<TextArea<'static>>,
    create_todo_textarea: &mut Option<TextArea<'static>>,
) -> Option<Action> {
    match app.screen {
        Screen::NoteEditor => {
            if let Some(ref mut ta) = note_editor_textarea {
                let input: Input = (*key).into();
                ta.input(input.clone());

                if let Input { key: ratatui_textarea::Key::Esc, .. } = input {
                    app.screen = Screen::Detail;
                    *note_editor_textarea = None;
                    return Some(Action::CloseNoteEditor);
                }
                if let Input { key: ratatui_textarea::Key::Char('s'), ctrl: true, .. } = input {
                    if let Some(id) = app.selected_id.clone() {
                        let text = ta.lines().join("\n");
                        app.screen = Screen::Detail;
                        *note_editor_textarea = None;
                        return Some(Action::SaveNote(id, text));
                    }
                }
            }
            None
        }
        Screen::CreateTodo => {
            if let Some(ref mut ta) = create_todo_textarea {
                let input: Input = (*key).into();
                ta.input(input.clone());

                if let Input { key: ratatui_textarea::Key::Esc, .. } = input {
                    app.screen = Screen::List;
                    app.previous_screen = None;
                    *create_todo_textarea = None;
                    return Some(Action::CloseCreateTodo);
                }
                if let Input { key: ratatui_textarea::Key::Enter, .. } = input {
                    let text = ta.lines().first().cloned().unwrap_or_default();
                    if !text.trim().is_empty() {
                        app.screen = Screen::List;
                        app.previous_screen = None;
                        *create_todo_textarea = None;
                        return Some(Action::CreateTodo(text));
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn translate_key(
    key: &KeyEvent,
    app: &mut App,
    note_editor_textarea: &mut Option<TextArea<'static>>,
    create_todo_textarea: &mut Option<TextArea<'static>>,
) -> Option<Action> {
    use ratatui::crossterm::event::KeyCode;

    match key.code {
        KeyCode::Esc => match app.screen {
            Screen::List => {
                app.should_quit = true;
                Some(Action::Quit)
            }
            Screen::Detail => {
                app.screen = Screen::List;
                app.previous_screen = None;
                None
            }
            Screen::HelpOverlay => {
                app.screen = app.previous_screen.take().unwrap_or(Screen::List);
                None
            }
            Screen::DeleteConfirm => {
                app.screen = app.previous_screen.take().unwrap_or(Screen::List);
                None
            }
            Screen::NoteEditor => {
                app.screen = Screen::Detail;
                None
            }
            Screen::CreateTodo => {
                app.screen = Screen::List;
                app.previous_screen = None;
                *create_todo_textarea = None;
                None
            }
        },
        KeyCode::Char('q') => {
            app.should_quit = true;
            Some(Action::Quit)
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if app.screen == Screen::List {
                app.select_previous();
            }
            None
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if app.screen == Screen::List {
                app.select_next();
            }
            None
        }
        KeyCode::Enter => {
            if app.screen == Screen::List {
                if let Some(id) = &app.selected_id {
                    app.previous_screen = Some(Screen::List);
                    app.screen = Screen::Detail;
                    return Some(Action::GetTodo(id.clone()));
                }
            }
            None
        }
        KeyCode::Char(' ') => {
            if app.screen == Screen::List || app.screen == Screen::Detail {
                if let Some(id) = &app.selected_id {
                    return Some(Action::ToggleTodo(id.clone()));
                }
            }
            None
        }
        KeyCode::Char('c') => {
            if app.screen == Screen::List || app.screen == Screen::Detail {
                if let Some(id) = &app.selected_id {
                    if let Some(todo) = app.todos.iter().find(|t| &t.id == id) {
                        let lines: Vec<String> = todo.note.lines().map(|s| s.to_string()).collect();
                        let ta = ratatui_textarea::TextArea::new(lines);
                        *note_editor_textarea = Some(ta);
                        app.previous_screen = Some(app.screen.clone());
                        app.screen = Screen::NoteEditor;
                    }
                }
            }
            None
        }
        KeyCode::Char('a') => {
            if app.screen == Screen::List {
                app.filter_mode = match app.filter_mode {
                    FilterMode::Active => FilterMode::All,
                    FilterMode::All => FilterMode::Active,
                };
                return Some(Action::ListTodos(app.filter_mode.clone()));
            }
            None
        }
        KeyCode::Char('n') => {
            if app.screen == Screen::List {
                let mut ta = ratatui_textarea::TextArea::default();
                ta.set_placeholder_text("Enter todo title...");
                *create_todo_textarea = Some(ta);
                app.previous_screen = Some(Screen::List);
                app.screen = Screen::CreateTodo;
            } else if app.screen == Screen::DeleteConfirm {
                app.screen = app.previous_screen.take().unwrap_or(Screen::List);
            }
            None
        }
        KeyCode::Char('d') => {
            if (app.screen == Screen::List || app.screen == Screen::Detail) && app.selected_id.is_some() {
                    app.previous_screen = Some(app.screen.clone());
                    app.screen = Screen::DeleteConfirm;
                }
            None
        }
        KeyCode::Char('y') => {
            if app.screen == Screen::DeleteConfirm {
                if let Some(id) = app.selected_id.clone() {
                    app.screen = app.previous_screen.take().unwrap_or(Screen::List);
                    return Some(Action::DeleteTodo(id));
                }
            }
            None
        }
        KeyCode::Char('?') => {
            if app.screen == Screen::List {
                if app.previous_screen == Some(Screen::HelpOverlay) {
                    app.screen = Screen::List;
                    app.previous_screen = None;
                } else {
                    app.previous_screen = Some(Screen::HelpOverlay);
                    app.screen = Screen::HelpOverlay;
                }
            }
            None
        }
        _ => None,
    }
}

async fn handle_effect(app: &mut App, effect: Effect) -> Result<(), AppError> {
    match effect {
        Effect::TodosList(todos) => {
            let prev_id = app.selected_id.clone();
            app.todos = todos;
            if let Some(id) = prev_id {
                if let Some(idx) = app.todos.iter().position(|t| t.id == id) {
                    app.list_state.select(Some(idx));
                } else if !app.todos.is_empty() {
                    app.list_state.select(Some(0));
                    app.selected_id = app.todos.first().map(|t| t.id.clone());
                }
            } else if !app.todos.is_empty() {
                app.list_state.select(Some(0));
                app.selected_id = app.todos.first().map(|t| t.id.clone());
            }
            app.error_message = None;
        }
        Effect::TodoDetail(todo) => {
            // Update the todo in app.todos list if it exists, otherwise add it
            if let Some(idx) = app.todos.iter().position(|t| t.id == todo.id) {
                app.todos[idx] = todo.clone();
            }
            app.selected_id = Some(todo.id.clone());
        }
        Effect::TodoCreated(_) | Effect::TodoUpdated(_) | Effect::TodoDeleted => {
            let _ = app.send_action(Action::ListTodos(app.filter_mode.clone())).await;
            app.screen = Screen::List;
            app.previous_screen = None;
        }
        Effect::Error(e) => {
            app.error_message = Some(e.to_string());
        }
        Effect::Done => {}
    }
    Ok(())
}

async fn process_action(service: &TodoService, action: Action) -> Effect {
    match action {
        Action::ListTodos(filter_mode) => match filter_mode {
            FilterMode::All => match service.list_all().await {
                Ok(todos) => Effect::TodosList(todos),
                Err(e) => Effect::Error(e),
            },
            FilterMode::Active => match service.list_active().await {
                Ok(todos) => Effect::TodosList(todos),
                Err(e) => Effect::Error(e),
            },
        },
        Action::GetTodo(id) => match service.get_todo(&id).await {
            Ok(todo) => Effect::TodoDetail(todo),
            Err(e) => Effect::Error(e),
        },
        Action::CreateTodo(title) => match service.create_todo(&title).await {
            Ok(_todo) => Effect::TodoCreated(()),
            Err(e) => Effect::Error(e),
        },
        Action::ToggleTodo(id) => match service.toggle_todo(&id).await {
            Ok(_todo) => Effect::TodoUpdated(()),
            Err(e) => Effect::Error(e),
        },
        Action::DeleteTodo(id) => match service.delete_todo(&id).await {
            Ok(()) => Effect::TodoDeleted,
            Err(e) => Effect::Error(e),
        },
        Action::SaveNote(id, note) => match service.update_note(&id, &note).await {
            Ok(_todo) => Effect::TodoUpdated(()),
            Err(e) => Effect::Error(e),
        },
        Action::CloseNoteEditor => Effect::Done,
        Action::CloseCreateTodo => Effect::Done,
        _ => Effect::Done,
    }
}
