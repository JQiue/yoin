use chrono::NaiveDateTime as DateTime;

use crate::shared::enums::CommentSubscriptionEventType;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
  pub id: i64,
  pub site_id: i64,
  pub page_path: String,
  pub event_type: CommentSubscriptionEventType,
  pub user_id: Option<i64>,
  pub email: Option<String>,
  pub is_active: bool,
  pub created_at: DateTime,
  pub updated_at: DateTime,
}
