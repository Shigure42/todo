pub enum AppAction {
    Quit,
    GetTodo(String),
    CreateTodo(String),
    ToggleTodo(String),
    DeleteTodo(String),
    SaveNote(String, String),
    SetPriority(String, String),
    CloseNoteEditor,
    CloseCreateTodo,
}
