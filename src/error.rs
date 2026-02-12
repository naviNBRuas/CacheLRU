use thiserror::Error;

#[derive(Error, Debug)]
pub enum CacheError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Invalid configuration: {0}")]
    ConfigError(String),

    #[error("Poisoned lock")]
    LockError,

    #[error("Key not found")]
    NotFound,
}

pub type Result<T> = std::result::Result<T, CacheError>;
