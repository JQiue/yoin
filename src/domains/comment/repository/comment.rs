use sqlx::Row;

use crate::{
  domains::comment::model::comments,
  shared::{
    db::{UpdateResult, page_limit_offset, page_total_pages, parse_enum},
    enums::CommentStatus,
    time::DateTime,
  },
  with_db,
};

const VISIBILITY_CLAUSE: &str = "(? = TRUE OR is_private = FALSE \
  OR (is_private = TRUE AND user_id = ?) \
  OR (is_private = TRUE AND guest_id = ?))";

pub struct CommentCreateData {
  pub site_id: i64,
  pub user_id: Option<i64>,
  pub guest_id: Option<String>,
  pub thread_id: Option<i64>,
  pub parent_id: Option<i64>,
  pub nickname: String,
  pub page_path: String,
  pub website: String,
  pub avatar: String,
  pub content: String,
  pub email: String,
  pub device: String,
  pub location: String,
  pub is_sticky: bool,
  pub is_anonymous: bool,
  pub is_private: bool,
  pub status: CommentStatus,
  pub datetime: DateTime,
}

#[derive(Clone, Debug)]
pub struct CommentListVisibility {
  pub include_all_private: bool,
  pub viewer_user_id: Option<i64>,
  pub viewer_guest_id: Option<String>,
}

#[derive(Clone, Copy)]
pub struct CommentRepository {
  pub conn: &'static crate::shared::db::DatabaseConnection,
}

macro_rules! comment_from_row {
  ($row:expr) => {{
    let row = $row;
    Result::<comments::Model, sqlx::Error>::Ok(comments::Model {
      id: row.try_get("id")?,
      user_id: row.try_get("user_id")?,
      guest_id: row.try_get("guest_id")?,
      site_id: row.try_get("site_id")?,
      thread_id: row.try_get("thread_id")?,
      parent_id: row.try_get("parent_id")?,
      page_path: row.try_get("page_path")?,
      content: row.try_get("content")?,
      status: parse_enum(row.try_get("status")?, "comments.status")?,
      nickname: row.try_get("nickname")?,
      avatar: row.try_get("avatar")?,
      website: row.try_get("website")?,
      email: row.try_get("email")?,
      device: row.try_get("device")?,
      location: row.try_get("location")?,
      is_sticky: row.try_get("is_sticky")?,
      is_anonymous: row.try_get("is_anonymous")?,
      is_private: row.try_get("is_private")?,
      created_at: row.try_get("created_at")?,
      updated_at: row.try_get("updated_at")?,
      deleted_at: row.try_get("deleted_at")?,
    })
  }};
}

