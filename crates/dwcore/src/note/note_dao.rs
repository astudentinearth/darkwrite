use diesel::{Connection, SelectableHelper, SqliteConnection};

use crate::note::{NoteContent, NoteContentRow};
use crate::{db::DbResult, note::DwNote};

pub struct NoteDAO<'a> {
    conn: &'a mut SqliteConnection,
}

use crate::schema::{
    note::dsl as note, note::table as note_table, note_content::dsl as note_content,
    note_content::table as note_content_table,
};

use diesel::query_dsl::RunQueryDsl;

pub struct NoteWithContent(DwNote, NoteContentRow);

impl NoteDAO<'_> {
    pub fn create(&mut self, note: &DwNote, content: &NoteContentRow) -> DbResult<NoteWithContent> {
        self.conn.transaction(|tx| {
            Ok(NoteWithContent(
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
}

#[cfg(test)]
mod tests {}
