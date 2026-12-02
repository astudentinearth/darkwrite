use diesel::{sql_types::*, table};

table! {
  note (id) {
      id -> String,
      parent_id -> Nullable<String>,

  }
}
