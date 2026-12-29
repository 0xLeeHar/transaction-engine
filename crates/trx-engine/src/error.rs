use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("{0}")]
    Other(String),
    #[error("The money value had an unexpected precision of {1} for currency {0}")]
    PrecisionError(String, u32),
}
