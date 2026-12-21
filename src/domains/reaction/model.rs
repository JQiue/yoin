use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub mod reactions;

pub use reactions::Model as Reaction;

#[derive(Debug, Deserialize)]
pub struct UpsertReactionPayload {
  pub site_id: i64,
  pub target_type: String,
  pub comment_id: Option<i64>,
  pub page_path: String,
  pub reaction: String,
}

#[derive(Debug, Deserialize)]
pub struct ListReactionsQuery {
  pub site_id: i64,
  pub target_type: String,
  pub comment_id: Option<i64>,
  pub page_path: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ReactionSummaryView {
  pub counts: BTreeMap<String, u64>,
  pub my_reaction: Option<String>,
}
