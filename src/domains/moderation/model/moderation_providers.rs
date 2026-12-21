use chrono::NaiveDateTime as DateTime;
use serde::{Deserialize, Serialize};

use crate::shared::enums::ModerationProviderType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ModerationProviderConfig {
  LLM {
    model: String,
    api_base: String,
    api_key: String,
    #[serde(default)]
    rule: String,
  },
  AKISMET {
    api_key: String,
    blog_url: String,
  },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
  pub id: i64,
  pub site_id: i64,
  pub provider_kind: ModerationProviderType,
  pub enabled: bool,
  pub config: ModerationProviderConfig,
  pub created_at: DateTime,
  pub updated_at: DateTime,
}
