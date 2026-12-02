use chrono::{DateTime, Utc};
use diesel::{
    deserialize::FromSqlRow,
    expression::AsExpression,
    serialize::{self, IsNull, ToSql},
    sql_types::Text,
    sqlite::Sqlite,
};
use napi_derive::napi;

#[napi(string_enum = "snake_case")]
#[derive(Debug, Copy, Clone, diesel_derive_enum::DbEnum)]
pub enum NoteType {
    Document,
    Database,
    FileAlias,
}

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
}
