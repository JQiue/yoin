use serde::{Deserialize, Serialize};

use crate::shared::enums::ModerationProviderType;

pub mod moderation_providers;

pub use moderation_providers::{Model as ModerationProvider, ModerationProviderConfig};

#[derive(Debug, Serialize)]
pub struct ModerationProviderView {
  pub id: i64,
  pub site_id: i64,
  pub provider_kind: ModerationProviderType,
  pub enabled: bool,
  pub config: ModerationProviderConfig,
}

impl ModerationProviderView {
  pub fn from_model(model: ModerationProvider) -> Self {
    Self {
      id: model.id,
      site_id: model.site_id,
      provider_kind: model.provider_kind,
      enabled: model.enabled,
      config: model.config,
    }
  }
}

#[derive(Debug, Deserialize)]
pub struct CreateModerationProviderPayload {
  pub site_id: i64,
  pub provider_kind: ModerationProviderType,
  pub enabled: bool,
  pub config: ModerationProviderConfig,
}

#[derive(Debug, Deserialize)]
pub struct UpdateModerationProviderPayload {
  pub enabled: Option<bool>,
  pub config: Option<ModerationProviderConfig>,
}
