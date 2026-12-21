use sqlx::{Row, types::Json};

use crate::{
  domains::site::model::sites::{self, SiteConfig},
  shared::time::DateTime,
  with_db,
};

pub struct SiteCreateData {
  pub name: String,
  pub url: String,
  pub config: SiteConfig,
  pub datetime: DateTime,
}

pub struct SiteUpdateData {
  pub id: i64,
  pub name: Option<String>,
  pub url: Option<String>,
  pub config: Option<SiteConfig>,
  pub datetime: DateTime,
}

#[derive(Clone, Copy)]
pub struct SiteRepository {
  pub conn: &'static crate::shared::db::DatabaseConnection,
}

macro_rules! site_from_row {
  ($row:expr) => {{
    let row = $row;
    Result::<sites::Model, sqlx::Error>::Ok(sites::Model {
      id: row.try_get("id")?,
      name: row.try_get("name")?,
      url: row.try_get("url")?,
      config: row.try_get::<Json<SiteConfig>, _>("config")?.0,
      created_at: row.try_get("created_at")?,
      updated_at: row.try_get("updated_at")?,
    })
  }};
}

impl SiteRepository {
  pub async fn find_all(&self) -> Result<Vec<sites::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM sites");
      let rows = sqlx::query(sql.clone()).fetch_all(pool).await?;
      rows.into_iter().map(|row| site_from_row!(row)).collect()
    })
  }

  pub async fn find_by_id(&self, id: i64) -> Result<Option<sites::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM sites WHERE id = ? LIMIT 1");
      let row = sqlx::query(sql.clone()).bind(id).fetch_optional(pool).await?;
      row.map(|row| site_from_row!(row)).transpose()
    })
  }

  pub async fn create_default(&self, datetime: DateTime) -> Result<sites::Model, sqlx::Error> {
    self
      .create(SiteCreateData {
        name: "Default Site".to_string(),
        url: String::new(),
        config: SiteConfig::default(),
        datetime,
      })
      .await
  }

  pub async fn create(&self, data: SiteCreateData) -> Result<sites::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql_returning_id(
        "INSERT INTO sites (name, url, config, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
      );
      let id = if self.conn.returns_inserted_id() {
        let row = sqlx::query(sql.clone())
          .bind(&data.name)
          .bind(&data.url)
          .bind(Json(&data.config))
          .bind(data.datetime)
          .bind(data.datetime)
          .fetch_one(pool)
          .await?;
        row.try_get::<i64, _>("id")?
      } else {
        let result = sqlx::query(sql.clone())
          .bind(&data.name)
          .bind(&data.url)
          .bind(Json(&data.config))
          .bind(data.datetime)
          .bind(data.datetime)
          .execute(pool)
          .await?;
        crate::shared::db::inserted_id(&result)
      };
      Ok(sites::Model {
        id,
        name: data.name,
        url: data.url,
        config: data.config,
        created_at: data.datetime,
        updated_at: data.datetime,
      })
    })
  }

  pub async fn update(&self, data: SiteUpdateData) -> Result<sites::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let mut query = String::from("UPDATE sites SET updated_at = ?");
      if data.name.is_some() {
        query.push_str(", name = ?");
      }
      if data.url.is_some() {
        query.push_str(", url = ?");
      }
      if data.config.is_some() {
        query.push_str(", config = ?");
      }
      query.push_str(" WHERE id = ?");

      let sql = self.conn.sql(&query);
      let mut statement = sqlx::query(sql.clone()).bind(data.datetime);
      if let Some(value) = &data.name {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.url {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.config {
        statement = statement.bind(Json(value));
      }
      statement.bind(data.id).execute(pool).await?;

      let select_sql = self.conn.sql("SELECT * FROM sites WHERE id = ? LIMIT 1");
      let row = sqlx::query(select_sql.clone())
        .bind(data.id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
      site_from_row!(row)
    })
  }
}