impl CommentRepository {
  pub async fn create(&self, data: CommentCreateData) -> Result<comments::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql_returning_id(
        "INSERT INTO comments \
         (site_id, user_id, guest_id, thread_id, parent_id, page_path, content, status, nickname, \
          avatar, website, email, device, location, is_sticky, is_anonymous, is_private, \
          created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
      );
      let id = if self.conn.returns_inserted_id() {
        let row = sqlx::query(sql.clone())
          .bind(data.site_id)
          .bind(data.user_id)
          .bind(data.guest_id.as_deref())
          .bind(data.thread_id)
          .bind(data.parent_id)
          .bind(&data.page_path)
          .bind(&data.content)
          .bind(data.status.as_str())
          .bind(&data.nickname)
          .bind(&data.avatar)
          .bind(&data.website)
          .bind(&data.email)
          .bind(&data.device)
          .bind(&data.location)
          .bind(data.is_sticky)
          .bind(data.is_anonymous)
          .bind(data.is_private)
          .bind(data.datetime)
          .bind(data.datetime)
          .fetch_one(pool)
          .await?;
        row.try_get::<i64, _>("id")?
      } else {
        let result = sqlx::query(sql.clone())
          .bind(data.site_id)
          .bind(data.user_id)
          .bind(data.guest_id.as_deref())
          .bind(data.thread_id)
          .bind(data.parent_id)
          .bind(&data.page_path)
          .bind(&data.content)
          .bind(data.status.as_str())
          .bind(&data.nickname)
          .bind(&data.avatar)
          .bind(&data.website)
          .bind(&data.email)
          .bind(&data.device)
          .bind(&data.location)
          .bind(data.is_sticky)
          .bind(data.is_anonymous)
          .bind(data.is_private)
          .bind(data.datetime)
          .bind(data.datetime)
          .execute(pool)
          .await?;
        crate::shared::db::inserted_id(&result)
      };
      Ok(comments::Model {
        id,
        user_id: data.user_id,
        guest_id: data.guest_id,
        site_id: data.site_id,
        thread_id: data.thread_id,
        parent_id: data.parent_id,
        page_path: data.page_path,
        content: data.content,
        status: data.status,
        nickname: data.nickname,
        avatar: data.avatar,
        website: data.website,
        email: data.email,
        device: data.device,
        location: data.location,
        is_sticky: data.is_sticky,
        is_anonymous: data.is_anonymous,
        is_private: data.is_private,
        created_at: data.datetime,
        updated_at: data.datetime,
        deleted_at: None,
      })
    })
  }

  pub async fn find_all_paged(
    &self,
    site_id: i64,
    page_path: Option<&str>,
    page_size: u64,
    page_offset: u64,
    sort: &str,
    status: Option<CommentStatus>,
  ) -> Result<(Vec<comments::Model>, u64, u64), sqlx::Error> {
    with_db!(self.conn, pool => {
      let page_path = page_path.filter(|path| !path.is_empty() && *path != "/");
      let status_str = status.as_ref().map(CommentStatus::as_str);
      let sort_dir = if sort == "created_asc" { "ASC" } else { "DESC" };
      let where_sql = "WHERE site_id = ? \
                       AND page_path = COALESCE(?, page_path) \
                       AND status = COALESCE(?, status)";

      let count_query = format!("SELECT COUNT(*) AS count FROM comments {where_sql}");
      let count_sql = self.conn.sql(&count_query);
      let count_row = sqlx::query(count_sql.clone())
        .bind(site_id)
        .bind(page_path)
        .bind(status_str)
        .fetch_one(pool)
        .await?;
      let total = count_row.try_get::<i64, _>("count")? as u64;

      let (limit, offset) = page_limit_offset(page_size, page_offset);
      let select_query = format!(
        "SELECT * FROM comments {where_sql} \
         ORDER BY created_at {sort_dir} LIMIT ? OFFSET ?"
      );
      let select_sql = self.conn.sql(&select_query);
      let rows = sqlx::query(select_sql.clone())
        .bind(site_id)
        .bind(page_path)
        .bind(status_str)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
      let items = rows
        .into_iter()
        .map(|row| comment_from_row!(row))
        .collect::<Result<Vec<_>, sqlx::Error>>()?;
      Ok((items, total, page_total_pages(total, page_size)))
    })
  }

  pub async fn find_by_id(&self, id: i64) -> Result<Option<comments::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("SELECT * FROM comments WHERE id = ? LIMIT 1");
      let row = sqlx::query(sql.clone()).bind(id).fetch_optional(pool).await?;
      row.map(|row| comment_from_row!(row)).transpose()
    })
  }

  pub async fn set_sticky(
    &self,
    comment: comments::Model,
    is_sticky: bool,
  ) -> Result<comments::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("UPDATE comments SET is_sticky = ?, updated_at = ? WHERE id = ?");
      sqlx::query(sql.clone())
        .bind(is_sticky)
        .bind(DateTime::now())
        .bind(comment.id)
        .execute(pool)
        .await?;
      let select_sql = self.conn.sql("SELECT * FROM comments WHERE id = ? LIMIT 1");
      let row = sqlx::query(select_sql.clone())
        .bind(comment.id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
      comment_from_row!(row)
    })
  }

  pub async fn find_roots_paged(
    &self,
    site_id: i64,
    page_path: &str,
    page_size: u64,
    page_offset: u64,
    sort: &str,
    visibility: &CommentListVisibility,
  ) -> Result<(Vec<comments::Model>, u64, u64), sqlx::Error> {
    with_db!(self.conn, pool => {
      let sort_dir = if sort == "created_asc" { "ASC" } else { "DESC" };
      let where_sql = format!(
        "WHERE site_id = ? AND page_path = ? AND status = 'approved' \
         AND parent_id IS NULL AND {VISIBILITY_CLAUSE}"
      );

      let count_query = format!("SELECT COUNT(*) AS count FROM comments {where_sql}");
      let count_sql = self.conn.sql(&count_query);
      let count_row = sqlx::query(count_sql.clone())
        .bind(site_id)
        .bind(page_path)
        .bind(visibility.include_all_private)
        .bind(visibility.viewer_user_id)
        .bind(visibility.viewer_guest_id.as_deref())
        .fetch_one(pool)
        .await?;
      let total = count_row.try_get::<i64, _>("count")? as u64;

      let (limit, offset) = page_limit_offset(page_size, page_offset);
      let select_query = format!(
        "SELECT * FROM comments {where_sql} \
         ORDER BY is_sticky DESC, created_at {sort_dir} LIMIT ? OFFSET ?"
      );
      let select_sql = self.conn.sql(&select_query);
      let rows = sqlx::query(select_sql.clone())
        .bind(site_id)
        .bind(page_path)
        .bind(visibility.include_all_private)
        .bind(visibility.viewer_user_id)
        .bind(visibility.viewer_guest_id.as_deref())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
      let items = rows
        .into_iter()
        .map(|row| comment_from_row!(row))
        .collect::<Result<Vec<_>, sqlx::Error>>()?;
      Ok((items, total, page_total_pages(total, page_size)))
    })
  }

  pub async fn find_preview_replies_by_thread_ids(
    &self,
    thread_ids: Vec<i64>,
    per_thread_limit: usize,
    visibility: &CommentListVisibility,
  ) -> Result<Vec<comments::Model>, sqlx::Error> {
    if thread_ids.is_empty() {
      return Ok(Vec::new());
    }

    with_db!(self.conn, pool => {
      let placeholders = vec!["?"; thread_ids.len()].join(", ");
      let query = format!(
        "SELECT * FROM comments WHERE thread_id IN ({placeholders}) \
         AND parent_id IS NOT NULL AND status = 'approved' AND {VISIBILITY_CLAUSE} \
         ORDER BY thread_id ASC, created_at ASC"
      );
      let sql = self.conn.sql(&query);
      let mut statement = sqlx::query(sql.clone());
      for thread_id in &thread_ids {
        statement = statement.bind(*thread_id);
      }
      let rows = statement
        .bind(visibility.include_all_private)
        .bind(visibility.viewer_user_id)
        .bind(visibility.viewer_guest_id.as_deref())
        .fetch_all(pool)
        .await?;

      let mut counts = std::collections::HashMap::<i64, usize>::new();
      let mut preview = Vec::new();
      let limit = per_thread_limit + 1;

      for row in rows {
        let comment = comment_from_row!(row)?;
        let Some(thread_id) = comment.thread_id else {
          continue;
        };
        let count = counts.entry(thread_id).or_insert(0);
        if *count < limit {
          preview.push(comment);
          *count += 1;
        }
      }

      Ok(preview)
    })
  }

  pub async fn find_thread_replies_paged(
    &self,
    thread_id: i64,
    site_id: i64,
    page_path: &str,
    page_size: u64,
    page_offset: u64,
    visibility: &CommentListVisibility,
  ) -> Result<(Vec<comments::Model>, u64, u64), sqlx::Error> {
    with_db!(self.conn, pool => {
      let where_sql = format!(
        "WHERE site_id = ? AND thread_id = ? AND page_path = ? \
         AND status = 'approved' AND {VISIBILITY_CLAUSE}"
      );
      let count_query = format!("SELECT COUNT(*) AS count FROM comments {where_sql}");
      let count_sql = self.conn.sql(&count_query);
      let count_row = sqlx::query(count_sql.clone())
        .bind(site_id)
        .bind(thread_id)
        .bind(page_path)
        .bind(visibility.include_all_private)
        .bind(visibility.viewer_user_id)
        .bind(visibility.viewer_guest_id.as_deref())
        .fetch_one(pool)
        .await?;
      let total = count_row.try_get::<i64, _>("count")? as u64;

      let (limit, offset) = page_limit_offset(page_size, page_offset);
      let select_query = format!(
        "SELECT * FROM comments {where_sql} \
         ORDER BY created_at ASC LIMIT ? OFFSET ?"
      );
      let select_sql = self.conn.sql(&select_query);
      let rows = sqlx::query(select_sql.clone())
        .bind(site_id)
        .bind(thread_id)
        .bind(page_path)
        .bind(visibility.include_all_private)
        .bind(visibility.viewer_user_id)
        .bind(visibility.viewer_guest_id.as_deref())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
      let items = rows
        .into_iter()
        .map(|row| comment_from_row!(row))
        .collect::<Result<Vec<_>, sqlx::Error>>()?;
      Ok((items, total, page_total_pages(total, page_size)))
    })
  }

  pub async fn find_pending(&self) -> Result<Vec<comments::Model>, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("SELECT * FROM comments WHERE status = 'pending'");
      let rows = sqlx::query(sql.clone()).fetch_all(pool).await?;
      rows
        .into_iter()
        .map(|row| comment_from_row!(row))
        .collect()
    })
  }

  pub async fn soft_delete(
    &self,
    comment: comments::Model,
  ) -> Result<comments::Model, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("UPDATE comments SET status = 'deleted', deleted_at = ? WHERE id = ?");
      sqlx::query(sql.clone())
        .bind(DateTime::now())
        .bind(comment.id)
        .execute(pool)
        .await?;
      let select_sql = self.conn.sql("SELECT * FROM comments WHERE id = ? LIMIT 1");
      let row = sqlx::query(select_sql.clone())
        .bind(comment.id)
        .fetch_optional(pool)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
      comment_from_row!(row)
    })
  }

  pub async fn soft_delete_thread(&self, root_id: i64) -> Result<UpdateResult, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql(
        "UPDATE comments SET status = 'deleted', deleted_at = ? \
         WHERE thread_id = ? OR id = ?",
      );
      let result = sqlx::query(sql.clone())
        .bind(DateTime::now())
        .bind(root_id)
        .bind(root_id)
        .execute(pool)
        .await?;
      Ok(UpdateResult {
        rows_affected: result.rows_affected(),
      })
    })
  }

  pub async fn update_status(
    &self,
    id: i64,
    status: CommentStatus,
  ) -> Result<UpdateResult, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self.conn.sql("UPDATE comments SET status = ? WHERE id = ?");
      let result = sqlx::query(sql.clone())
        .bind(status.as_str())
        .bind(id)
        .execute(pool)
        .await?;
      Ok(UpdateResult {
        rows_affected: result.rows_affected(),
      })
    })
  }

  pub async fn update_status_if_pending(
    &self,
    id: i64,
    status: CommentStatus,
  ) -> Result<UpdateResult, sqlx::Error> {
    with_db!(self.conn, pool => {
      let sql = self
        .conn
        .sql("UPDATE comments SET status = ? WHERE id = ? AND status = 'pending'");
      let result = sqlx::query(sql.clone())
        .bind(status.as_str())
        .bind(id)
        .execute(pool)
        .await?;
      Ok(UpdateResult {
        rows_affected: result.rows_affected(),
      })
    })
  }
}
