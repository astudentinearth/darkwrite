use std::{
    io::Write,
    path::{Path, PathBuf},
};
use thiserror::Error;

use atomic_write_file::AtomicWriteFile;

#[derive(Error, Debug)]
pub enum WriteError {
    #[error("Atomic file write failed: {0}")]
    IO(#[from] std::io::Error),

    #[error("Atomic file write task failed: {0}")]
    Task(#[from] tokio::task::JoinError),
}

pub async fn write_atomic(path: PathBuf, data: Vec<u8>) -> Result<(), WriteError> {
    tokio::task::spawn_blocking(move || {
        let mut file = AtomicWriteFile::open(path)?;
        file.write_all(&data)?;
        file.commit()
    })
    .await??;
    Ok(())
}

pub async fn is_dir_empty(path: &Path) -> Result<bool, std::io::Error> {
    Ok(tokio::fs::read_dir(path)
        .await?
        .next_entry()
        .await?
        .is_none())
}
