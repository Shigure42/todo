pub use sea_orm_migration::prelude::*;

mod m20260318_000001_create_todo_items;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20260318_000001_create_todo_items::Migration)]
    }
}
