use sqlx::Row;

use crate::{domains::identity::model::oauth_providers, shared::time::DateTime, with_db};

pub struct OauthProviderCreateData {
  pub site_id: Option<i64>,
  pub provider_code: String,
  pub enabled: bool,
  pub client_id: String,
  pub client_secret: String,
  pub redirect_uri: String,
  pub datetime: DateTime,
}

#[derive(Default)]
pub struct OauthProviderUpdateData {
  pub id: i64,
  pub site_id: Option<Option<i64>>,
  pub provider_code: Option<String>,
  pub enabled: Option<bool>,
  pub client_id: Option<String>,
  pub client_secret: Option<String>,
  pub redirect_uri: Option<String>,
  pub datetime: DateTime,
}

#[derive(Clone, Copy)]
pub struct OauthProviderRepository {
  pub conn: &'static crate::shared::db::DatabaseConnection,
}

macro_rules! oauth_provider_from_row {
  ($row:expr) => {{
    let row = $row;
    Result::<oauth_providers::Model, sqlx::Error>::Ok(oauth_providers::Model {
      id: row.try_get("id")?,
      site_id: row.try_get("site_id")?,
      enabled: row.try_get("enabled")?,
      provider_code: row.try_get("provider_code")?,
      client_id: row.try_get("client_id")?,
      client_secret: row.try_get("client_secret")?,
      redirect_uri: row.try_get("redirect_uri")?,
      created_at: row.try_get("created_at")?,
      updated_at: row.try_get("updated_at")?,
    })
  }};
}

impl OauthProviderRepository {
  pub async fn find_all(&self) -> Result<Vec<oauth_providers::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM oauth_providers");
      let rows = sqlx::query(sql.clone()).fetch_all(pool).await?;
      rows
        .into_iter()
        .map(|row| oauth_provider_from_row!(row))
        .collect()
    })
  }

  pub async fn find_by_id(&self, id: i64) -> Result<Option<oauth_providers::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("SELECT * FROM oauth_providers WHERE id = ? LIMIT 1");
      let row = sqlx::query(sql.clone()).bind(id).fetch_optional(pool).await?;
      row.map(|row| oauth_provider_from_row!(row)).transpose()
    })
  }

  pub async fn find_by_site_and_code(
    &self,
    site_id: Option<i64>,
    provider_code: &str,
  ) -> Result<Option<oauth_providers::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let (query, bind_site) = match site_id {
        Some(_) => (
          "SELECT * FROM oauth_providers \
           WHERE provider_code = ? AND site_id = ? LIMIT 1",
          true,
        ),
        None => (
          "SELECT * FROM oauth_providers \
           WHERE provider_code = ? AND site_id IS NULL LIMIT 1",
          false,
        ),
      };
      let sql = self.conn.sql(query);
      let mut statement = sqlx::query(sql.clone()).bind(provider_code);
      if bind_site {
        statement = statement.bind(site_id);
      }
      let row = statement.fetch_optional(pool).await?;
      row.map(|row| oauth_provider_from_row!(row)).transpose()
    })
  }

  pub async fn find_enabled_by_site_and_code(
    &self,
    site_id: Option<i64>,
    provider_code: &str,
  ) -> Result<Option<oauth_providers::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let (query, bind_site) = match site_id {
        Some(_) => (
          "SELECT * FROM oauth_providers \
           WHERE provider_code = ? AND enabled = TRUE AND site_id = ? LIMIT 1",
          true,
        ),
        None => (
          "SELECT * FROM oauth_providers \
           WHERE provider_code = ? AND enabled = TRUE AND site_id IS NULL LIMIT 1",
          false,
        ),
      };
      let sql = self.conn.sql(query);
      let mut statement = sqlx::query(sql.clone()).bind(provider_code);
      if bind_site {
        statement = statement.bind(site_id);
      }
      let row = statement.fetch_optional(pool).await?;
      row.map(|row| oauth_provider_from_row!(row)).transpose()
    })
  }

  pub async fn find_enabled_public(&self) -> Result<Vec<oauth_providers::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("SELECT * FROM oauth_providers WHERE enabled = TRUE AND site_id IS NULL");
      let rows = sqlx::query(sql.clone()).fetch_all(pool).await?;
      rows
        .into_iter()
        .map(|row| oauth_provider_from_row!(row))
        .collect()
    })
  }

  pub async fn create(
    &self,
    data: OauthProviderCreateData,
  ) -> Result<oauth_providers::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql_returning_id(
        "INSERT INTO oauth_providers \
         (site_id, provider_code, enabled, client_id, client_secret, redirect_uri, \
          created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
      );
      let id = if self.conn.returns_inserted_id() {
        let row = sqlx::query(sql.clone())
          .bind(data.site_id)
          .bind(&data.provider_code)
          .bind(data.enabled)
          .bind(&data.client_id)
          .bind(&data.client_secret)
          .bind(&data.redirect_uri)
          .bind(data.datetime)
          .bind(data.datetime)
          .fetch_one(pool)
          .await?;
        row.try_get::<i64, _>("id")?
      } else {
        let result = sqlx::query(sql.clone())
          .bind(data.site_id)
          .bind(&data.provider_code)
          .bind(data.enabled)
          .bind(&data.client_id)
          .bind(&data.client_secret)
          .bind(&data.redirect_uri)
          .bind(data.datetime)
          .bind(data.datetime)
          .execute(pool)
          .await?;
        crate::shared::db::inserted_id(&result)
      };
      Ok(oauth_providers::Model {
        id,
        site_id: data.site_id,
        enabled: data.enabled,
        provider_code: data.provider_code,
        client_id: data.client_id,
        client_secret: data.client_secret,
        redirect_uri: data.redirect_uri,
        created_at: data.datetime,
        updated_at: data.datetime,
      })
    })
  }

  pub async fn update(
    &self,
    data: OauthProviderUpdateData,
  ) -> Result<oauth_providers::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let mut query = String::from("UPDATE oauth_providers SET updated_at = ?");
      if data.site_id.is_some() {
        query.push_str(", site_id = ?");
      }
      if data.provider_code.is_some() {
        query.push_str(", provider_code = ?");
      }
      if data.enabled.is_some() {
        query.push_str(", enabled = ?");
      }
      if data.client_id.is_some() {
        query.push_str(", client_id = ?");
      }
      if data.client_secret.is_some() {
        query.push_str(", client_secret = ?");
      }
      if data.redirect_uri.is_some() {
        query.push_str(", redirect_uri = ?");
      }
      query.push_str(" WHERE id = ?");

      let sql = self.conn.sql(&query);
      let mut statement = sqlx::query(sql.clone()).bind(data.datetime);
      if let Some(value) = &data.site_id {
        statement = statement.bind(*value);
      }
      if let Some(value) = &data.provider_code {
        statement = statement.bind(value);
      }
      if let Some(value) = data.enabled {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.client_id {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.client_secret {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.redirect_uri {
        statement = statement.bind(value);
      }
      statement.bind(data.id).execute(pool).await?;

      let select_sql = self
        .conn
        .sql("SELECT * FROM oauth_providers WHERE id = ? LIMIT 1");
      let row = sqlx::query(select_sql.clone())
        .bind(data.id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
      oauth_provider_from_row!(row)
    })
  }
}
