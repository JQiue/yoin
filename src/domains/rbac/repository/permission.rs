use sqlx::Row;

use crate::{domains::rbac::model::permissions, shared::time::DateTime, with_db};

pub struct PermissionCreateData {
  pub name: String,
  pub description: Option<String>,
  pub datetime: DateTime,
}

#[derive(Default)]
pub struct PermissionUpdateData {
  pub id: i64,
  pub name: Option<String>,
  pub description: Option<Option<String>>,
  pub datetime: DateTime,
}

#[derive(Clone, Copy)]
pub struct PermissionRepository {
  pub conn: &'static crate::shared::db::DatabaseConnection,
}

macro_rules! permission_from_row {
  ($row:expr) => {{
    let row = $row;
    Result::<permissions::Model, sqlx::Error>::Ok(permissions::Model {
      id: row.try_get("id")?,
      name: row.try_get("name")?,
      description: row.try_get("description")?,
      created_at: row.try_get("created_at")?,
      updated_at: row.try_get("updated_at")?,
    })
  }};
}

impl PermissionRepository {
  pub async fn find_all(&self) -> Result<Vec<permissions::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM permissions");
      let rows = sqlx::query(sql.clone()).fetch_all(pool).await?;
      rows
        .into_iter()
        .map(|row| permission_from_row!(row))
        .collect()
    })
  }

  pub async fn find_by_id(&self, id: i64) -> Result<Option<permissions::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM permissions WHERE id = ? LIMIT 1");
      let row = sqlx::query(sql.clone()).bind(id).fetch_optional(pool).await?;
      row.map(|row| permission_from_row!(row)).transpose()
    })
  }

  pub async fn find_by_name(&self, name: &str) -> Result<Option<permissions::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM permissions WHERE name = ? LIMIT 1");
      let row = sqlx::query(sql.clone()).bind(name).fetch_optional(pool).await?;
      row.map(|row| permission_from_row!(row)).transpose()
    })
  }

  pub async fn create(
    &self,
    data: PermissionCreateData,
  ) -> Result<permissions::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql_returning_id(
        "INSERT INTO permissions (name, description, created_at, updated_at) VALUES (?, ?, ?, ?)",
      );
      let id = if self.conn.returns_inserted_id() {
        let row = sqlx::query(sql.clone())
          .bind(&data.name)
          .bind(&data.description)
          .bind(data.datetime)
          .bind(data.datetime)
          .fetch_one(pool)
          .await?;
        row.try_get::<i64, _>("id")?
      } else {
        let result = sqlx::query(sql.clone())
          .bind(&data.name)
          .bind(&data.description)
          .bind(data.datetime)
          .bind(data.datetime)
          .execute(pool)
          .await?;
        crate::shared::db::inserted_id(&result)
      };
      Ok(permissions::Model {
        id,
        name: data.name,
        description: data.description,
        created_at: data.datetime,
        updated_at: data.datetime,
      })
    })
  }

  pub async fn update(
    &self,
    data: PermissionUpdateData,
  ) -> Result<permissions::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let mut query = String::from("UPDATE permissions SET updated_at = ?");
      if data.name.is_some() {
        query.push_str(", name = ?");
      }
      if data.description.is_some() {
        query.push_str(", description = ?");
      }
      query.push_str(" WHERE id = ?");

      let sql = self.conn.sql(&query);
      let mut statement = sqlx::query(sql.clone()).bind(data.datetime);
      if let Some(value) = &data.name {
        statement = statement.bind(value);
      }
      if let Some(value) = &data.description {
        statement = statement.bind(value.as_deref());
      }
      statement.bind(data.id).execute(pool).await?;

      let select_sql = self.conn.sql("SELECT * FROM permissions WHERE id = ? LIMIT 1");
      let row = sqlx::query(select_sql.clone())
        .bind(data.id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
      permission_from_row!(row)
    })
  }
}
