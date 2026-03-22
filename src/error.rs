use std::io;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum OrbitError {
    #[error("Configuration error: {0}")]
    ConfigError(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Task '{name}' failed to start: {source}")]
    StartError { name: String, source: io::Error },

    #[error("Task '{name}' failed with exit code: {code}")]
    ExecutionError { name: String, code: i32 },

    #[error("Task with name '{0}' not found")]
    NotFoundError(String),
}
