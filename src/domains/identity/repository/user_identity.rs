use sqlx::{Row, types::Json};

use crate::{domains::identity::model::user_identities, shared::time::DateTime, with_db};

pub struct UserIdentityCreateData {
  pub user_id: i64,
  pub provider: String,
  pub provider_user_id: String,
  pub email: Option<String>,
  pub profile: Option<serde_json::Value>,
  pub datetime: DateTime,
}

#[derive(Default)]
pub struct UserIdentityUpdateData {
  pub id: i64,
  pub email: Option<Option<String>>,
  pub profile: Option<Option<serde_json::Value>>,
  pub datetime: DateTime,
}

#[derive(Clone, Copy)]
pub struct UserIdentityRepository {
  pub conn: &'static crate::shared::db::DatabaseConnection,
}

macro_rules! user_identity_from_row {
  ($row:expr) => {{
    let row = $row;
    Result::<user_identities::Model, sqlx::Error>::Ok(user_identities::Model {
      id: row.try_get("id")?,
      user_id: row.try_get("user_id")?,
      provider: row.try_get("provider")?,
      provider_user_id: row.try_get("provider_user_id")?,
      email: row.try_get("email")?,
      profile: row
        .try_get::<Option<Json<serde_json::Value>>, _>("profile")?
        .map(|value| value.0),
      created_at: row.try_get("created_at")?,
      updated_at: row.try_get("updated_at")?,
    })
  }};
}

impl UserIdentityRepository {
  pub async fn find_by_id(&self, id: i64) -> Result<Option<user_identities::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM user_identities WHERE id = ? LIMIT 1");
      let row = sqlx::query(sql.clone()).bind(id).fetch_optional(pool).await?;
      row.map(|row| user_identity_from_row!(row)).transpose()
    })
  }

  pub async fn find_by_provider_subject(
    &self,
    provider: &str,
    provider_user_id: &str,
  ) -> Result<Option<user_identities::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql(
        "SELECT * FROM user_identities \
         WHERE provider = ? AND provider_user_id = ? LIMIT 1",
      );
      let row = sqlx::query(sql.clone())
        .bind(provider)
        .bind(provider_user_id)
        .fetch_optional(pool)
        .await?;
      row.map(|row| user_identity_from_row!(row)).transpose()
    })
  }

  pub async fn find_all_by_user_id(
    &self,
    user_id: i64,
  ) -> Result<Vec<user_identities::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("SELECT * FROM user_identities WHERE user_id = ?");
      let rows = sqlx::query(sql.clone()).bind(user_id).fetch_all(pool).await?;
      rows
        .into_iter()
        .map(|row| user_identity_from_row!(row))
        .collect()
    })
  }

  pub async fn create(
    &self,
    data: UserIdentityCreateData,
  ) -> Result<user_identities::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql_returning_id(
        "INSERT INTO user_identities \
         (user_id, provider, provider_user_id, email, profile, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
      );
      let id = if self.conn.returns_inserted_id() {
        let row = sqlx::query(sql.clone())
          .bind(data.user_id)
          .bind(&data.provider)
          .bind(&data.provider_user_id)
          .bind(&data.email)
          .bind(data.profile.as_ref().map(Json))
          .bind(data.datetime)
          .bind(data.datetime)
          .fetch_one(pool)
          .await?;
        row.try_get::<i64, _>("id")?
      } else {
        let result = sqlx::query(sql.clone())
          .bind(data.user_id)
          .bind(&data.provider)
          .bind(&data.provider_user_id)
          .bind(&data.email)
          .bind(data.profile.as_ref().map(Json))
          .bind(data.datetime)
          .bind(data.datetime)
          .execute(pool)
          .await?;
        crate::shared::db::inserted_id(&result)
      };
      Ok(user_identities::Model {
        id,
        user_id: data.user_id,
        provider: data.provider,
        provider_user_id: data.provider_user_id,
        email: data.email,
        profile: data.profile,
        created_at: data.datetime,
        updated_at: data.datetime,
      })
    })
  }

  pub async fn update(
    &self,
    data: UserIdentityUpdateData,
  ) -> Result<user_identities::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let mut query = String::from("UPDATE user_identities SET updated_at = ?");
      if data.email.is_some() {
        query.push_str(", email = ?");
      }
      if data.profile.is_some() {
        query.push_str(", profile = ?");
      }
      query.push_str(" WHERE id = ?");

      let sql = self.conn.sql(&query);
      let mut statement = sqlx::query(sql.clone()).bind(data.datetime);
      if let Some(value) = &data.email {
        statement = statement.bind(value.as_deref());
      }
      if let Some(value) = &data.profile {
        match value {
          Some(value) => statement = statement.bind(Json(value.clone())),
          None => statement = statement.bind(None::<Json<serde_json::Value>>),
        }
      }
      statement.bind(data.id).execute(pool).await?;

      let select_sql = self
        .conn
        .sql("SELECT * FROM user_identities WHERE id = ? LIMIT 1");
      let row = sqlx::query(select_sql.clone())
        .bind(data.id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
      user_identity_from_row!(row)
    })
  }
}
