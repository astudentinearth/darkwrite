#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("Invalid workspace manifest file: {0}")]
    InvalidManifest(String),
    #[error("Workspace manifest is missing.")]
    NoManifest,
    #[error("Database file was not created by Darkwrite.")]
    UnknownDatabase,
    #[error("Workspace belongs to a newer version of Darkwrite.")]
    Downgrade,
    #[error("Cannot access workspace directory.")]
    Access,
}

mod workspace_manifest;
use thiserror::Error;
use workspace_manifest::*;
