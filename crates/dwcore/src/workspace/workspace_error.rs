use thiserror::Error;

use crate::db::DbError;

#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("Invalid workspace manifest file: {0}")]
    InvalidManifest(String),

    #[error("Failed to serialize manifest file: {0}")]
    ManifestSerializationError(#[from] toml::ser::Error),

    #[error("Workspace manifest is missing.")]
    NoManifest,

    #[error("Workspace belongs to a newer version of Darkwrite.")]
    Downgrade,

    #[error("Cannot access workspace directory.")]
    Access,

    #[error("IO error: {0}")]
    IOError(#[from] std::io::Error),

    #[error("Write error: {0}")]
    WriteError(#[from] crate::fs::WriteError),

    #[error("Cannot initialize workspace in nonempty .darkwrite")]
    NonEmptyDataDir,

    #[error("Database error {0}")]
    DbError(#[from] DbError),
}
