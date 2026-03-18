use ratatui::widgets::ListState;
use tokio::sync::mpsc;

use crate::action::Action;
use crate::entity::todo_item::Model as TodoModel;
use crate::error::AppError;

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    List,
    Detail,
    NoteEditor,
    CreateTodo,
    HelpOverlay,
    DeleteConfirm,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FilterMode {
    Active,
    All,
}

pub struct App {
    pub screen: Screen,
    pub previous_screen: Option<Screen>,
    pub todos: Vec<TodoModel>,
    pub list_state: ListState,
    pub selected_id: Option<String>,
    pub filter_mode: FilterMode,
    pub error_message: Option<String>,
    pub should_quit: bool,
    pub action_tx: mpsc::Sender<Action>,
}

impl App {
    pub fn new(action_tx: mpsc::Sender<Action>) -> Self {
        Self {
            screen: Screen::List,
            previous_screen: None,
            todos: Vec::new(),
            list_state: ListState::default(),
            selected_id: None,
            filter_mode: FilterMode::Active,
            error_message: None,
            should_quit: false,
            action_tx,
        }
    }

    pub async fn send_action(&self, action: Action) -> Result<(), AppError> {
        self.action_tx
            .send(action)
            .await
            .map_err(|_| AppError::ChannelClosed)
    }

    pub fn select_previous(&mut self) {
        let len = self.todos.len();
        if len == 0 {
            return;
        }
        let current = self.list_state.selected().unwrap_or(0);
        let new_idx = if current == 0 { len - 1 } else { current - 1 };
        self.list_state.select(Some(new_idx));
        self.selected_id = self.todos.get(new_idx).map(|t| t.id.clone());
    }

    pub fn select_next(&mut self) {
        let len = self.todos.len();
        if len == 0 {
            return;
        }
        let current = self.list_state.selected().unwrap_or(0);
        let new_idx = if current >= len - 1 { 0 } else { current + 1 };
        self.list_state.select(Some(new_idx));
        self.selected_id = self.todos.get(new_idx).map(|t| t.id.clone());
    }
}
