use crate::shared::db::Backend;

pub const VERSION: i64 = 20_260_328_140_000;
pub const DESCRIPTION: &str = "add oauth redirect uri";
pub const SEAQL_NAME: &str = "m20260328_140000_add_oauth_redirect_uri";

pub fn up(backend: Backend) -> &'static str {
  match backend {
    Backend::Sqlite => {
      "ALTER TABLE oauth_providers ADD COLUMN redirect_uri TEXT NOT NULL DEFAULT '';"
    }
    Backend::MySql => {
      "ALTER TABLE oauth_providers ADD COLUMN redirect_uri VARCHAR(255) NOT NULL DEFAULT '';"
    }
    Backend::Postgres => {
      "ALTER TABLE oauth_providers ADD COLUMN IF NOT EXISTS redirect_uri VARCHAR(255) NOT NULL DEFAULT '';"
    }
  }
}
