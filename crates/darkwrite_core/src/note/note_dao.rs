use diesel::{
    Connection, ExpressionMethods, HasQuery, QueryDsl, SelectableHelper, SqliteConnection,
    SqliteExpressionMethods,
};

use super::*;
use crate::db::DbError;
use crate::{db::DbResult, note::DwNote};

pub struct NoteDAO<'a> {
    pub conn: &'a mut SqliteConnection,
}

use crate::schema::{
    note::dsl as note, note::table as note_table, note_content::dsl as note_content,
    note_content::table as note_content_table,
};

use diesel::query_dsl::RunQueryDsl;

/// Pairs a T with a String identifier.
pub struct PatchItem<T>(pub String, pub T);

impl NoteDAO<'_> {
    /// Inserts a note and its corresponding content row to the database.
    pub fn create(
        &mut self,
        note: &DwNote,
        content: &NoteContentRow,
    ) -> DbResult<DwNoteWithContent> {
        self.conn.transaction(|tx| {
            Ok(DwNoteWithContent(
                diesel::insert_into(note_table)
                    .values(note)
                    .returning(DwNote::as_returning())
                    .get_result(tx)?,
                diesel::insert_into(note_content_table)
                    .values(content)
                    .returning(NoteContentRow::as_returning())
                    .get_result(tx)?,
            ))
        })
    }

    /// Updates a note. **The patch must not be empty/default.**
    pub fn update(&mut self, id: &str, patch: &DwNotePatch) -> DbResult<DwNote> {
        Ok(diesel::update(note_table.find(id))
            .set(patch)
            .returning(DwNote::as_returning())
            .get_result(self.conn)?)
    }

    /// Updates many notes within a transaction (either all of them are updated,
    /// or none of them.) **Neither patch should be empty/default.**
    pub fn update_all(&mut self, items: &[PatchItem<DwNotePatch>]) -> DbResult<Vec<DwNote>> {
        let mut list: Vec<DwNote> = vec![];
        self.conn.transaction(|tx| -> Result<(), DbError> {
            let mut dao = NoteDAO { conn: tx };
            for item in items.iter() {
                list.push(dao.update(&item.0, &item.1)?);
            }
            Ok(())
        })?;
        Ok(list)
    }

    pub fn find_all(&mut self) -> DbResult<Vec<DwNote>> {
        Ok(DwNote::query().load(self.conn)?)
    }

    /// Get direct children of a note, without deterministic order.
    pub fn find_children(&mut self, parent_id: &Option<String>) -> DbResult<Vec<DwNote>> {
        Ok(DwNote::query()
            .filter(note::parent_id.is(parent_id))
            .load(self.conn)?)
    }
}

macro_rules! note_dao {
    ($db:expr) => {
        NoteDAO { conn: $db }
    };
}

pub(crate) use note_dao;

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use napi::sys::napi_threadsafe_function_call_mode;

    use super::*;
    use crate::{
        db::{DwSqliteDb, create_test_database, inject_test_db},
        note::{
            DwNote, DwNotePatch, NoteContentRow, NoteType,
            note_dao::{NoteDAO, PatchItem},
        },
        sql::JsonType,
        test::TestResult,
    };
    #[test]
    fn test_create() -> TestResult {
        let mut dao = inject_test_db!(NoteDAO);

        let note = test_note!("Test note");
        dbg!(&note);

        let result = dao.create(&note.0, &note.1)?;
        assert_eq!(result.0, note.0);
        assert_eq!(result.1, note.1);
        Ok(())
    }

    #[test]
    fn test_update() -> TestResult {
        let mut dao = inject_test_db!(NoteDAO);
        let note = DwNote::new("Test note", NoteType::Document, None);
        let json = serde_json::json!({"type": "doc"});
        let _content = JsonType(crate::note::NoteContent::Document(json));
        let content = NoteContentRow {
            note_id: note.id.clone(),
            content: _content,
        };

        dao.create(&note, &content)?;

        let patch = note.rename("My new note");
        let patched_note = note.clone().patch(&patch).to_owned();

        let result = dao.update(&note.id, &patch)?;
        assert_eq!(result, patched_note);

        Ok(())
    }

    #[test]
    fn test_update_all() -> TestResult {
        let mut dao = inject_test_db!(NoteDAO);
        let notes = vec![
            DwNote::new("note 1", NoteType::Document, None),
            DwNote::new("note 2", NoteType::Document, None),
            DwNote::new("note 3", NoteType::Document, None),
        ]
        .iter()
        .map(|n| (n.id.clone(), n.clone()))
        .collect::<HashMap<String, DwNote>>();

        let rows = notes
            .iter()
            .map(|n| {
                DwNoteWithContent(
                    n.1.clone(),
                    NoteContentRow {
                        note_id: n.1.id.clone(),
                        content: NoteContent::default().into(),
                    },
                )
            })
            .collect::<Vec<_>>();

        rows.iter().for_each(|row| {
            dao.create(&row.0, &row.1).expect("Save rows");
        });

        let patches = notes
            .iter()
            .map(|n| {
                (
                    n.0.clone(),
                    PatchItem::<DwNotePatch>(
                        n.0.clone(),
                        n.1.rename(&format!("{} renamed", n.1.title)),
                    ),
                )
            })
            .collect::<HashMap<String, PatchItem<DwNotePatch>>>();

        let patched_notes = notes
            .iter()
            .map(|n| {
                n.1.clone()
                    .patch(&patches.get(n.0).expect("Patch we just created").1)
                    .to_owned()
            })
            .collect::<Vec<_>>();

        let items: Vec<_> = patches.into_values().collect();
        let result = dao.update_all(&items)?;
        assert!(result.iter().all(|n| patched_notes.contains(n)));
        assert_eq!(result.len(), 3);

        Ok(())
    }

    #[test]
    fn test_find_all() -> TestResult {
        let mut dao = inject_test_db!(NoteDAO);

        let notes = vec![
            test_note!("1"),
            test_note!("2"),
            test_note!("3"),
            test_note!("4"),
            test_note!("5"),
        ];

        notes.iter().for_each(|n| {
            dao.create(&n.0, &n.1).expect("Saving notes must succeed");
        });

        let result = dao.find_all()?;
        let _notes: Vec<_> = notes.iter().map(|n| n.0.to_owned()).collect();

        assert!(result.iter().all(|n| _notes.contains(n)));
        assert_eq!(result.len(), _notes.len());

        Ok(())
    }
}
