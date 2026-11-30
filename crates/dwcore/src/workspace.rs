mod workspace_manifest;
use std::path::{Path, PathBuf};
use tokio::fs::{create_dir, read, remove_dir_all, try_exists};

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
}

const DW_DATA_DIR: &'static str = ".darkwrite";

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
        let data_dir = path.join(DW_DATA_DIR).into_boxed_path();
        Self {
            manifest_path: data_dir.join("workspace.toml").into_boxed_path(),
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
}

impl Workspace {
    pub fn name(&self) -> &String {
        &self.meta.name
    }

    pub async fn create(dir: &String) -> Result<Workspace, WorkspaceError> {
        let fs = WorkspaceFs::new(dir.as_str());

        if !try_exists(fs.root_dir()).await? {
            create_dir(fs.root_dir()).await?;
        }

        if !try_exists(fs.data_dir()).await? {
            create_dir(fs.data_dir()).await?;
        }

        if !try_exists(&fs.manifest_path).await? {
            write_atomic(
                fs.manifest_path.to_path_buf(),
                WorkspaceInfo::default().to_string()?.into_bytes(),
            )
            .await?
        }

        let meta = WorkspaceInfo::from_str(&String::from_utf8_lossy(
            &read(fs.manifest_path.to_path_buf()).await?,
        ))?;

        Ok(Workspace {
            fs: WorkspaceFs::new(dir.as_str()),
            meta: meta,
        })
    }

    //pub async fn check(dir: String) -> Result<(), WorkspaceError> {}

    //pub async fn open(dir: String) -> Result<Workspace, WorkspaceError> {}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    pub async fn test_create() {
        let test_dir = String::from(
            std::env::temp_dir()
                .join(".dw-test-workspace")
                .to_str()
                .unwrap(),
        );
        let _ = remove_dir_all(&test_dir).await;
        let workspace_result = Workspace::create(&test_dir).await;
        assert!(workspace_result.is_ok());
        remove_dir_all(&test_dir).await.unwrap();
    }
}
