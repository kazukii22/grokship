use thiserror::Error;

#[derive(Debug, Error)]
pub enum GrokshipError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("git error: {0}")]
    Git(String),

    #[error("security error: {0}")]
    Security(String),

    #[error("api error: {0}")]
    Api(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, GrokshipError>;
