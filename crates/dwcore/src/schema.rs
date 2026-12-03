use diesel::{sql_types::*, table};

use crate::{
    note::{NoteType, NoteTypeMapping},
    rank::Rank,
};
use chrono::{DateTime, Utc};

table! {
  note (id) {
      id -> Text,
      parent_id -> Nullable<Text>,
      kind -> crate::note::NoteTypeMapping,
      title -> Text,
      icon-> Nullable<Text>,
      is_favorite-> Bool,
      is_trashed-> Bool,
      created_at-> TimestamptzSqlite,
      modified_at-> TimestamptzSqlite,
      trashed_at-> Nullable<TimestamptzSqlite>,
      order-> Text,
      favorite_order -> Text
  }
}
