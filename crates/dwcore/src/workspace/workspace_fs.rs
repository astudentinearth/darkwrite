use super::*;
use crate::{config, fs::is_dir_empty};
use std::path::Path;
use tokio::fs::{create_dir_all, read_to_string};

/// Provides a dedicated interface for file operations within a workspace directory.
pub struct WorkspaceFs {
    root_dir: Box<Path>,
    data_dir: Box<Path>,
    manifest_path: Box<Path>,
}

impl WorkspaceFs {
    pub fn new(dir: &str) -> WorkspaceFs {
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

    pub fn manifest_path(&self) -> &Path {
        &self.manifest_path
    }

    /// Reads the workspace information out of its manifest file.
    /// Returns a parsed `WorkspaceInfo` on success.
    /// ## Errors
    /// - `WorkspaceError::InvalidManifest` if the file is malformed, either by structure or encoding.
    /// - `WorkspaceError::NoManifest` if the file does not exist.
    /// - `WorkspaceError::IOError` for filesystem errors we otherwise don't recognize.
    /// - `WorkspaceError::Access` if we don't have the permissions to read that file.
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

    pub async fn create_default_directories(&self) -> Result<(), std::io::Error> {
        create_dir_all(self.data_dir()).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_util::*;

    #[tokio::test]
    pub async fn test_read_manifest() {
        let test_dir = get_test_workspace_path();
        let fs = WorkspaceFs::new(&test_dir);
        std::fs::create_dir_all(fs.data_dir()).unwrap();
        std::fs::write(
            &fs.manifest_path(),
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
        let saved = read_to_string(workspace.fs.manifest_path())
            .await
            .map(|text| WorkspaceInfo::from_toml(&text).unwrap())
            .unwrap();

        assert_eq!(saved.name, String::from("Renamed workspace"));
        assert_eq!(saved.version, WorkspaceInfo::current_version());
        remove_test_workspace(test_dir);
    }
}
