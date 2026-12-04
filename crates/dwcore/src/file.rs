use diesel::HasQuery;
use napi_derive::napi;

#[derive(Clone, HasQuery)]
#[diesel(table_name = crate::schema::file)]
#[napi(object)]
pub struct DwFile {
    pub id: String,
    pub path: String,
    pub external: bool,
}
