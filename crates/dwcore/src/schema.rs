use diesel::{joinable, table};

table! {
  use diesel::sql_types::*;
  use crate::note::NoteTypeMapping;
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
      favorite_order -> Text,
      attributes -> Json
  }
}

table! {
  use crate::property::PropertyTypeMapping;
  use diesel::sql_types::*;
  property(id) {
      id->Text,
      name->Text,
      kind-> PropertyTypeMapping
  }
}

table! {
    use diesel::sql_types::*;
    property_value(property_id, note_id) {
        property_id -> Text,
        note_id -> Text,
        value -> Json
    }
}

joinable!(property_value -> note(note_id));
joinable!(property_value -> property(property_id));

table! {
    use diesel::sql_types::*;
    file(id) {
        id -> Text,
        path -> Text,
        external -> Bool
    }
}

table! {
    use diesel::sql_types::*;
    note_content(note_id) {
        note_id -> Text,
        content -> Json
    }
}

joinable!(note_content -> note(note_id));
