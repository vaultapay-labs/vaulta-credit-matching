use thiserror::Error;

#[derive(Error, Debug)]
pub enum CreditError {
    #[error("Order not found: {0}")]
    OrderNotFound(String),

    #[error("Insufficient liquidity to fill order")]
    InsufficientLiquidity,

    #[error("Invalid parameters: {0}")]
    InvalidParameters(String),

    #[error("Math overflow occurred")]
    MathOverflow,

    #[error("System error: {0}")]
    SystemError(String),
}

pub type Result<T> = std::result::Result<T, CreditError>;
