use std::borrow::Cow;

use sqlx::{
  SqlSafeStr,
  migrate::{Migration, MigrationType, Migrator as SqlxMigrator},
};

use super::db::{Backend, Database};

mod m20251227_113110_init_table;
mod m20260328_120000_add_comment_guest_id;
mod m20260328_140000_add_oauth_redirect_uri;

struct MigrationSpec {
  version: i64,
  description: &'static str,
  seaql_name: &'static str,
  up: fn(Backend) -> &'static str,
}

const MIGRATIONS: &[MigrationSpec] = &[
  MigrationSpec {
    version: m20251227_113110_init_table::VERSION,
    description: m20251227_113110_init_table::DESCRIPTION,
    seaql_name: m20251227_113110_init_table::SEAQL_NAME,
    up: m20251227_113110_init_table::up,
  },
  MigrationSpec {
    version: m20260328_120000_add_comment_guest_id::VERSION,
    description: m20260328_120000_add_comment_guest_id::DESCRIPTION,
    seaql_name: m20260328_120000_add_comment_guest_id::SEAQL_NAME,
    up: m20260328_120000_add_comment_guest_id::up,
  },
  MigrationSpec {
    version: m20260328_140000_add_oauth_redirect_uri::VERSION,
    description: m20260328_140000_add_oauth_redirect_uri::DESCRIPTION,
    seaql_name: m20260328_140000_add_oauth_redirect_uri::SEAQL_NAME,
    up: m20260328_140000_add_oauth_redirect_uri::up,
  },
];

pub struct Migrator;

impl Migrator {
  pub async fn up(db: &Database) -> Result<(), sqlx::migrate::MigrateError> {
    let backend = db.backend();
    let baseline = db.seaql_applied_versions().await?;

    let migrations = MIGRATIONS
      .iter()
      .map(|spec| {
        let sql = if baseline.iter().any(|name| name == spec.seaql_name) {
          "SELECT 1;"
        } else {
          (spec.up)(backend)
        };
        Migration::new(
          spec.version,
          Cow::Borrowed(spec.description),
          MigrationType::Simple,
          sqlx::AssertSqlSafe(sql.to_string()).into_sql_str(),
          false,
        )
      })
      .collect::<Vec<_>>();

    let migrator = SqlxMigrator {
      migrations: Cow::Owned(migrations),
      ignore_missing: false,
      locking: true,
      no_tx: false,
      table_name: Cow::Borrowed("_sqlx_migrations"),
      create_schemas: Cow::Borrowed(&[]),
    };

    match db {
      #[cfg(feature = "sqlite")]
      Database::Sqlite(pool) => migrator.run(pool).await,
      #[cfg(feature = "mysql")]
      Database::MySql(pool) => migrator.run(pool).await,
      #[cfg(feature = "postgres")]
      Database::Postgres(pool) => migrator.run(pool).await,
    }
  }
}
