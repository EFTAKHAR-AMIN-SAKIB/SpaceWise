use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// The scan id is unknown (expired, replaced by a newer scan, or the app restarted).
    #[error("This scan result has expired. Please run a new scan.")]
    ScanNotFound(String),

    #[error("Item not found: {0}")]
    ItemNotFound(u64),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl AppError {
    /// Maps a background worker join failure (panic or cancellation) into an `AppError`.
    pub fn from_join<E: std::fmt::Display>(err: E) -> Self {
        AppError::Internal(format!("Background task failed: {err}"))
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
