use ratatui::crossterm::event::{KeyEvent, KeyModifiers};
use ratatui_textarea::{Input, TextArea};

use crate::actions::AppAction;
use crate::app::{App, Screen};

pub fn handle_screen_key(
    app: &mut App,
    key: &KeyEvent,
    note_editor_textarea: &mut Option<TextArea<'static>>,
    create_todo_textarea: &mut Option<TextArea<'static>>,
) -> Option<AppAction> {
    match app.screen {
        Screen::NoteEditor => {
            if let Some(ref mut ta) = note_editor_textarea {
                let input: Input = (*key).into();

                if key.modifiers.contains(KeyModifiers::CONTROL)
                    && key.code == ratatui::crossterm::event::KeyCode::Char('s')
                {
                    if let Some(id) = app.selected_id.clone() {
                        let text = ta.lines().join("\n");
                        return Some(AppAction::SaveNote(id, text));
                    }
                }

                if let Input {
                    key: ratatui_textarea::Key::Esc,
                    ..
                } = input
                {
                    return Some(AppAction::CloseNoteEditor);
                }

                ta.input(input.clone());
            }
            None
        }
        Screen::CreateTodo => {
            if let Some(ref mut ta) = create_todo_textarea {
                let input: Input = (*key).into();
                ta.input(input.clone());

                if let Input {
                    key: ratatui_textarea::Key::Esc,
                    ..
                } = input
                {
                    return Some(AppAction::CloseCreateTodo);
                }
                if let Input {
                    key: ratatui_textarea::Key::Enter,
                    ..
                } = input
                {
                    let text = ta.lines().first().cloned().unwrap_or_default();
                    if !text.trim().is_empty() {
                        return Some(AppAction::CreateTodo(text));
                    }
                }
            }
            None
        }
        _ => None,
    }
}

pub fn translate_key(
    app: &mut App,
    key: &KeyEvent,
    note_editor_textarea: &mut Option<TextArea<'static>>,
    create_todo_textarea: &mut Option<TextArea<'static>>,
) -> Option<AppAction> {
    use ratatui::crossterm::event::KeyCode;

    match key.code {
        KeyCode::Esc => match app.screen {
            Screen::List => Some(AppAction::Quit),
            Screen::Detail => {
                app.screen = Screen::List;
                app.previous_screen = None;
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
            Screen::DeleteConfirm => {
                app.screen = app.previous_screen.take().unwrap_or(Screen::List);
                None
            }
        },
        KeyCode::Char('q') => Some(AppAction::Quit),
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
                    return Some(AppAction::GetTodo(id.clone()));
                }
            } else if app.screen == Screen::Detail {
                app.screen = Screen::List;
                app.previous_screen = None;
            }
            None
        }
        KeyCode::Char(' ') => {
            if app.screen == Screen::List || app.screen == Screen::Detail {
                if let Some(id) = &app.selected_id {
                    return Some(AppAction::ToggleTodo(id.clone()));
                }
            }
            None
        }
        KeyCode::Char('e') => {
            if app.screen == Screen::List || app.screen == Screen::Detail {
                if let Some(id) = &app.selected_id {
                    if let Some(todo) = app.todos.iter().find(|t| &t.id == id) {
                        let lines: Vec<String> = todo.note.lines().map(|s| s.to_string()).collect();
                        let ta = TextArea::new(lines);
                        *note_editor_textarea = Some(ta);
                        app.previous_screen = Some(app.screen.clone());
                        app.screen = Screen::NoteEditor;
                    }
                }
            }
            None
        }
        KeyCode::Char('p') => {
            if app.screen == Screen::List || app.screen == Screen::Detail {
                if let Some(id) = &app.selected_id {
                    if let Some(todo) = app.todos.iter().find(|t| &t.id == id) {
                        let priorities = [1, 2, 3, 4];
                        let current = priorities
                            .iter()
                            .position(|&p| p == todo.priority)
                            .unwrap_or(0);
                        let next = priorities[(current + 1) % 4];
                        let next_char = match next {
                            1 => "S",
                            2 => "A",
                            3 => "B",
                            _ => "C",
                        };
                        return Some(AppAction::SetPriority(id.clone(), next_char.to_string()));
                    }
                }
            }
            None
        }
        KeyCode::Char('n') => {
            if app.screen == Screen::List {
                let mut ta = TextArea::default();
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
            if (app.screen == Screen::List || app.screen == Screen::Detail)
                && app.selected_id.is_some()
            {
                app.previous_screen = Some(app.screen.clone());
                app.screen = Screen::DeleteConfirm;
            }
            None
        }
        KeyCode::Char('y') => {
            if app.screen == Screen::DeleteConfirm {
                if let Some(id) = app.selected_id.clone() {
                    app.screen = app.previous_screen.take().unwrap_or(Screen::List);
                    return Some(AppAction::DeleteTodo(id));
                }
            }
            None
        }
        _ => None,
    }
}
