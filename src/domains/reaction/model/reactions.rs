use chrono::NaiveDateTime as DateTime;

use crate::shared::enums::{ReactionActorType, ReactionTargetType};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
  pub id: i64,
  pub site_id: i64,
  pub target_type: ReactionTargetType,
  pub comment_id: Option<i64>,
  pub page_path: String,
  pub actor_type: ReactionActorType,
  pub actor_id: String,
  pub r#type: String,
  pub target_key: String,
  pub created_at: DateTime,
}
