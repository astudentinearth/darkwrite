// @generated automatically by Diesel CLI.

diesel::table! {
    use diesel::sql_types::*;
    use crate::sql::*;
    use crate::note::*;
    use crate::property::*;

    file (id) {
        id -> Text,
        path -> Text,
        external -> Bool,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::sql::*;
    use crate::note::*;
    use crate::property::*;

    note (id) {
        id -> Text,
        parent_id -> Nullable<Text>,
        kind -> NoteTypeMapping,
        title -> Text,
        icon -> Nullable<Text>,
        is_favorite -> Bool,
        is_trashed -> Bool,
        created_at -> TimestamptzSqlite,
        modified_at -> TimestamptzSqlite,
        trashed_at -> Nullable<TimestamptzSqlite>,
        order -> Text,
        favorite_order -> Text,
        attributes -> Json,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::sql::*;
    use crate::note::*;
    use crate::property::*;

    note_content (note_id) {
        note_id -> Text,
        content -> Json,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::sql::*;
    use crate::note::*;
    use crate::property::*;

    property (id) {
        id -> Text,
        name -> Text,
        kind -> PropertyTypeMapping,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::sql::*;
    use crate::note::*;
    use crate::property::*;

    property_value (property_id, note_id) {
        property_id -> Text,
        note_id -> Text,
        value -> Json,
    }
}

diesel::joinable!(note_content -> note (note_id));
diesel::joinable!(property_value -> note (note_id));
diesel::joinable!(property_value -> property (property_id));

diesel::allow_tables_to_appear_in_same_query!(file, note, note_content, property, property_value,);
