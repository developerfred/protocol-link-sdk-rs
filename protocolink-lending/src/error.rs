use thiserror::Error;

#[derive(Debug, Error)]
pub enum LendingError {
    #[error("Protocol not supported: {0}")]
    ProtocolNotSupported(String),

    #[error("Token not supported: {0}")]
    TokenNotSupported(String),

    #[error("Action not supported: {0}")]
    ActionNotSupported(String),

    #[error("Insufficient collateral: {0}")]
    InsufficientCollateral(String),

    #[error("Health factor too low: {0}")]
    HealthFactorTooLow(f64),

    #[error("Liquidation threshold reached: {0}")]
    LiquidationThresholdReached(f64),

    #[error("Invalid amount: {0}")]
    InvalidAmount(String),

    #[error("API error: {0}")]
    ApiError(String),

    #[error("Contract error: {0}")]
    ContractError(String),
}

pub type LendingResult<T> = Result<T, LendingError>;
