use chrono::{DateTime, Utc};
use diesel::{FromSqlRow, HasQuery, deserialize::FromSql, sql_types::Json, sqlite::Sqlite};
use napi_derive::napi;
use serde::{Deserialize, Serialize};

use crate::rank::Rank;
use crate::sql::JsonType;

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "snake_case", tag = "style")]
#[napi]
pub enum FontStyle {
    Sans,
    Serif,
    Mono,
    Custom(#[napi(js_name = "fontName")] String),
}

#[derive(Debug, Clone, Serialize, Deserialize, FromSqlRow)]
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
#[derive(Debug, Copy, Clone, diesel_derive_enum::DbEnum)]
pub enum NoteType {
    Document,
    Database,
    FileAlias,
}

#[derive(Clone, Debug, HasQuery)]
#[diesel(table_name = crate::schema::note)]
pub struct Note {
    id: String,
    parent_id: Option<String>,
    kind: NoteType,
    title: String,
    icon: Option<String>,
    is_favorite: bool,
    is_trashed: bool,
    created_at: DateTime<Utc>,
    modified_at: DateTime<Utc>,
    trashed_at: Option<DateTime<Utc>>,
    order: Rank,
    favorite_order: Rank,
    attributes: JsonType<NoteAttributes>,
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

impl From<Note> for NoteDTO {
    fn from(value: Note) -> Self {
        Self {
            id: value.id,
            parent_id: value.parent_id,
            kind: value.kind,
            title: value.title,
            icon: value.icon,
            is_favorite: value.is_favorite,
            is_trashed: value.is_trashed,
            created_at: value.created_at.to_rfc3339(),
            modified_at: value.modified_at.to_rfc3339(),
            trashed_at: value.trashed_at.map(|d| d.to_rfc3339()),
            order: value.order.to_string(),
            favorite_order: value.favorite_order.to_string(),
            attributes: value.attributes.0,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "value")]
pub enum NoteContent {
    Document(serde_json::Value),
    Database, //TODO
    FileAlias { id: String },
}

#[derive(Debug, Clone, HasQuery)]
#[diesel(table_name = crate::schema::note_content)]
pub struct NoteContentRow {
    pub note_id: String,
    pub content: JsonType<NoteContent>,
}
