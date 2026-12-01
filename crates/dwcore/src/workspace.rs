mod workspace_manifest;
use crate::{config, fs::is_dir_empty};
use std::path::{Path, PathBuf};
use tokio::fs::{create_dir, create_dir_all, read_dir, read_to_string, try_exists};

use thiserror::Error;
use workspace_manifest::*;

use crate::fs::write_atomic;

#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("Invalid workspace manifest file: {0}")]
    InvalidManifest(String),

    #[error("Failed to serialize manifest file: {0}")]
    ManifestSerializationError(#[from] toml::ser::Error),

    #[error("Workspace manifest is missing.")]
    NoManifest,

    #[error("Database file was not created by Darkwrite.")]
    UnknownDatabase,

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
}

/// Provides a dedicated interface for file operations within a workspace directory.
struct WorkspaceFs {
    root_dir: Box<Path>,
    data_dir: Box<Path>,
    manifest_path: Box<Path>,
}

pub struct Workspace {
    meta: WorkspaceInfo,
    fs: WorkspaceFs,
}

impl WorkspaceFs {
    fn new(dir: &str) -> WorkspaceFs {
        let path = Path::new(dir);
        let data_dir = path
            .join(config::WORKSPACE_DATA_DIRECTORY)
            .into_boxed_path();
        Self {
            manifest_path: data_dir
                .join(config::WORKSPACE_MANIFEST_FILENAME)
                .into_boxed_path(),
            data_dir: data_dir,
            root_dir: Box::from(path),
        }
    }

    pub fn root_dir(&self) -> &Path {
        &self.root_dir
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Reads the workspace information out of its manifest file.
    /// Returns a parsed `WorkspaceInfo` on success.
    /// ## Errors
    /// - WorkspaceError::InvalidManifest if the file is malformed, either by structure or encoding.
    /// - WorkspaceError::NoManifest if the file does not exist.
    /// - WorkspaceError::IOError for filesystem errors we otherwise don't recognize.
    /// - WorkspaceError::Access if we don't have the permissions to read that file.
    pub async fn read_manifest(&self) -> Result<WorkspaceInfo, WorkspaceError> {
        let text =
            read_to_string(&self.manifest_path)
                .await
                .map_err(|error| match error.kind() {
                    std::io::ErrorKind::InvalidData => {
                        WorkspaceError::InvalidManifest(error.to_string())
                    }
                    std::io::ErrorKind::NotFound => WorkspaceError::NoManifest,
                    std::io::ErrorKind::PermissionDenied => WorkspaceError::Access,
                    _ => WorkspaceError::IOError(error),
                })?;

        Ok(WorkspaceInfo::from_toml(&text)?)
    }

    /// Saves a workspace manifest.
    /// ## Errors
    /// `WorkspaceError::IO` or `WorkspaceError::WriteError` if the write fails.
    /// `WorkspaceError::ManifestSerializationError` if serialization fails.
    pub async fn save_manifest(&self, manifest: &WorkspaceInfo) -> Result<(), WorkspaceError> {
        write_atomic(
            self.manifest_path.to_path_buf(),
            manifest.to_toml()?.into_bytes(),
        )
        .await?;
        Ok(())
    }

    /// Checks whether the .darkwrite directory has files. Returns Result<true> if
    /// empty, Result<false> if not. If an IO error is hit, it's propagated.
    pub async fn is_data_dir_empty(&self) -> Result<bool, WorkspaceError> {
        Ok(is_dir_empty(self.data_dir()).await?)
    }
}

impl Workspace {
    pub fn name(&self) -> &String {
        &self.meta.name
    }

    /// Creates a workspace in the given directory. If the directory
    /// does not exist, it will be created recursively. Returns a `Workspace`
    /// upon success.
    ///
    /// # Errors
    /// - `WorkspaceError::NonEmptyDataDir` -> when the `.darkwrite` subdirectory
    /// has files. We reject workspace creation in such directories.
    /// - `WorkspaceError::IOError` -> unhandled IO errors.
    /// - `WorkspaceError::WriteError` -> if writing a file fails for whatever reason.
    pub async fn create(dir: &String) -> Result<Workspace, WorkspaceError> {
        let fs = WorkspaceFs::new(dir.as_str());

        // ensure the directory structure
        create_dir_all(fs.data_dir()).await?;

        // reject creation if there are files
        if !is_dir_empty(fs.data_dir()).await? {
            return Err(WorkspaceError::NonEmptyDataDir);
        }

        let meta = WorkspaceInfo::default();
        fs.save_manifest(&meta).await?;

        //TODO: Initialize an SQLite database here before returning.

        Ok(Workspace { fs: fs, meta: meta })
    }
}

#[cfg(test)]
mod tests {
    use std::fs::DirEntry;

