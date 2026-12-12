mod note_dao;
mod note_service;

use diesel::prelude::Insertable;
use diesel::query_builder::AsChangeset;
use diesel::{FromSqlRow, HasQuery};
use napi_derive::napi;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::db::DbError;
use crate::rank::Rank;
use crate::sql::{JsonType, SqlTimestamp};

#[derive(Debug, thiserror::Error)]
pub enum NoteError {
    #[error("Note {0} not found.")]
    NotFound(String),
    #[error("Attemped to move a note into its own subtree.")]
    CircularReference,
    #[error("Database error")]
    DbError(#[from] DbError),
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "snake_case", tag = "style")]
#[napi]
pub enum FontStyle {
    Sans,
    Serif,
    Mono,
    Custom(#[napi(js_name = "fontName")] String),
}

#[derive(Debug, Clone, Serialize, Deserialize, FromSqlRow, PartialEq)]
#[serde(default, rename_all = "camelCase")]
#[napi(object)]
#[diesel(sql_type = Json)]
pub struct NoteAttributes {
    pub font: FontStyle,
    pub background_color: Option<String>,
    pub text_color: Option<String>,
    pub cover_file_id: Option<String>,
    pub wide_page: bool,
}

impl Default for NoteAttributes {
    fn default() -> Self {
        Self {
            font: FontStyle::Sans,
            background_color: None,
            text_color: None,
            cover_file_id: None,
            wide_page: false,
        }
    }
}

#[napi(string_enum = "snake_case")]
#[derive(Debug, Copy, Clone, diesel_derive_enum::DbEnum, PartialEq)]
pub enum NoteType {
    Document,
    Database,
    FileAlias,
}

#[derive(Clone, Debug, HasQuery, Insertable, PartialEq)]
#[diesel(table_name = crate::schema::note)]
pub struct DwNote {
    id: String,
    parent_id: Option<String>,
    kind: NoteType,
    title: String,
    icon: Option<String>,
    is_favorite: bool,
    is_trashed: bool,
    created_at: SqlTimestamp,
    modified_at: SqlTimestamp,
    trashed_at: Option<SqlTimestamp>,
    order: Rank,
    favorite_order: Rank,
    attributes: JsonType<NoteAttributes>,
}

#[derive(Debug, Clone, Default, AsChangeset)]
#[diesel(table_name = crate::schema::note)]
pub struct DwNotePatch {
    pub parent_id: Option<Option<String>>,
    pub kind: Option<NoteType>,
    pub title: Option<String>,
    pub icon: Option<Option<String>>,
    pub is_favorite: Option<bool>,
    pub is_trashed: Option<bool>,
    pub created_at: Option<SqlTimestamp>,
    pub modified_at: Option<SqlTimestamp>,
    pub trashed_at: Option<Option<SqlTimestamp>>,
    pub order: Option<Rank>,
    pub favorite_order: Option<Rank>,
    pub attributes: Option<JsonType<NoteAttributes>>,
}

impl DwNotePatch {
    pub fn modified_now(&mut self) {
        self.modified_at = Some(SqlTimestamp::now());
    }
}

impl DwNote {
    pub fn new(title: &str, kind: NoteType, parent_id: Option<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            parent_id,
            kind,
            title: title.into(),
            icon: None,
            is_favorite: false,
            is_trashed: false,
            created_at: SqlTimestamp::now(),
            modified_at: SqlTimestamp::now(),
            trashed_at: None,
            order: Rank::default(),
            favorite_order: Rank::default(),
            attributes: JsonType(NoteAttributes::default()),
        }
    }
    pub fn patch(&mut self, patch: &DwNotePatch) -> &mut Self {
        let patch = patch.to_owned();
        if let Some(parent_id) = patch.parent_id {
            self.parent_id = parent_id;
        }
        if let Some(kind) = patch.kind {
            self.kind = kind;
        }
        if let Some(title) = patch.title {
            self.title = title;
        }
        if let Some(icon) = patch.icon {
            self.icon = icon;
        }
        if let Some(is_favorite) = patch.is_favorite {
            self.is_favorite = is_favorite;
        }
        if let Some(is_trashed) = patch.is_trashed {
            self.is_trashed = is_trashed;
        }
        if let Some(created_at) = patch.created_at {
            self.created_at = created_at;
        }
        if let Some(modified_at) = patch.modified_at {
            self.modified_at = modified_at;
        }
        if let Some(trashed_at) = patch.trashed_at {
            self.trashed_at = trashed_at;
        }
        if let Some(order) = patch.order {
            self.order = order;
        }
        if let Some(favorite_order) = patch.favorite_order {
            self.favorite_order = favorite_order;
        }
        if let Some(attributes) = patch.attributes {
            self.attributes = attributes;
        }
        self
    }
    pub fn rename(&self, new_name: &str) -> DwNotePatch {
        let mut patch = DwNotePatch::default();
        patch.modified_now();
        patch.title = Some(new_name.into());
        patch
    }
    /// Creates a duplicate of this note with a new ID.
    /// Don't forget to duplicate the content/properties/etc. separately!
    pub fn duplicate(&self) -> DwNote {
        let mut dup = self.clone();
        dup.id = uuid::Uuid::new_v4().into();
        dup.order = dup.order.next();
        dup.favorite_order = dup.favorite_order.next();
        dup
    }
}

#[napi(object)]
pub struct NoteDTO {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: NoteType,
    pub title: String,
    pub icon: Option<String>,
    pub is_favorite: bool,
    pub is_trashed: bool,
    pub created_at: String,
    pub modified_at: String,
    pub trashed_at: Option<String>,
    pub order: String,
    pub favorite_order: String,
    pub attributes: NoteAttributes,
}

impl From<DwNote> for NoteDTO {
    fn from(value: DwNote) -> Self {
        Self {
            id: value.id,
            parent_id: value.parent_id,
            kind: value.kind,
            title: value.title,
            icon: value.icon,
            is_favorite: value.is_favorite,
            is_trashed: value.is_trashed,
            created_at: value.created_at.to_string(),
            modified_at: value.modified_at.to_string(),
            trashed_at: value.trashed_at.map(|d| d.to_string()),
            order: value.order.to_string(),
            favorite_order: value.favorite_order.to_string(),
            attributes: value.attributes.0,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "type", content = "value")]
pub enum NoteContent {
    Document(serde_json::Value),
    Database, //TODO
    FileAlias { id: String },
}

impl Default for NoteContent {
    fn default() -> Self {
        NoteContent::Document(json!({}))
    }
}

#[derive(Debug, Clone, HasQuery, Insertable, PartialEq)]
#[diesel(table_name = crate::schema::note_content)]
pub struct NoteContentRow {
    pub note_id: String,
    pub content: JsonType<NoteContent>,
}

#[cfg(test)]
macro_rules! test_note {
    ($title:expr) => {{
        let note = DwNote::new($title, NoteType::Document, None);
        let id = note.id.clone();
        note_dao::DwNoteWithContent(
            note,
            NoteContentRow {
                note_id: id,
                content: NoteContent::default().into(),
            },
        )
    }};
}

#[derive(Debug)]
pub struct DwNoteWithContent(pub DwNote, pub NoteContentRow);

#[cfg(test)]
pub(crate) use test_note;
