use std::{error::Error, sync::Arc};

use darkwrite_core::workspace::{Workspace, WorkspaceError};
use napi::{Either, Result};
use napi_derive::napi;

/// Represents a status code public consumers can branch on.
/// Each error type returned from our core must be mapped
/// into one of these.
///
/// ## Notes
/// Variants like `DwIoError` and `DwDatabaseError` can be
/// used as catch-alls when a better alternative is not present.
///
/// for errors we can't match on, use `DwGenericFailure` and
/// preserve the original error message.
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

/// Represents the generalized error format for public
/// Darkwrite APIs.
///
/// ---
///
/// **Keep this in sync with the `DwError` type in
/// `@darkwrite/common/result.ts` for the best
/// experience, and to keep TypeScript happy.**
#[napi(object, js_name = "NDwError")]
pub struct DwError {
    pub message: String,
    pub cause: Option<String>,
    pub code: DwErrorCode,
}

/// Automatically generate `DwError` conversion for errors
/// that implement `Into<DwErrorCode>.
macro_rules! into_dw_error {
    ($ty:ty) => {
        impl From<$ty> for DwError {
            fn from(value: $ty) -> Self {
                Self {
                    message: value.to_string(),
                    code: (&value).into(),
                    cause: value.source().map(|e| e.to_string()),
                }
            }
        }
    };
}

into_dw_error!(WorkspaceError);

/// Our public error interface. Can only be sent from Rust.
///
/// PS: It has a very similar shape to SerializedResult<T, E>
/// from the IPC story.
#[napi(object, object_from_js = false)]
pub struct NativeErr {
    // TS sees this as `{ isOk: false, error: DwError }`
    #[napi(ts_type = "false")]
    pub is_ok: bool,
    pub error: DwError,
}

/// Wrap return results for N-API functions with this for automatic conersion.
fn into_native<T, E, O>(result: std::result::Result<T, E>) -> Either<O, NativeErr>
where
    O: From<T>,
    E: Into<DwError>,
{
    match result {
        Ok(value) => Either::A(value.into()),
        Err(error) => Either::B(NativeErr {
            is_ok: false,
            error: error.into(),
        }),
    }
}

/// Generate a concrete `Ok` variant for pairing with `NativeErr`. The
/// `value` field exists on each generated struct, which means we can
/// take advantage of TypeScript's structural typing.
///
/// ## Why
/// N-API is allergic to generics, so we need to define the success type
/// separately.
macro_rules! define_ok {
    ($name:ident, $t:ty) => {
        #[napi(object, object_from_js = false)]
        pub struct $name {
            // TS sees this as `{ isOk: true, value: T }`
            #[napi(ts_type = "true")]
            pub is_ok: bool,
            pub value: $t,
        }

        impl From<$t> for $name {
            fn from(value: $t) -> Self {
                Self { is_ok: true, value }
            }
        }
    };
}

#[napi]
pub struct NWorkspace(Arc<Workspace>);

define_ok!(WorkspaceOk, NWorkspace);

#[napi]
impl NWorkspace {
    fn new(workspace: Workspace) -> Self {
        Self(Arc::new(workspace))
    }

    /// Open `path` as a workspace.
    /// TODO: document the rest of the contract, sun is about to come up lol
    #[napi]
    pub async fn open(path: String) -> Either<WorkspaceOk, NativeErr> {
        into_native(Workspace::open(&path).await.map(NWorkspace::new))
    }
}
