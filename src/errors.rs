use std::io;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Platform error: {0}")]
    PlatformError(String),
}

impl AppError {
    pub fn last_os_error(context: &str) -> Self {
        AppError::PlatformError(format!("{}: {}", context, io::Error::last_os_error()))
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
