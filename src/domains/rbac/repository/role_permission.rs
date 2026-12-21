use sqlx::Row;

use crate::{domains::rbac::model::role_permissions, shared::time::DateTime, with_db};

pub struct RolePermissionCreateData {
  pub role_id: i64,
  pub permission_id: i64,
  pub datetime: DateTime,
}

#[derive(Clone, Copy)]
pub struct RolePermissionRepository {
  pub conn: &'static crate::shared::db::DatabaseConnection,
}

macro_rules! role_permission_from_row {
  ($row:expr) => {{
    let row = $row;
    Result::<role_permissions::Model, sqlx::Error>::Ok(role_permissions::Model {
      id: row.try_get("id")?,
      role_id: row.try_get("role_id")?,
      permission_id: row.try_get("permission_id")?,
      created_at: row.try_get("created_at")?,
      updated_at: row.try_get("updated_at")?,
    })
  }};
}

impl RolePermissionRepository {
  pub async fn find_all(&self) -> Result<Vec<role_permissions::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM role_permissions");
      let rows = sqlx::query(sql.clone()).fetch_all(pool).await?;
      rows
        .into_iter()
        .map(|row| role_permission_from_row!(row))
        .collect()
    })
  }

  pub async fn find_all_by_role_id(
    &self,
    role_id: i64,
  ) -> Result<Vec<role_permissions::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM role_permissions WHERE role_id = ?");
      let rows = sqlx::query(sql.clone()).bind(role_id).fetch_all(pool).await?;
      rows
        .into_iter()
        .map(|row| role_permission_from_row!(row))
        .collect()
    })
  }

  pub async fn find_all_by_permission_id(
    &self,
    permission_id: i64,
  ) -> Result<Vec<role_permissions::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("SELECT * FROM role_permissions WHERE permission_id = ?");
      let rows = sqlx::query(sql.clone()).bind(permission_id).fetch_all(pool).await?;
      rows
        .into_iter()
        .map(|row| role_permission_from_row!(row))
        .collect()
    })
  }

  pub async fn find_by_role_and_permission(
    &self,
    role_id: i64,
    permission_id: i64,
  ) -> Result<Option<role_permissions::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql(
        "SELECT * FROM role_permissions WHERE role_id = ? AND permission_id = ? LIMIT 1",
      );
      let row = sqlx::query(sql.clone())
        .bind(role_id)
        .bind(permission_id)
        .fetch_optional(pool)
        .await?;
      row.map(|row| role_permission_from_row!(row)).transpose()
    })
  }

  pub async fn create(
    &self,
    data: RolePermissionCreateData,
  ) -> Result<role_permissions::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql_returning_id(
        "INSERT INTO role_permissions (role_id, permission_id, created_at, updated_at) \
         VALUES (?, ?, ?, ?)",
      );
      let id = if self.conn.returns_inserted_id() {
        let row = sqlx::query(sql.clone())
          .bind(data.role_id)
          .bind(data.permission_id)
          .bind(data.datetime)
          .bind(data.datetime)
          .fetch_one(pool)
          .await?;
        row.try_get::<i64, _>("id")?
      } else {
        let result = sqlx::query(sql.clone())
          .bind(data.role_id)
          .bind(data.permission_id)
          .bind(data.datetime)
          .bind(data.datetime)
          .execute(pool)
          .await?;
        crate::shared::db::inserted_id(&result)
      };
      Ok(role_permissions::Model {
        id,
        role_id: data.role_id,
        permission_id: data.permission_id,
        created_at: data.datetime,
        updated_at: data.datetime,
      })
    })
  }

  pub async fn delete_by_role_id(&self, role_id: i64) -> Result<u64, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("DELETE FROM role_permissions WHERE role_id = ?");
      let result = sqlx::query(sql.clone()).bind(role_id).execute(pool).await?;
      Ok(result.rows_affected())
    })
  }
}
