use chrono::NaiveDateTime as DateTime;

use crate::shared::enums::CommentStatus;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
  pub id: i64,
  pub user_id: Option<i64>,
  pub guest_id: Option<String>,
  pub site_id: i64,
  pub thread_id: Option<i64>,
  pub parent_id: Option<i64>,
  pub page_path: String,
  pub content: String,
  pub status: CommentStatus,
  pub nickname: String,
  pub avatar: String,
  pub website: String,
  pub email: String,
  pub device: String,
  pub location: String,
  pub is_sticky: bool,
  pub is_anonymous: bool,
  pub is_private: bool,
  pub created_at: DateTime,
  pub updated_at: DateTime,
  pub deleted_at: Option<DateTime>,
}
