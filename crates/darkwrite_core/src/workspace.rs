mod workspace_error;
mod workspace_fs;
mod workspace_manifest;

use std::sync::Arc;

use tokio::sync::Mutex;
pub use workspace_error::*;
pub use workspace_fs::*;
pub use workspace_manifest::*;

use crate::{db::DwSqliteDb, fs::write_atomic};

#[cfg(test)]
mod test_util;

pub struct Workspace {
    meta: WorkspaceInfo,
    fs: WorkspaceFs,
    db: Arc<Mutex<DwSqliteDb>>,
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
    /// - `WorkspaceError::DbError` -> in case of database errors.
    pub async fn create(dir: &String) -> Result<Workspace, WorkspaceError> {
        let fs = WorkspaceFs::new(dir.as_str());

        // ensure the directory structure
        fs.create_default_directories().await?;

        // reject creation if there are files
        if !fs.is_data_dir_empty().await? {
            return Err(WorkspaceError::NonEmptyDataDir);
        }

        let meta = WorkspaceInfo::default();
        fs.save_manifest(&meta).await?;

        let mut db = DwSqliteDb::connect(&fs.db_path().to_string_lossy())?;
        db.migrate()?;

        Ok(Workspace {
            fs: fs,
            meta: meta,
            db: Arc::new(Mutex::new(db)),
        })
    }

    pub async fn open(dir: &String) -> Result<Workspace, WorkspaceError> {
        let fs = WorkspaceFs::new(&dir);

        if fs.is_data_dir_empty().await? {
            return Workspace::create(dir).await;
        }

        let meta = fs.read_manifest().await?;

        // prevent workspace downgrade
        if meta.version < WorkspaceInfo::current_version() {
            return Err(WorkspaceError::Downgrade);
        }

        let mut db = DwSqliteDb::connect(&fs.db_path().to_string_lossy())?;
        db.migrate()?;

        Ok(Workspace {
            fs: fs,
            meta: meta,
            db: Arc::new(Mutex::new(db)),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::fs::DirEntry;

    use tokio::fs::{create_dir_all, read_to_string};

    use super::*;
    use test_util::*;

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
    pub async fn test_open() {
        let dir = get_test_workspace_path();
        let fs = WorkspaceFs::new(&dir);
        let ws_name = "Test workspace";

        create_dir_all(fs.data_dir()).await.unwrap();
        std::fs::write(
            fs.manifest_path(),
            WorkspaceInfo {
                name: ws_name.into(),
                version: WorkspaceInfo::current_version(),
            }
            .to_toml()
            .unwrap()
            .as_bytes(),
        )
        .unwrap();

        let result = Workspace::open(&dir).await.unwrap();
        assert_eq!(result.meta.name, ws_name);
        assert_eq!(result.meta.version, WorkspaceInfo::current_version());

        remove_test_workspace(dir);
    }
}
