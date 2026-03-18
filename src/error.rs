use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Db(sea_orm::DbErr),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation: {0}")]
    Validation(String),

    #[error("Channel closed")]
    ChannelClosed,

    #[error("Initialization: {0}")]
    Init(String),
}

impl Clone for AppError {
    fn clone(&self) -> Self {
        match self {
            AppError::Db(e) => AppError::Init(e.to_string()),
            AppError::NotFound(s) => AppError::NotFound(s.clone()),
            AppError::Validation(s) => AppError::Validation(s.clone()),
            AppError::ChannelClosed => AppError::ChannelClosed,
            AppError::Init(s) => AppError::Init(s.clone()),
        }
    }
}
