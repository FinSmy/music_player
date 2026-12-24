#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("connection error: {0}")]
    Connection(String),

    #[error("protocol error: {0}")]
    Protocol(String),

    #[error("remote service error: {0}")]
    Remote(String),

    #[error("operation is not supported: {0}")]
    Unsupported(&'static str),

    #[error("internal error: {0}")]
    Internal(String),

    #[error("Operation failed: {0}")]
    OperationFailed(String),
}
