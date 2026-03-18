use crate::error::AppError;

#[derive(Debug, Clone)]
pub enum Effect {
    TodosList(Vec<crate::entity::todo_item::Model>),
    TodoDetail(crate::entity::todo_item::Model),
    TodoCreated(()),
    TodoUpdated(()),
    TodoDeleted,
    Error(AppError),
    Done,
}
