//! Error types for the signed component.

/// Errors in PDF signing/filling operations.
#[derive(Debug, thiserror::Error)]
pub enum SignedError {
    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// PDF parse error.
    #[error("pdf error: {0}")]
    Pdf(String),

    /// Field placement out of page bounds.
    #[error("field out of bounds: {0}")]
    OutOfBounds(String),

    /// Invalid field kind/value.
    #[error("invalid field: {0}")]
    InvalidField(String),
}
