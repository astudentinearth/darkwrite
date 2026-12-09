use diesel::deserialize::{FromSql, FromSqlRow};
use diesel::expression::AsExpression;
use diesel::serialize::IsNull;
use diesel::sql_types::{Text, TimestamptzSqlite};
use diesel::sqlite::SqliteValue;
use diesel::{serialize::ToSql, sql_types::Json, sqlite::Sqlite};
use jiff::Timestamp;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fmt::Debug;
use std::ops::{Deref, DerefMut};
use std::str::FromStr;

// JSON

#[derive(Debug, AsExpression, FromSqlRow, Clone, PartialEq)]
#[diesel(sql_type = Json)]
/// Generic container for a JSON column. Implements
/// `FromSql<T, Sqlite>` and `ToSql<T, Sqlite>` for the
/// contained type. **T must implement `Serialize + DeserializeOwned + Debug`**
///
/// This container is transparent so you can dereference the
/// original value directly.
pub struct JsonType<T>(pub T);

impl<T> From<T> for JsonType<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}

impl<T: Debug> DerefMut for JsonType<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T: Debug> Deref for JsonType<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Serialize + DeserializeOwned + Debug> ToSql<Json, Sqlite> for JsonType<T> {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
    ) -> diesel::serialize::Result {
        out.set_value(serde_json::to_string(&self.0)?);
        Ok(IsNull::No)
    }
}

impl<T: Serialize + DeserializeOwned + Debug> FromSql<Json, Sqlite> for JsonType<T> {
    fn from_sql(mut value: SqliteValue<'_, '_, '_>) -> diesel::deserialize::Result<Self> {
        Ok(Self(serde_json::from_str(value.read_text())?))
    }
}

// UUID

#[derive(Debug, Clone, Copy, FromSqlRow, AsExpression, Eq, PartialEq, Hash)]
#[diesel(sql_type = Text)]
pub struct SqlUuid(pub uuid::Uuid);

impl Deref for SqlUuid {
    type Target = uuid::Uuid;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<uuid::Uuid> for SqlUuid {
    fn from(value: uuid::Uuid) -> Self {
        Self(value)
    }
}

impl FromSql<Text, Sqlite> for SqlUuid {
    fn from_sql(mut value: SqliteValue<'_, '_, '_>) -> diesel::deserialize::Result<Self> {
        Ok(Self(uuid::Uuid::from_str(value.read_text())?))
    }
}

impl ToSql<Text, Sqlite> for SqlUuid {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
    ) -> diesel::serialize::Result {
        out.set_value(self.0.to_string());
        Ok(IsNull::No)
    }
}

// jiff dates

#[derive(Debug, Clone, AsExpression, FromSqlRow, PartialEq)]
#[diesel(sql_type = TimestamptzSqlite)]
pub struct SqlTimestamp(pub Timestamp);

impl SqlTimestamp {
    pub fn now() -> Self {
        Timestamp::now().into()
    }
}

impl Deref for SqlTimestamp {
    type Target = Timestamp;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl ToSql<TimestamptzSqlite, Sqlite> for SqlTimestamp {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
    ) -> diesel::serialize::Result {
        out.set_value(self.0.to_string());
        Ok(IsNull::No)
    }
}

impl FromSql<TimestamptzSqlite, Sqlite> for SqlTimestamp {
    fn from_sql(mut value: SqliteValue<'_, '_, '_>) -> diesel::deserialize::Result<Self> {
        Ok(Self(Timestamp::from_str(value.read_text())?))
    }
}

impl From<Timestamp> for SqlTimestamp {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

#[cfg(test)]
mod tests {
    use diesel::{
        Connection, RunQueryDsl, SqliteConnection, expression::TypedExpressionType,
        sql_types::SqlType,
    };

    use crate::test::TestResult;

    use super::*;

    #[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(tag = "var", content = "value")]
    enum EnumPayload {
        Foo(f64),
        Bar,
        Baz { f1: String, f2: Option<String> },
    }

    #[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    struct Payload {
        field: String,
    }

    #[test]
    fn test_json_serialization() {
        let mut db = SqliteConnection::establish(":memory:").expect("Open in-memory db connection");

        let case1 = JsonType(Payload {
            field: "Hello world".into(),
        });
        let case2 = JsonType(EnumPayload::Foo(0.64));

        let case1_ret: JsonType<Payload> =
            diesel::select(AsExpression::<Json>::as_expression(&case1))
                .get_result(&mut db)
                .expect("Select back from SQL");

        let case2_ret: JsonType<EnumPayload> =
            diesel::select(AsExpression::<Json>::as_expression(&case2))
                .get_result(&mut db)
                .expect("Select back from SQL");

        assert_eq!(case1_ret.0, case1.0);
        assert_eq!(case2_ret.0, case2.0);
    }

    #[test]
    fn test_uuid_serialization() {
        let mut db = SqliteConnection::establish(":memory:").expect("open in memory db");
        let u: SqlUuid = uuid::Uuid::new_v4().into();

        let ret: SqlUuid = diesel::select(AsExpression::<Text>::as_expression(&u))
            .get_result(&mut db)
            .expect("return from sql");

        assert_eq!(u, ret);
    }

    #[test]
    fn test_timestamp_serialization() -> TestResult {
        let mut db = SqliteConnection::establish(":memory:")?;
        let time = SqlTimestamp(Timestamp::now());

        let ret: SqlTimestamp =
            diesel::select(AsExpression::<TimestamptzSqlite>::as_expression(&time))
                .get_result(&mut db)?;

        assert_eq!(ret.0, time.0);
        Ok(())
    }
}
