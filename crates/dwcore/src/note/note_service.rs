use std::sync::Arc;

use tokio::sync::Mutex;

use crate::{
    db::DwSqliteDb,
    note::note_dao::{NoteDAO, note_dao},
};

use super::*;

#[derive(Debug)]
pub struct NoteService {
    db: Arc<Mutex<DwSqliteDb>>,
}

impl NoteService {
    pub fn new(db: Arc<Mutex<DwSqliteDb>>) -> Self {
        Self { db }
    }

    pub async fn create_document(
        &self,
        title: &str,
        parent_id: Option<String>,
    ) -> Result<DwNote, NoteError> {
        let note = DwNote::new("", NoteType::Document, parent_id);

        let mut db = self.db.lock().await;
        Ok(note_dao!(&mut db.conn)
            .create(
                &note,
                &NoteContentRow {
                    note_id: note.id.clone(),
                    content: NoteContent::default().into(),
                },
            )?
            .0)
    }
}
