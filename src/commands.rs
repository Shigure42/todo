use super::entity::todo_item::Model as TodoModel;
use super::error::AppError;
use super::service::TodoService;

pub async fn list_todos(service: &TodoService) -> Result<Vec<TodoModel>, AppError> {
    service.list_active().await
}

pub async fn get_todo(service: &TodoService, id: &str) -> Result<TodoModel, AppError> {
    service.get_todo(id).await
}

pub async fn create_todo(service: &TodoService, title: &str) -> Result<(), AppError> {
    service.create_todo(title).await?;
    Ok(())
}

pub async fn toggle_todo(service: &TodoService, id: &str) -> Result<(), AppError> {
    service.toggle_todo(id).await?;
    Ok(())
}

pub async fn delete_todo(service: &TodoService, id: &str) -> Result<(), AppError> {
    service.delete_todo(id).await?;
    Ok(())
}

pub async fn save_note(service: &TodoService, id: &str, note: &str) -> Result<(), AppError> {
    service.update_note(id, note).await?;
    Ok(())
}

pub async fn set_priority(service: &TodoService, id: &str, priority: &str) -> Result<(), AppError> {
    service.set_priority(id, priority).await?;
    Ok(())
}
