use serde::{Deserialize, Serialize};

pub mod comment_subscriptions;

pub use comment_subscriptions::Model as CommentSubscription;

#[derive(Debug, Deserialize)]
pub struct CreateCommentSubscriptionPayload {
  pub site_id: i64,
  pub page_path: String,
  pub event_type: String,
}

#[derive(Debug, Serialize)]
pub struct CommentSubscriptionView {
  pub id: i64,
  pub site_id: i64,
  pub page_path: String,
  pub event_type: String,
}
