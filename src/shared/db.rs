use std::str::FromStr;

use migration::{Backend, Migrator};
use tracing::info;

/// Connection pool shared by repositories and the migration runner.
pub type DatabaseConnection = migration::Database;

/// Creates the SQLx pool without applying migrations.
pub async fn connect(database_url: &str) -> Result<DatabaseConnection, sqlx::Error> {
  let connection = DatabaseConnection::connect(database_url).await?;
  match connection.backend() {
    Backend::Sqlite => info!("Using SQLite"),
    Backend::MySql => info!("Using MySQL/MariaDB"),
    Backend::Postgres => info!("Using PostgreSQL"),
  }
  Ok(connection)
}

/// Creates the SQLx pool and applies all pending migrations.
pub async fn migrate(database_url: &str) -> Result<DatabaseConnection, sqlx::Error> {
  let connection = connect(database_url).await?;
  Migrator::up(&connection)
    .await
    .map_err(|error| sqlx::Error::Configuration(Box::new(error)))?;
  Ok(connection)
}

/// Dispatches the same query code to the concrete SQLx pool selected at runtime.
#[macro_export]
macro_rules! with_db {
  ($db:expr, $pool:ident => $body:block) => {{
    match $db {
      #[cfg(feature = "sqlite")]
      $crate::shared::db::DatabaseConnection::Sqlite($pool) => $body,
      #[cfg(feature = "mysql")]
      $crate::shared::db::DatabaseConnection::MySql($pool) => $body,
      #[cfg(feature = "postgres")]
      $crate::shared::db::DatabaseConnection::Postgres($pool) => $body,
    }
  }};
}

/// Reads the generated primary key from backend-specific insert results.
pub trait InsertResultExt {
  fn inserted_id(&self) -> i64;
}

#[cfg(feature = "sqlite")]
impl InsertResultExt for sqlx::sqlite::SqliteQueryResult {
  fn inserted_id(&self) -> i64 {
    self.last_insert_rowid()
  }
}

#[cfg(feature = "mysql")]
impl InsertResultExt for sqlx::mysql::MySqlQueryResult {
  fn inserted_id(&self) -> i64 {
    self.last_insert_id() as i64
  }
}

#[cfg(feature = "postgres")]
impl InsertResultExt for sqlx::postgres::PgQueryResult {
  fn inserted_id(&self) -> i64 {
    0
  }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UpdateResult {
  pub rows_affected: u64,
}

pub(crate) fn parse_enum<T>(value: String, field: &'static str) -> Result<T, sqlx::Error>
where
  T: FromStr<Err = String>,
{
  value.parse().map_err(|error: String| {
    sqlx::Error::Decode(Box::new(std::io::Error::new(
      std::io::ErrorKind::InvalidData,
      format!("invalid {field}: {error}"),
    )))
  })
}

pub(crate) fn inserted_id<T: InsertResultExt>(result: &T) -> i64 {
  result.inserted_id()
}

pub(crate) fn page_total_pages(total: u64, page_size: u64) -> u64 {
  if page_size == 0 {
    0
  } else {
    total.div_ceil(page_size)
  }
}

pub(crate) fn page_limit_offset(page_size: u64, page_offset: u64) -> (i64, i64) {
  let page_size = page_size.max(1);
  let page_idx = page_offset.saturating_sub(1);
  let limit = page_size.min(i64::MAX as u64) as i64;
  let offset = page_idx.saturating_mul(page_size).min(i64::MAX as u64) as i64;
  (limit, offset)
}
