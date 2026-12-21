use std::borrow::Cow;

#[cfg(feature = "sqlite")]
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
#[cfg(feature = "mysql")]
use sqlx::{MySqlPool, mysql::MySqlPoolOptions};
#[cfg(feature = "postgres")]
use sqlx::{PgPool, postgres::PgPoolOptions};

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
          use std::str::FromStr;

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
  pub fn sql<'a>(&self, query: &'a str) -> Cow<'a, str> {
    if self.backend() != Backend::Postgres || !query.contains('?') {
      return Cow::Borrowed(query);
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
    Cow::Owned(output)
  }

  /// Appends `RETURNING id` on backends that support it (SQLite and PostgreSQL).
  pub fn sql_returning_id<'a>(&self, query: &'a str) -> Cow<'a, str> {
    match self.backend() {
      Backend::Sqlite | Backend::Postgres => {
        Cow::Owned(format!("{} RETURNING id", self.sql(query)))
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
