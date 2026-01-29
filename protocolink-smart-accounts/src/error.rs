use thiserror::Error;

#[derive(Debug, Error)]
pub enum SmartAccountError {
    #[error("Invalid address: {0}")]
    InvalidAddress(String),

    #[error("Invalid signature: {0}")]
    InvalidSignature(String),

    #[error("Insufficient signatures: {0}")]
    InsufficientSignatures(u64),

    #[error("Invalid nonce: expected {expected}, got {got}")]
    InvalidNonce { expected: u64, got: u64 },

    #[error("Permission denied: {module}::{permission}")]
    PermissionDenied { module: String, permission: String },

    #[error("Module not found: {0}")]
    ModuleNotFound(String),

    #[error("Guardian not found: {0}")]
    GuardianNotFound(String),

    #[error("Transaction failed: {0}")]
    TransactionFailed(String),

    #[error("Deployment failed: {0}")]
    DeploymentFailed(String),

    #[error("Configuration error: {0}")]
    ConfigurationError(String),
}

pub type SmartAccountResult<T> = Result<T, SmartAccountError>;
