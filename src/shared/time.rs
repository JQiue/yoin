use std::fmt;

use jiff::{Timestamp, civil, tz::TimeZone};

/// Naive UTC timestamp stored in the database and exposed through the API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime(pub civil::DateTime);

impl DateTime {
  /// Current UTC time as a civil datetime.
  pub fn now() -> Self {
    Self(Timestamp::now().to_zoned_datetime(TimeZone::UTC).datetime())
  }

  /// Formats the timestamp as an RFC 3339 UTC instant for API responses.
  pub fn to_rfc3339(&self) -> String {
    Timestamp::from(
      self
        .0
        .to_zoned_datetime(TimeZone::UTC)
        .expect("UTC conversion is infallible"),
    )
    .to_string()
  }

  /// Formats the timestamp in the database's naive `YYYY-MM-DD HH:MM:SS[.ffffff]` form.
  pub fn format_db(&self) -> String {
    let dt = self.0;
    let micros = dt.subsec_nanosecond() / 1_000;
    if micros == 0 {
      format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        dt.year(),
        dt.month(),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second()
      )
    } else {
      format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:06}",
        dt.year(),
        dt.month(),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second(),
        micros
      )
    }
  }

  /// Parses either a naive datetime or an RFC 3339 instant.
  pub fn parse_db(value: &str) -> Result<Self, String> {
    let value = value.trim();
    if let Ok(dt) = value.parse::<civil::DateTime>() {
      return Ok(Self(dt));
    }
    if let Ok(timestamp) = value.parse::<Timestamp>() {
      return Ok(Self(timestamp.to_zoned_datetime(TimeZone::UTC).datetime()));
    }
    Err(format!("invalid datetime: {value}"))
  }

  #[cfg(feature = "postgres")]
  fn unix_micros(self) -> i64 {
    Timestamp::from(
      self
        .0
        .to_zoned_datetime(TimeZone::UTC)
        .expect("UTC conversion is infallible"),
    )
    .as_microsecond()
  }

  #[cfg(feature = "postgres")]
  fn from_unix_micros(micros: i64) -> Result<Self, String> {
    Timestamp::from_microsecond(micros)
      .map(|timestamp| Self(timestamp.to_zoned_datetime(TimeZone::UTC).datetime()))
      .map_err(|error| error.to_string())
  }
}

impl Default for DateTime {
  fn default() -> Self {
    Self(civil::DateTime::new(1970, 1, 1, 0, 0, 0, 0).expect("epoch is a valid datetime"))
  }
}

impl fmt::Display for DateTime {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    self.0.fmt(f)
  }
}

#[cfg(feature = "sqlite")]
mod sqlite_impl {
  use sqlx::{
    Decode, Encode, Sqlite, Type,
    encode::IsNull,
    error::BoxDynError,
    sqlite::{SqliteArgumentsBuffer, SqliteTypeInfo, SqliteValueRef},
  };

  use super::DateTime;

  impl Type<Sqlite> for DateTime {
    fn type_info() -> SqliteTypeInfo {
      <String as Type<Sqlite>>::type_info()
    }

    fn compatible(_ty: &SqliteTypeInfo) -> bool {
      true
    }
  }

  impl Encode<'_, Sqlite> for DateTime {
    fn encode_by_ref(&self, buf: &mut SqliteArgumentsBuffer) -> Result<IsNull, BoxDynError> {
      <String as Encode<Sqlite>>::encode(self.format_db(), buf)
    }
  }

  impl<'r> Decode<'r, Sqlite> for DateTime {
    fn decode(value: SqliteValueRef<'r>) -> Result<Self, BoxDynError> {
      let text = <String as Decode<Sqlite>>::decode(value)?;
      Self::parse_db(&text).map_err(Into::into)
    }
  }
}

#[cfg(feature = "mysql")]
mod mysql_impl {
  use sqlx::{
    Decode, Encode, MySql, Type,
    encode::IsNull,
    error::BoxDynError,
    mysql::{MySqlTypeInfo, MySqlValueRef},
  };

  use super::DateTime;

  impl Type<MySql> for DateTime {
    fn type_info() -> MySqlTypeInfo {
      <String as Type<MySql>>::type_info()
    }

    fn compatible(_ty: &MySqlTypeInfo) -> bool {
      true
    }
  }

  impl Encode<'_, MySql> for DateTime {
    fn encode_by_ref(&self, buf: &mut Vec<u8>) -> Result<IsNull, BoxDynError> {
      <String as Encode<MySql>>::encode(self.format_db(), buf)
    }
  }

  impl<'r> Decode<'r, MySql> for DateTime {
    fn decode(value: MySqlValueRef<'r>) -> Result<Self, BoxDynError> {
      let bytes = <Vec<u8> as Decode<MySql>>::decode(value)?;
      let Some(&len) = bytes.first() else {
        return Err("empty datetime".into());
      };
      let len = len as usize;
      if matches!(len, 4 | 7 | 11) && bytes.len() == len + 1 {
        let year = u16::from_le_bytes([bytes[1], bytes[2]]) as i16;
        let month = bytes[3] as i8;
        let day = bytes[4] as i8;
        let (hour, minute, second, micros) = if len > 4 {
          let hour = bytes[5] as i8;
          let minute = bytes[6] as i8;
          let second = bytes[7] as i8;
          let micros = if len > 7 {
            u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]])
          } else {
            0
          };
          (hour, minute, second, micros)
        } else {
          (0, 0, 0, 0)
        };
        let nanos = i32::try_from(micros)
          .ok()
          .and_then(|value| value.checked_mul(1_000))
          .ok_or("datetime microseconds out of range")?;
        let dt = jiff::civil::DateTime::new(year, month, day, hour, minute, second, nanos)
          .map_err(|error| -> BoxDynError { error.to_string().into() })?;
        return Ok(Self(dt));
      }
      let text = std::str::from_utf8(&bytes)?;
      Self::parse_db(text).map_err(Into::into)
    }
  }
}

#[cfg(feature = "postgres")]
mod postgres_impl {
  use sqlx::{
    Decode, Encode, Postgres, Type,
    encode::IsNull,
    error::BoxDynError,
    postgres::{PgArgumentBuffer, PgTypeInfo, PgValueFormat, PgValueRef},
  };

  use super::DateTime;

  const PG_EPOCH_MICROS: i64 = 946_684_800_000_000;

  impl Type<Postgres> for DateTime {
    fn type_info() -> PgTypeInfo {
      PgTypeInfo::with_oid(sqlx::postgres::types::Oid(1114))
    }
  }

  impl Encode<'_, Postgres> for DateTime {
    fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> Result<IsNull, BoxDynError> {
      let micros = self
        .unix_micros()
        .checked_sub(PG_EPOCH_MICROS)
        .ok_or("datetime out of range for Postgres")?;
      <i64 as Encode<Postgres>>::encode(micros, buf)
    }
  }

  impl<'r> Decode<'r, Postgres> for DateTime {
    fn decode(value: PgValueRef<'r>) -> Result<Self, BoxDynError> {
      match value.format() {
        PgValueFormat::Binary => {
          let micros = <i64 as Decode<Postgres>>::decode(value)?;
          let unix_micros = micros
            .checked_add(PG_EPOCH_MICROS)
            .ok_or("Postgres timestamp out of range")?;
          Self::from_unix_micros(unix_micros).map_err(Into::into)
        }
        PgValueFormat::Text => Self::parse_db(value.as_str()?).map_err(Into::into),
      }
    }
  }
}
