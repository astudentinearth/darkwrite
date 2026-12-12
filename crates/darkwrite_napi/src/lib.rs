use std::sync::Arc;

use darkwrite_core::workspace::{Workspace, WorkspaceError};
use napi::Result;
use napi_derive::napi;

#[napi(string_enum = "UPPER_SNAKE")]
pub enum DwErrorCode {
    DwInvalidWorkspaceManifest,
    DwManifestSerialization,
    DwMissingWorkspaceManifest,
    DwWorkspaceDowngrade,
    DwCannotAccessWorkspace,
    DwIoError,
    DwWorkspaceWriteError,
    DwNonemptyWorkspaceDataDir,
    DwDatabaseError,
    DwGenericFailure,
}

impl From<&WorkspaceError> for DwErrorCode {
    fn from(error: &WorkspaceError) -> Self {
        match error {
            WorkspaceError::InvalidManifest(_) => Self::DwInvalidWorkspaceManifest,
            WorkspaceError::ManifestSerializationError(_) => Self::DwManifestSerialization,
            WorkspaceError::NoManifest => Self::DwMissingWorkspaceManifest,
            WorkspaceError::Downgrade => Self::DwWorkspaceDowngrade,
            WorkspaceError::Access => Self::DwCannotAccessWorkspace,
            WorkspaceError::IOError(_) => Self::DwIoError,
            WorkspaceError::WriteError(_) => Self::DwWorkspaceWriteError,
            WorkspaceError::NonEmptyDataDir => Self::DwNonemptyWorkspaceDataDir,
            WorkspaceError::DbError(_) => Self::DwDatabaseError,
        }
    }
}

#[napi]
pub struct NWorkspace(Arc<Workspace>);

#[napi]
impl NWorkspace {
    /*#[napi]
    pub async fn open(path: String) -> Result<NWorkspace> {
        Workspace::open(&path)
            .await
            .map(|workspace| NWorkspace)
            .map_err(into_napi_error)
    }*/
}
