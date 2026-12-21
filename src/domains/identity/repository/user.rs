use sqlx::Row;

use crate::{domains::identity::model::users, shared::time::DateTime, with_db};

pub struct UserCreateData {
  pub nickname: String,
  pub password: String,
  pub email: String,
  pub website: String,
  pub avatar: String,
  pub datetime: DateTime,
}

#[derive(Default)]
pub struct UserUpdateData {
  pub id: i64,
  pub nickname: Option<String>,
  pub password: Option<String>,
  pub email: Option<String>,
  pub website: Option<String>,
  pub avatar: Option<String>,
  pub datetime: DateTime,
}

#[derive(Clone, Copy)]
pub struct UserRepository {
  pub conn: &'static crate::shared::db::DatabaseConnection,
}

macro_rules! user_from_row {
  ($row:expr) => {{
    let row = $row;
    Result::<users::Model, sqlx::Error>::Ok(users::Model {
      id: row.try_get("id")?,
      nickname: row.try_get("nickname")?,
      password: row.try_get("password")?,
      email: row.try_get("email")?,
      avatar: row.try_get("avatar")?,
      website: row.try_get("website")?,
      created_at: row.try_get("created_at")?,
      updated_at: row.try_get("updated_at")?,
    })
  }};
}

impl UserRepository {
  pub async fn exists_any(&self) -> Result<bool, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT COUNT(*) AS count FROM users");
      let row = sqlx::query(sql.clone()).fetch_one(pool).await?;
      Ok(row.try_get::<i64, _>("count")? == 0)
    })
  }

  pub async fn exists_by_email(&self, email: &str) -> Result<bool, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT COUNT(*) AS count FROM users WHERE email = ?");
      let row = sqlx::query(sql.clone()).bind(email).fetch_one(pool).await?;
      Ok(row.try_get::<i64, _>("count")? > 0)
    })
  }

  pub async fn find_by_id(&self, user_id: i64) -> Result<Option<users::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM users WHERE id = ? LIMIT 1");
      let row = sqlx::query(sql.clone()).bind(user_id).fetch_optional(pool).await?;
      row.map(|row| user_from_row!(row)).transpose()
    })
  }

  pub async fn find_by_email(&self, email: &str) -> Result<Option<users::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM users WHERE email = ? LIMIT 1");
      let row = sqlx::query(sql.clone()).bind(email).fetch_optional(pool).await?;
      row.map(|row| user_from_row!(row)).transpose()
    })
  }

  pub async fn find_all(&self) -> Result<Vec<users::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM users");
      let rows = sqlx::query(sql.clone()).fetch_all(pool).await?;
      rows.into_iter().map(|row| user_from_row!(row)).collect()
    })
  }

  pub async fn create(&self, data: UserCreateData) -> Result<users::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql_returning_id(
        "INSERT INTO users (nickname, password, email, avatar, website, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
      );
      let id = if self.conn.returns_inserted_id() {
        let row = sqlx::query(sql.clone())
          .bind(&data.nickname)
          .bind(&data.password)
          .bind(&data.email)
          .bind(&data.avatar)
          .bind(&data.website)
          .bind(data.datetime)
          .bind(data.datetime)
          .fetch_one(pool)
          .await?;
        row.try_get::<i64, _>("id")?
      } else {
        let result = sqlx::query(sql.clone())
          .bind(&data.nickname)
          .bind(&data.password)
          .bind(&data.email)
          .bind(&data.avatar)
          .bind(&data.website)
          .bind(data.datetime)
          .bind(data.datetime)
          .execute(pool)
          .await?;
        crate::shared::db::inserted_id(&result)
      };
      Ok(users::Model {
        id,
        nickname: data.nickname,
        password: data.password,
        email: data.email,
        avatar: data.avatar,
        website: data.website,
        created_at: data.datetime,
        updated_at: data.datetime,
      })
    })
  }

  pub async fn update(&self, data: UserUpdateData) -> Result<users::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let mut query = String::from("UPDATE users SET updated_at = ?");
      if data.nickname.is_some() {
        query.push_str(", nickname = ?");
      }
      if data.password.is_some() {
        query.push_str(", password = ?");
      }
      if data.email.is_some() {
        query.push_str(", email = ?");
      }
      if data.website.is_some() {
        query.push_str(", website = ?");
      }
      if data.avatar.is_some() {
        query.push_str(", avatar = ?");
      }
      query.push_str(" WHERE id = ?");

      let sql = self.conn.sql(&query);
      let mut statement = sqlx::query(sql.clone()).bind(data.datetime);
      if let Some(value) = &data.nickname {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.password {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.email {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.website {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.avatar {
        statement = statement.bind(value);
      }
      statement.bind(data.id).execute(pool).await?;

      let select_sql = self.conn.sql("SELECT * FROM users WHERE id = ? LIMIT 1");
      let row = sqlx::query(select_sql.clone())
        .bind(data.id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
      user_from_row!(row)
    })
  }
}
