use sqlx::Row;

use crate::{
  domains::reaction::model::reactions,
  shared::{
    db::parse_enum,
    enums::{ReactionActorType, ReactionTargetType},
    time::DateTime,
  },
  with_db,
};

pub struct ReactionCreateData {
  pub site_id: i64,
  pub target_type: ReactionTargetType,
  pub comment_id: Option<i64>,
  pub page_path: String,
  pub actor_type: ReactionActorType,
  pub actor_id: String,
  pub r#type: String,
  pub target_key: String,
}

#[derive(Clone, Copy)]
pub struct ReactionRepository {
  pub conn: &'static crate::shared::db::DatabaseConnection,
}

macro_rules! reaction_from_row {
  ($row:expr) => {{
    let row = $row;
    Result::<reactions::Model, sqlx::Error>::Ok(reactions::Model {
      id: row.try_get("id")?,
      site_id: row.try_get("site_id")?,
      target_type: parse_enum(row.try_get("target_type")?, "reactions.target_type")?,
      comment_id: row.try_get("comment_id")?,
      page_path: row.try_get("page_path")?,
      actor_type: parse_enum(row.try_get("actor_type")?, "reactions.actor_type")?,
      actor_id: row.try_get("actor_id")?,
      r#type: row.try_get("type")?,
      target_key: row.try_get("target_key")?,
      created_at: row.try_get("created_at")?,
    })
  }};
}

impl ReactionRepository {
  pub async fn create(&self, data: ReactionCreateData) -> Result<reactions::Model, sqlx::Error> {
    let created_at = DateTime::now();
    with_db!(self.conn, pool => {
      let sql = self.conn.sql_returning_id(
        "INSERT INTO reactions \
         (site_id, target_type, comment_id, page_path, actor_type, actor_id, type, target_key, \
          created_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
      );
      let id = if self.conn.returns_inserted_id() {
        let row = sqlx::query(sql.clone())
          .bind(data.site_id)
          .bind(data.target_type.as_str())
          .bind(data.comment_id)
          .bind(&data.page_path)
          .bind(data.actor_type.as_str())
          .bind(&data.actor_id)
          .bind(&data.r#type)
          .bind(&data.target_key)
          .bind(created_at)
          .fetch_one(pool)
          .await?;
        row.try_get::<i64, _>("id")?
      } else {
        let result = sqlx::query(sql.clone())
          .bind(data.site_id)
          .bind(data.target_type.as_str())
          .bind(data.comment_id)
          .bind(&data.page_path)
          .bind(data.actor_type.as_str())
          .bind(&data.actor_id)
          .bind(&data.r#type)
          .bind(&data.target_key)
          .bind(created_at)
          .execute(pool)
          .await?;
        crate::shared::db::inserted_id(&result)
      };
      Ok(reactions::Model {
        id,
        site_id: data.site_id,
        target_type: data.target_type,
        comment_id: data.comment_id,
        page_path: data.page_path,
        actor_type: data.actor_type,
        actor_id: data.actor_id,
        r#type: data.r#type,
        target_key: data.target_key,
        created_at,
      })
    })
  }

  pub async fn find_by_actor_and_target(
    &self,
    actor_type: ReactionActorType,
    actor_id: &str,
    target_key: &str,
  ) -> Result<Option<reactions::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql(
        "SELECT * FROM reactions \
         WHERE actor_type = ? AND actor_id = ? AND target_key = ? LIMIT 1",
      );
      let row = sqlx::query(sql.clone())
        .bind(actor_type.as_str())
        .bind(actor_id)
        .bind(target_key)
        .fetch_optional(pool)
        .await?;
      row.map(|row| reaction_from_row!(row)).transpose()
    })
  }

  pub async fn find_all_by_target_key(
    &self,
    target_key: &str,
  ) -> Result<Vec<reactions::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("SELECT * FROM reactions WHERE target_key = ?");
      let rows = sqlx::query(sql.clone()).bind(target_key).fetch_all(pool).await?;
      rows.into_iter().map(|row| reaction_from_row!(row)).collect()
    })
  }

  pub async fn find_all_by_target_keys(
    &self,
    target_keys: &[String],
  ) -> Result<Vec<reactions::Model>, sqlx::Error> {
    if target_keys.is_empty() {
      return Ok(Vec::new());
    }

    with_db!(self.conn, pool => {
      let placeholders = vec!["?"; target_keys.len()].join(", ");
      let query = format!("SELECT * FROM reactions WHERE target_key IN ({placeholders})");
      let sql = self.conn.sql(&query);
      let mut statement = sqlx::query(sql.clone());
      for target_key in target_keys {
        statement = statement.bind(target_key);
      }
      let rows = statement.fetch_all(pool).await?;
      rows.into_iter().map(|row| reaction_from_row!(row)).collect()
    })
  }

  pub async fn update_type(
    &self,
    id: i64,
    r#type: String,
  ) -> Result<reactions::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("UPDATE reactions SET type = ? WHERE id = ?");
      sqlx::query(sql.clone())
        .bind(&r#type)
        .bind(id)
        .execute(pool)
        .await?;
      let select_sql = self.conn.sql("SELECT * FROM reactions WHERE id = ? LIMIT 1");
      let row = sqlx::query(select_sql.clone())
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
      reaction_from_row!(row)
    })
  }

  pub async fn delete_by_id(&self, id: i64) -> Result<u64, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("DELETE FROM reactions WHERE id = ?");
      let result = sqlx::query(sql.clone()).bind(id).execute(pool).await?;
      Ok(result.rows_affected())
    })
  }
}
