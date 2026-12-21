use sqlx::{Row, types::Json};

use crate::{
  domains::moderation::model::moderation_providers::{self, ModerationProviderConfig},
  shared::{db::parse_enum, enums::ModerationProviderType, time::DateTime},
  with_db,
};

pub struct ModerationProviderCreateData {
  pub site_id: i64,
  pub provider_kind: ModerationProviderType,
  pub enabled: bool,
  pub config: ModerationProviderConfig,
  pub datetime: DateTime,
}

#[derive(Default)]
pub struct ModerationProviderUpdateData {
  pub id: i64,
  pub enabled: Option<bool>,
  pub config: Option<ModerationProviderConfig>,
  pub datetime: DateTime,
}

#[derive(Clone, Copy)]
pub struct ModerationProviderRepository {
  pub conn: &'static crate::shared::db::DatabaseConnection,
}

macro_rules! moderation_provider_from_row {
  ($row:expr) => {{
    let row = $row;
    Result::<moderation_providers::Model, sqlx::Error>::Ok(moderation_providers::Model {
      id: row.try_get("id")?,
      site_id: row.try_get("site_id")?,
      provider_kind: parse_enum(
        row.try_get("provider_kind")?,
        "moderation_providers.provider_kind",
      )?,
      enabled: row.try_get("enabled")?,
      config: row
        .try_get::<Json<ModerationProviderConfig>, _>("config")?
        .0,
      created_at: row.try_get("created_at")?,
      updated_at: row.try_get("updated_at")?,
    })
  }};
}

impl ModerationProviderRepository {
  pub async fn find_all(&self) -> Result<Vec<moderation_providers::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM moderation_providers");
      let rows = sqlx::query(sql.clone()).fetch_all(pool).await?;
      rows
        .into_iter()
        .map(|row| moderation_provider_from_row!(row))
        .collect()
    })
  }

  pub async fn find_by_id(
    &self,
    id: i64,
  ) -> Result<Option<moderation_providers::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("SELECT * FROM moderation_providers WHERE id = ? LIMIT 1");
      let row = sqlx::query(sql.clone()).bind(id).fetch_optional(pool).await?;
      row.map(|row| moderation_provider_from_row!(row)).transpose()
    })
  }

  pub async fn find_by_site_and_provider(
    &self,
    site_id: i64,
    provider_kind: &str,
  ) -> Result<Option<moderation_providers::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql(
        "SELECT * FROM moderation_providers \
         WHERE site_id = ? AND provider_kind = ? LIMIT 1",
      );
      let row = sqlx::query(sql.clone())
        .bind(site_id)
        .bind(provider_kind)
        .fetch_optional(pool)
        .await?;
      row.map(|row| moderation_provider_from_row!(row)).transpose()
    })
  }

  pub async fn find_enabled_by_site(
    &self,
    site_id: i64,
  ) -> Result<Option<moderation_providers::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql(
        "SELECT * FROM moderation_providers \
         WHERE site_id = ? AND enabled = TRUE LIMIT 1",
      );
      let row = sqlx::query(sql.clone()).bind(site_id).fetch_optional(pool).await?;
      row.map(|row| moderation_provider_from_row!(row)).transpose()
    })
  }

  pub async fn create(
    &self,
    data: ModerationProviderCreateData,
  ) -> Result<moderation_providers::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql_returning_id(
        "INSERT INTO moderation_providers \
         (site_id, provider_kind, enabled, config, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
      );
      let id = if self.conn.returns_inserted_id() {
        let row = sqlx::query(sql.clone())
          .bind(data.site_id)
          .bind(data.provider_kind.as_str())
          .bind(data.enabled)
          .bind(Json(&data.config))
          .bind(data.datetime)
          .bind(data.datetime)
          .fetch_one(pool)
          .await?;
        row.try_get::<i64, _>("id")?
      } else {
        let result = sqlx::query(sql.clone())
          .bind(data.site_id)
          .bind(data.provider_kind.as_str())
          .bind(data.enabled)
          .bind(Json(&data.config))
          .bind(data.datetime)
          .bind(data.datetime)
          .execute(pool)
          .await?;
        crate::shared::db::inserted_id(&result)
      };
      Ok(moderation_providers::Model {
        id,
        site_id: data.site_id,
        provider_kind: data.provider_kind,
        enabled: data.enabled,
        config: data.config,
        created_at: data.datetime,
        updated_at: data.datetime,
      })
    })
  }

  pub async fn update(
    &self,
    data: ModerationProviderUpdateData,
  ) -> Result<moderation_providers::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let mut query = String::from("UPDATE moderation_providers SET updated_at = ?");
      if data.enabled.is_some() {
        query.push_str(", enabled = ?");
      }
      if data.config.is_some() {
        query.push_str(", config = ?");
      }
      query.push_str(" WHERE id = ?");

      let sql = self.conn.sql(&query);
      let mut statement = sqlx::query(sql.clone()).bind(data.datetime);
      if let Some(value) = data.enabled {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.config {
        statement = statement.bind(Json(value));
      }
      statement.bind(data.id).execute(pool).await?;

      let select_sql = self
        .conn
        .sql("SELECT * FROM moderation_providers WHERE id = ? LIMIT 1");
      let row = sqlx::query(select_sql.clone())
        .bind(data.id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
      moderation_provider_from_row!(row)
    })
  }
}
