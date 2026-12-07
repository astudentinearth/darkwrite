use std::ops::{Deref, DerefMut};

use diesel::{
    deserialize::{FromSql, FromSqlRow},
    expression::AsExpression,
    serialize::ToSql,
    sql_types::Text,
    sqlite::Sqlite,
};
use fractional_index::FractionalIndex;
use napi::bindgen_prelude::ToNapiValue;

#[derive(AsExpression, FromSqlRow, Debug, Clone, Default, PartialEq)]
#[diesel(sql_type = Text)]
pub struct Rank(pub FractionalIndex);

impl FromSql<Text, Sqlite> for Rank {
    fn from_sql(
        bytes: <Sqlite as diesel::backend::Backend>::RawValue<'_>,
    ) -> diesel::deserialize::Result<Self> {
        let text = <String as FromSql<Text, Sqlite>>::from_sql(bytes)?;
        Ok(Self(
            FractionalIndex::from_string(&text).unwrap_or_default(),
        ))
    }
}

impl ToSql<Text, Sqlite> for Rank {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Sqlite>,
    ) -> diesel::serialize::Result {
        out.set_value(self.0.to_string());
        Ok(diesel::serialize::IsNull::No)
    }
}

impl Deref for Rank {
    type Target = FractionalIndex;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Rank {
    pub fn next(&self) -> Self {
        Self(FractionalIndex::new_after(&self.0))
    }

    pub fn prev(&self) -> Self {
        Self(FractionalIndex::new_before(&self.0))
    }
}