    use super::*;

    fn get_test_workspace_path() -> String {
        let test_dir = String::from(
            std::env::temp_dir()
                .join(format!(
                    "dw-test-workspace-{}",
                    uuid::Uuid::new_v4().to_string()
                ))
                .to_str()
                .unwrap(),
        );

        if std::fs::exists(&test_dir).unwrap() {
            std::fs::remove_dir_all(&test_dir).unwrap();
        }
        test_dir
    }

    /// Remove the test workspace. The existing String
    /// instance is moved to prevent accidental re-use
    /// within the test scope.
    fn remove_test_workspace(test_dir: String) {
        std::fs::remove_dir_all(test_dir).unwrap();
    }

    /// happy path test for create
    #[tokio::test]
    pub async fn test_create() {
        let test_dir = get_test_workspace_path();
        let workspace_result = Workspace::create(&test_dir).await;
        assert!(workspace_result.is_ok());

        remove_test_workspace(test_dir);
    }

    /// should reject workspace creation when a nonempty data dir is present
    #[tokio::test]
    pub async fn test_create_nonempty_data_dir() {
        let test_dir = get_test_workspace_path();
        let fs = WorkspaceFs::new(&test_dir);

        create_dir_all(fs.data_dir()).await.unwrap();

        // toss some nonsense file in there
        write_atomic(
            fs.data_dir().join("this should not be here.txt"),
            "foo".into(),
        )
        .await
        .unwrap();

        let result = Workspace::create(&test_dir).await;
        match result {
            Ok(_) => assert!(false),
            Err(err) => assert!(matches!(err, WorkspaceError::NonEmptyDataDir)),
        }

        // the directory should also stay untouched
        let files: Vec<DirEntry> = fs
            .data_dir()
            .read_dir()
            .unwrap()
            .map(|x| x.unwrap())
            .collect();

        assert_eq!(files.len(), 1);
        assert_eq!(files[0].file_name(), "this should not be here.txt");
        remove_test_workspace(test_dir);
    }

    /// should reject workspace creation when the data path is a regular file
    #[tokio::test]
    pub async fn test_create_data_dir_is_file() {
        let test_dir = get_test_workspace_path();
        let fs = WorkspaceFs::new(&test_dir);

        create_dir_all(fs.root_dir()).await.unwrap();
        std::fs::write(fs.data_dir(), "foo").unwrap();

        let result = Workspace::create(&test_dir).await;
        match result {
            Ok(_) => assert!(false),
            Err(err) => assert!(matches!(err, WorkspaceError::IOError(_))),
        }

        assert!(fs.data_dir().is_file());
        assert_eq!(read_to_string(fs.data_dir()).await.unwrap(), "foo");

        remove_test_workspace(test_dir);
    }

    #[tokio::test]
    pub async fn test_read_manifest() {
        let test_dir = get_test_workspace_path();
        let fs = WorkspaceFs::new(&test_dir);
        std::fs::create_dir_all(fs.data_dir()).unwrap();
        std::fs::write(
            &fs.manifest_path,
            WorkspaceInfo {
                name: "Some workspace".into(),
                version: WorkspaceInfo::current_version(),
            }
            .to_toml()
            .unwrap()
            .as_bytes(),
        )
        .unwrap();

        let read = fs.read_manifest().await.unwrap();
        assert_eq!(read.name.as_str(), "Some workspace");
        assert_eq!(read.version, WorkspaceInfo::current_version());
        remove_test_workspace(test_dir);
    }

    #[tokio::test]
    pub async fn test_save_manifest() {
        let test_dir = get_test_workspace_path();
        let workspace = Workspace::create(&test_dir).await.unwrap();
        let manifest = WorkspaceInfo {
            name: String::from("Renamed workspace"),
            version: WorkspaceInfo::current_version(),
        };
        let result = workspace.fs.save_manifest(&manifest).await;

        assert!(result.is_ok());

        // read the file back to verify
        let saved = read_to_string(&workspace.fs.manifest_path)
            .await
            .map(|text| WorkspaceInfo::from_toml(&text).unwrap())
            .unwrap();

        assert_eq!(saved.name, String::from("Renamed workspace"));
        assert_eq!(saved.version, WorkspaceInfo::current_version());
        remove_test_workspace(test_dir);
    }
}
