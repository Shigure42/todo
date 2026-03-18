use sea_orm::DatabaseConnection;
use crate::error::AppError;

pub async fn run_migrations(conn: &DatabaseConnection) -> Result<(), AppError> {
    use sea_orm_migration::MigratorTrait;
    <todo_migration::Migrator as MigratorTrait>::up(conn, None)
        .await
        .map_err(|e| AppError::Init(e.to_string()))?;
    Ok(())
}
