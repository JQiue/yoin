use crate::shared::db::Backend;

pub const VERSION: i64 = 20_260_328_120_000;
pub const DESCRIPTION: &str = "add comment guest id";
pub const SEAQL_NAME: &str = "m20260328_120000_add_comment_guest_id";

pub fn up(backend: Backend) -> &'static str {
  match backend {
    Backend::Sqlite => "ALTER TABLE comments ADD COLUMN guest_id TEXT NULL;",
    Backend::MySql => "ALTER TABLE comments ADD COLUMN guest_id VARCHAR(255) NULL;",
    Backend::Postgres => {
      "ALTER TABLE comments ADD COLUMN IF NOT EXISTS guest_id VARCHAR(255) NULL;"
    }
  }
}
