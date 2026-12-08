use std::str::FromStr;

use jiff::{Timestamp, civil::Date};
use napi_derive::napi;

/// Represents a date or datetime for use with things
/// like calendar events.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "value")]
pub enum DateValue {
    /// A calendar date without time information. This does
    /// not use a timezone. Use this for all day events.
    Date(Date),
    /// A fixed point in time. Use this for things like meetings.
    /// This is UTC and should be displayed in the user's timezone.
    DateTime(Timestamp),
}

#[napi(js_name = "DateValue", discriminant_case = "snake_case")]
pub enum DateValueN {
    Date(#[napi(js_name = "value")] String),
    DateTime(#[napi(js_name = "value")] String),
}

impl From<DateValue> for DateValueN {
    fn from(value: DateValue) -> Self {
        match value {
            DateValue::Date(date_time) => Self::Date(date_time.to_string()),
            DateValue::DateTime(timestamp) => Self::DateTime(timestamp.to_string()),
        }
    }
}

impl TryInto<DateValue> for DateValueN {
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn try_into(self) -> Result<DateValue, Self::Error> {
        Ok(match self {
            DateValueN::Date(d) => DateValue::Date(Date::from_str(&d)?),
            DateValueN::DateTime(d) => DateValue::DateTime(Timestamp::from_str(&d)?),
        })
    }
}
