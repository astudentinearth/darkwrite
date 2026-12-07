use diesel::{
    Connection, ExpressionMethods, HasQuery, QueryDsl, SelectableHelper, SqliteConnection,
    SqliteExpressionMethods,
};

use crate::db::DbError;
use crate::note::{DwNotePatch, NoteContent, NoteContentRow};
use crate::{db::DbResult, note::DwNote};

pub struct NoteDAO<'a> {
    conn: &'a mut SqliteConnection,
}

use crate::schema::{
    note::dsl as note, note::table as note_table, note_content::dsl as note_content,
    note_content::table as note_content_table,
};

use diesel::query_dsl::RunQueryDsl;

pub struct DwNoteWithContent(DwNote, NoteContentRow);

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

#[cfg(test)]
mod tests {
    use crate::{
        db::{DwSqliteDb, create_test_database},
        note::{DwNote, DwNotePatch, NoteContentRow, NoteType, note_dao::NoteDAO},
        sql::JsonType,
        test::TestResult,
    };

    #[test]
    fn test_create() -> TestResult {
        let mut db = create_test_database();
        let mut dao = NoteDAO { conn: &mut db.conn };

        let note = DwNote::new("Test note", NoteType::Document, None);
        let json = serde_json::json!({"type": "doc"});
        let _content = JsonType(crate::note::NoteContent::Document(json));
        let content = NoteContentRow {
            note_id: note.id.clone(),
            content: _content,
        };

        let result = dao.create(&note, &content)?;
        assert_eq!(result.0, note);
        assert_eq!(result.1, content);
        Ok(())
    }

    #[test]
    fn test_update() -> TestResult {
        let mut db = create_test_database();
        let mut dao = NoteDAO { conn: &mut db.conn };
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
}
