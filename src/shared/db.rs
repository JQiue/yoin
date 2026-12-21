use std::str::FromStr;

use sqlx::SqlSafeStr;
#[cfg(feature = "sqlite")]
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
#[cfg(feature = "mysql")]
use sqlx::{MySqlPool, mysql::MySqlPoolOptions};
#[cfg(feature = "postgres")]
use sqlx::{PgPool, postgres::PgPoolOptions};
use tracing::info;

use super::migrations::Migrator;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
  Sqlite,
  MySql,
  Postgres,
}

#[derive(Debug, Clone)]
pub enum Database {
  #[cfg(feature = "sqlite")]
  Sqlite(SqlitePool),
  #[cfg(feature = "mysql")]
  MySql(MySqlPool),
  #[cfg(feature = "postgres")]
  Postgres(PgPool),
}

/// Connection pool shared by repositories and the migration runner.
pub type DatabaseConnection = Database;

impl Database {
  pub async fn connect(database_url: &str) -> Result<Self, sqlx::Error> {
    let scheme = database_url
      .split_once(':')
      .map(|(scheme, _)| scheme.to_ascii_lowercase())
      .unwrap_or_default();

    match scheme.as_str() {
      "sqlite" => {
        #[cfg(feature = "sqlite")]
        {
          let options = SqliteConnectOptions::from_str(database_url)?
            .create_if_missing(!database_url.contains("mode=ro"))
            .foreign_keys(true);
          let in_memory = database_url.contains(":memory:") || database_url.contains("mode=memory");
          let max_connections = if in_memory { 1 } else { 5 };
          let pool = SqlitePoolOptions::new()
            .max_connections(max_connections)
            .connect_with(options)
            .await?;
          Ok(Self::Sqlite(pool))
        }
        #[cfg(not(feature = "sqlite"))]
        {
          Err(unsupported_backend("sqlite"))
        }
      }
      "mysql" | "mariadb" => {
        #[cfg(feature = "mysql")]
        {
          let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .connect(database_url)
            .await?;
          Ok(Self::MySql(pool))
        }
        #[cfg(not(feature = "mysql"))]
        {
          Err(unsupported_backend("mysql"))
        }
      }
      "postgres" | "postgresql" => {
        #[cfg(feature = "postgres")]
        {
          let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(database_url)
            .await?;
          Ok(Self::Postgres(pool))
        }
        #[cfg(not(feature = "postgres"))]
        {
          Err(unsupported_backend("postgres"))
        }
      }
      _ => Err(sqlx::Error::Configuration(
        format!("unsupported database url: {database_url}").into(),
      )),
    }
  }

  pub fn backend(&self) -> Backend {
    match self {
      #[cfg(feature = "sqlite")]
      Self::Sqlite(_) => Backend::Sqlite,
      #[cfg(feature = "mysql")]
      Self::MySql(_) => Backend::MySql,
      #[cfg(feature = "postgres")]
      Self::Postgres(_) => Backend::Postgres,
    }
  }

  /// Rewrites `?` placeholders to PostgreSQL's numbered `$n` form.
  pub fn sql(&self, query: &str) -> sqlx::SqlStr {
    if self.backend() != Backend::Postgres || !query.contains('?') {
      return sqlx::AssertSqlSafe(query.to_string()).into_sql_str();
    }

    let mut output = String::with_capacity(query.len() + 8);
    let mut index = 1usize;
    for ch in query.chars() {
      if ch == '?' {
        output.push('$');
        output.push_str(&index.to_string());
        index += 1;
      } else {
        output.push(ch);
      }
    }
    sqlx::AssertSqlSafe(output).into_sql_str()
  }

  /// Appends `RETURNING id` on backends that support it (SQLite and PostgreSQL).
  pub fn sql_returning_id(&self, query: &str) -> sqlx::SqlStr {
    match self.backend() {
      Backend::Sqlite | Backend::Postgres => {
        sqlx::AssertSqlSafe(format!("{} RETURNING id", self.sql(query).as_str())).into_sql_str()
      }
      Backend::MySql => self.sql(query),
    }
  }

  pub fn returns_inserted_id(&self) -> bool {
    matches!(self.backend(), Backend::Sqlite | Backend::Postgres)
  }

  /// Lists migration versions previously applied through `seaql_migrations`.
  ///
  /// This is used once to avoid re-running the old SeaORM migrations for
  /// existing installations when switching to SQLx.
  pub async fn seaql_applied_versions(&self) -> Result<Vec<String>, sqlx::Error> {
    match self {
      #[cfg(feature = "sqlite")]
      Self::Sqlite(pool) => {
        let table: Option<String> = sqlx::query_scalar(
          "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'seaql_migrations' LIMIT 1",
        )
        .fetch_optional(pool)
        .await?;
        if table.is_none() {
          return Ok(Vec::new());
        }
        sqlx::query_scalar("SELECT version FROM seaql_migrations")
          .fetch_all(pool)
          .await
      }
      #[cfg(feature = "mysql")]
      Self::MySql(pool) => {
        let table: Option<String> = sqlx::query_scalar(
          "SELECT table_name FROM information_schema.tables \
           WHERE table_schema = DATABASE() AND table_name = 'seaql_migrations' LIMIT 1",
        )
        .fetch_optional(pool)
        .await?;
        if table.is_none() {
          return Ok(Vec::new());
        }
        sqlx::query_scalar("SELECT version FROM seaql_migrations")
          .fetch_all(pool)
          .await
      }
      #[cfg(feature = "postgres")]
      Self::Postgres(pool) => {
        let table: Option<String> = sqlx::query_scalar(
          "SELECT table_name FROM information_schema.tables \
           WHERE table_schema = current_schema() AND table_name = 'seaql_migrations' LIMIT 1",
        )
        .fetch_optional(pool)
        .await?;
        if table.is_none() {
          return Ok(Vec::new());
        }
        sqlx::query_scalar("SELECT version FROM seaql_migrations")
          .fetch_all(pool)
          .await
      }
    }
  }
}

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

#[cfg(not(any(feature = "sqlite", feature = "mysql", feature = "postgres")))]
compile_error!("enable at least one database feature: `sqlite`, `mysql`, or `postgres`");

#[cfg(any(
  not(feature = "sqlite"),
  not(feature = "mysql"),
  not(feature = "postgres")
))]
fn unsupported_backend(backend: &str) -> sqlx::Error {
  sqlx::Error::Configuration(
    format!("database backend `{backend}` is not enabled; enable the `{backend}` feature").into(),
  )
}
