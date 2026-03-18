use chrono::Utc;
use crate::entity::todo_item::Model as TodoModel;
use crate::error::AppError;
use crate::repository::TodoRepository;

pub struct TodoService {
    repo: TodoRepository,
}

impl TodoService {
    pub fn new(repo: TodoRepository) -> Self {
        Self { repo }
    }

    pub async fn list_active(&self) -> Result<Vec<TodoModel>, AppError> {
        let todos = self.repo.find_active().await?;
        let thirty_days_ago = Utc::now() - chrono::Duration::days(30);
        
        Ok(todos.into_iter().filter(|t| {
            t.status == "pending" || 
            t.completed_at.is_some_and(|c| c >= thirty_days_ago)
        }).collect())
    }

    pub async fn get_todo(&self, id: &str) -> Result<TodoModel, AppError> {
        self.repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(id.to_string()))
    }

    pub async fn create_todo(&self, title: &str) -> Result<TodoModel, AppError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(AppError::Validation("Title cannot be empty".into()));
        }
        self.repo.create(title).await
    }

    pub async fn toggle_todo(&self, id: &str) -> Result<TodoModel, AppError> {
        self.repo.toggle_status(id).await
    }

    pub async fn update_note(&self, id: &str, note: &str) -> Result<TodoModel, AppError> {
        self.repo.update_note(id, note).await
    }

    pub async fn set_priority(&self, id: &str, priority: &str) -> Result<TodoModel, AppError> {
        self.repo.set_priority(id, priority).await
    }

    pub async fn delete_todo(&self, id: &str) -> Result<(), AppError> {
        self.repo.soft_delete(id).await
    }
}
