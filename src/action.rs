use crate::app::FilterMode;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    ListTodos(FilterMode),
    GetTodo(String),
    CreateTodo(String),
    ToggleTodo(String),
    DeleteTodo(String),
    SaveNote(String, String),
    CloseNoteEditor,
    CloseCreateTodo,
    Quit,
}
