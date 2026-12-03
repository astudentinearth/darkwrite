use chrono::{DateTime, Utc};
use diesel::HasQuery;
use napi_derive::napi;

use crate::rank::Rank;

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
}

/// Public data type for frontend use.
/// Makes everything a primitive to prevent Redux
/// from complaining lol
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
        }
    }
}
