use sea_orm::DatabaseConnection;
use crate::error::AppError;

pub async fn connect(db_url: &str) -> Result<DatabaseConnection, AppError> {
    sea_orm::Database::connect(db_url)
        .await
        .map_err(AppError::Db)
}
