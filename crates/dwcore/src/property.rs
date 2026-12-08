use crate::date::{DateValue, DateValueN};
use diesel::{
    HasQuery,
    deserialize::FromSql,
    serialize::ToSql,
    sql_types::{Json, Text},
    sqlite::{Sqlite, SqliteValue},
};
use diesel_derive_enum::DbEnum;
use jiff::{Timestamp, civil::DateTime};
use napi_derive::napi;

#[derive(Clone, Copy, Debug, DbEnum)]
#[napi(string_enum = "snake_case")]
pub enum PropertyType {
    Text,
    Date,
    Bool,
    File,
    Number,
}

#[derive(
    serde::Serialize, serde::Deserialize, diesel::AsExpression, diesel::FromSqlRow, Debug, Clone,
)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
#[diesel(sql_type = diesel::sql_types::Json)]
pub enum DwPropertyValue {
    Text(String),
    Date {
        from: Option<DateValue>,
        to: Option<DateValue>,
    },
    Bool(bool),
    File(String),
    Number(f64),
}

#[derive(Clone, HasQuery)]
#[diesel(table_name = crate::schema::property_value)]
pub struct DwPropertyValueRecord {
    note_id: String,
    property_id: String,
    value: DwPropertyValue,
}

impl ToSql<Json, Sqlite> for DwPropertyValue {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
    ) -> diesel::serialize::Result {
        out.set_value(serde_json::to_string(self)?);
        Ok(diesel::serialize::IsNull::No)
    }
}

impl FromSql<Json, Sqlite> for DwPropertyValue {
    fn from_sql(mut value: SqliteValue<'_, '_, '_>) -> diesel::deserialize::Result<Self> {
        Ok(serde_json::from_str(value.read_text())?)
    }
}

#[napi(js_name = "DwPropertyValue", discriminant_case = "snake_case")]
pub enum DwPropertyValueN {
    Text(#[napi(js_name = "value")] String),
    Date {
        from: Option<DateValueN>,
        to: Option<DateValueN>,
    },
    Bool(#[napi(js_name = "value")] bool),
    File(#[napi(js_name = "value")] String),
    Number(#[napi(js_name = "value")] f64),
}

impl Into<DwPropertyValueN> for DwPropertyValue {
    fn into(self) -> DwPropertyValueN {
        match self {
            DwPropertyValue::Text(text) => DwPropertyValueN::Text(text),
            DwPropertyValue::Date { from, to } => DwPropertyValueN::Date {
                from: from.map(|d| d.into()),
                to: to.map(|d| d.into()),
            },
            DwPropertyValue::Bool(val) => DwPropertyValueN::Bool(val),
            DwPropertyValue::File(file) => DwPropertyValueN::File(file),
            DwPropertyValue::Number(val) => DwPropertyValueN::Number(val),
        }
    }
}

#[derive(Clone, Debug, HasQuery)]
#[diesel(table_name = crate::schema::property)]
pub struct DwProperty {
    pub id: String,
    pub name: String,
    pub kind: PropertyType,
}
