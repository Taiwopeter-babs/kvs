use std::io;
use thiserror::Error;

/// Error variants for the store
#[derive(Error, Debug)]
pub enum KvsError {
    /// IO Error
    #[error("{}", .0)]
    Io(io::Error),

    /// Serialization or Deserialization error
    #[error("{}", .0)]
    Serde(serde_json::Error),

    /// For missing keys
    #[error("Key not found")]
    KeyNotFound,

    /// An invalid command
    #[error("Unexpected command type")]
    UnexpectedCommandType,

    /// For errors that may not be capture in previous variants
    #[error("{}", .0)]
    StoreError(String),
}

impl From<io::Error> for KvsError {
    fn from(error: io::Error) -> KvsError {
        KvsError::Io(error)
    }
}

impl From<serde_json::Error> for KvsError {
    fn from(error: serde_json::Error) -> KvsError {
        KvsError::Serde(error)
    }
}

/// Store result.
///
/// Built from [`Result`]
pub type Result<T> = std::result::Result<T, KvsError>;
