use sqlx::Row;

use crate::{
  domains::rbac::model::user_role_bindings,
  shared::{db::parse_enum, enums::UserRoleBindingScopeType, time::DateTime},
  with_db,
};

pub struct UserRoleBindingCreateData {
  pub user_id: i64,
  pub role_id: i64,
  pub scope_type: UserRoleBindingScopeType,
  pub scope_id: Option<String>,
  pub datetime: DateTime,
}

#[derive(Default)]
pub struct UserRoleBindingUpdateData {
  pub id: i64,
  pub role_id: Option<i64>,
  pub scope_type: Option<UserRoleBindingScopeType>,
  pub scope_id: Option<Option<String>>,
  pub datetime: DateTime,
}

#[derive(Clone, Copy)]
pub struct UserRoleBindingRepository {
  pub conn: &'static crate::shared::db::DatabaseConnection,
}

macro_rules! binding_from_row {
  ($row:expr) => {{
    let row = $row;
    Result::<user_role_bindings::Model, sqlx::Error>::Ok(user_role_bindings::Model {
      id: row.try_get("id")?,
      user_id: row.try_get("user_id")?,
      role_id: row.try_get("role_id")?,
      scope_type: parse_enum(row.try_get("scope_type")?, "user_role_bindings.scope_type")?,
      scope_id: row.try_get("scope_id")?,
      created_at: row.try_get("created_at")?,
      updated_at: row.try_get("updated_at")?,
    })
  }};
}

impl UserRoleBindingRepository {
  pub async fn find_all(&self) -> Result<Vec<user_role_bindings::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM user_role_bindings");
      let rows = sqlx::query(sql.clone()).fetch_all(pool).await?;
      rows.into_iter().map(|row| binding_from_row!(row)).collect()
    })
  }

  pub async fn find_by_id(
    &self,
    id: i64,
  ) -> Result<Option<user_role_bindings::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("SELECT * FROM user_role_bindings WHERE id = ? LIMIT 1");
      let row = sqlx::query(sql.clone()).bind(id).fetch_optional(pool).await?;
      row.map(|row| binding_from_row!(row)).transpose()
    })
  }

  pub async fn find_all_by_user_id(
    &self,
    user_id: i64,
  ) -> Result<Vec<user_role_bindings::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("SELECT * FROM user_role_bindings WHERE user_id = ?");
      let rows = sqlx::query(sql.clone()).bind(user_id).fetch_all(pool).await?;
      rows.into_iter().map(|row| binding_from_row!(row)).collect()
    })
  }

  pub async fn find_all_by_user_and_scope(
    &self,
    user_id: i64,
    scope_type: UserRoleBindingScopeType,
    scope_id: Option<&str>,
  ) -> Result<Vec<user_role_bindings::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let (query, bind_scope) = match scope_id {
        Some(_) => (
          "SELECT * FROM user_role_bindings \
           WHERE user_id = ? AND scope_type = ? AND scope_id = ?",
          true,
        ),
        None => (
          "SELECT * FROM user_role_bindings \
           WHERE user_id = ? AND scope_type = ? AND scope_id IS NULL",
          false,
        ),
      };
      let sql = self.conn.sql(query);
      let mut statement = sqlx::query(sql.clone())
        .bind(user_id)
        .bind(scope_type.as_str());
      if bind_scope {
        statement = statement.bind(scope_id);
      }
      let rows = statement.fetch_all(pool).await?;
      rows.into_iter().map(|row| binding_from_row!(row)).collect()
    })
  }

  pub async fn find_all_by_role_and_scope(
    &self,
    role_id: i64,
    scope_type: UserRoleBindingScopeType,
    scope_id: Option<&str>,
  ) -> Result<Vec<user_role_bindings::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let (query, bind_scope) = match scope_id {
        Some(_) => (
          "SELECT * FROM user_role_bindings \
           WHERE role_id = ? AND scope_type = ? AND scope_id = ?",
          true,
        ),
        None => (
          "SELECT * FROM user_role_bindings \
           WHERE role_id = ? AND scope_type = ? AND scope_id IS NULL",
          false,
        ),
      };
      let sql = self.conn.sql(query);
      let mut statement = sqlx::query(sql.clone())
        .bind(role_id)
        .bind(scope_type.as_str());
      if bind_scope {
        statement = statement.bind(scope_id);
      }
      let rows = statement.fetch_all(pool).await?;
      rows.into_iter().map(|row| binding_from_row!(row)).collect()
    })
  }

  pub async fn create(
    &self,
    data: UserRoleBindingCreateData,
  ) -> Result<user_role_bindings::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql_returning_id(
        "INSERT INTO user_role_bindings \
         (user_id, role_id, scope_type, scope_id, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
      );
      let id = if self.conn.returns_inserted_id() {
        let row = sqlx::query(sql.clone())
          .bind(data.user_id)
          .bind(data.role_id)
          .bind(data.scope_type.as_str())
          .bind(&data.scope_id)
          .bind(data.datetime)
          .bind(data.datetime)
          .fetch_one(pool)
          .await?;
        row.try_get::<i64, _>("id")?
      } else {
        let result = sqlx::query(sql.clone())
          .bind(data.user_id)
          .bind(data.role_id)
          .bind(data.scope_type.as_str())
          .bind(&data.scope_id)
          .bind(data.datetime)
          .bind(data.datetime)
          .execute(pool)
          .await?;
        crate::shared::db::inserted_id(&result)
      };
      Ok(user_role_bindings::Model {
        id,
        user_id: data.user_id,
        role_id: data.role_id,
        scope_type: data.scope_type,
        scope_id: data.scope_id,
        created_at: data.datetime,
        updated_at: data.datetime,
      })
    })
  }

  pub async fn update(
    &self,
    data: UserRoleBindingUpdateData,
  ) -> Result<user_role_bindings::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let mut query = String::from("UPDATE user_role_bindings SET updated_at = ?");
      if data.role_id.is_some() {
        query.push_str(", role_id = ?");
      }
      if data.scope_type.is_some() {
        query.push_str(", scope_type = ?");
      }
      if data.scope_id.is_some() {
        query.push_str(", scope_id = ?");
      }
      query.push_str(" WHERE id = ?");

      let sql = self.conn.sql(&query);
      let mut statement = sqlx::query(sql.clone()).bind(data.datetime);
      if let Some(value) = data.role_id {
        statement = statement.bind(value);
      }
      if let Some(value) = data.scope_type {
        statement = statement.bind(value.as_str());
      }
      if let Some(value) = &data.scope_id {
        statement = statement.bind(value.as_deref());
      }
      statement.bind(data.id).execute(pool).await?;

      let select_sql = self
        .conn
        .sql("SELECT * FROM user_role_bindings WHERE id = ? LIMIT 1");
      let row = sqlx::query(select_sql.clone())
        .bind(data.id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
      binding_from_row!(row)
    })
  }

  pub async fn delete_by_id(&self, id: i64) -> Result<u64, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("DELETE FROM user_role_bindings WHERE id = ?");
      let result = sqlx::query(sql.clone()).bind(id).execute(pool).await?;
      Ok(result.rows_affected())
    })
  }
}
