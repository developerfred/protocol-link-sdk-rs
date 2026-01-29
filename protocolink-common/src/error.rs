use thiserror::Error;

#[derive(Debug, Error)]
pub enum CommonError {
    #[error("Invalid address format: {0}")]
    InvalidAddress(String),

    #[error("Invalid amount format: {0}")]
    InvalidAmount(String),

    #[error("Token not found: {0}")]
    TokenNotFound(String),

    #[error("Network not found: {0}")]
    NetworkNotFound(u64),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Deserialization error: {0}")]
    DeserializationError(String),
}

pub type CommonResult<T> = Result<T, CommonError>;
