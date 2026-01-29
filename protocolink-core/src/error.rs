use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProtocolinkError {
    #[error("Network not supported: {0}")]
    UnsupportedNetwork(u64),

    #[error("Token not supported: {0}")]
    UnsupportedToken(String),

    #[error("Invalid amount: {0}")]
    InvalidAmount(String),

    #[error("Insufficient balance: {0}")]
    InsufficientBalance(String),

    #[error("Invalid address: {0}")]
    InvalidAddress(String),

    #[error("API error: {0}")]
    ApiError(String),

    #[error("Contract error: {0}")]
    ContractError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Configuration error: {0}")]
    ConfigurationError(String),
}

pub type ProtocolinkResult<T> = Result<T, ProtocolinkError>;
