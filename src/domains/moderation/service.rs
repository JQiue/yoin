use helpers::time::utc_now;
use migration::enums::CommentStatus;

use super::{
  constants::provider_kind,
  engine::{CommentModerator, LLMModerator, ModerationDecision, ModerationInput},
  model::{
    CreateModerationProviderPayload, ModerationProvider, ModerationProviderConfig,
    ModerationProviderView, UpdateModerationProviderPayload,
  },
  repository::{ModerationProviderCreateData, ModerationProviderUpdateData, ModerationRepository},
};
use crate::{
  domains::{
    rbac::{RbacService, permissions::codes::MODERATION_PROVIDER_MANAGE},
    site::SiteService,
  },
  shared::error::{AppError, ToAppError},
};

#[derive(Clone)]
pub struct ModerationService {
  repo: ModerationRepository,
  sites: SiteService,
  rbac: RbacService,
}

impl ModerationService {
  pub fn new(repo: ModerationRepository, sites: SiteService, rbac: RbacService) -> Self {
    Self { repo, sites, rbac }
  }

  pub async fn list_moderation_providers(
    &self,
    user_id: i64,
  ) -> Result<Vec<ModerationProviderView>, AppError> {
    self
      .rbac
      .require_global_permission(user_id, MODERATION_PROVIDER_MANAGE)
      .await?;
    let providers = self
      .repo
      .moderation_provider()
      .find_all()
      .await
      .with_op("find all moderation providers")?;
    Ok(
      providers
        .into_iter()
        .map(ModerationProviderView::from_model)
        .collect(),
    )
  }

  pub async fn create_moderation_provider(
    &self,
    user_id: i64,
    payload: CreateModerationProviderPayload,
  ) -> Result<ModerationProviderView, AppError> {
    self
      .rbac
      .require_global_permission(user_id, MODERATION_PROVIDER_MANAGE)
      .await?;
    if !self.sites.site_exists(payload.site_id).await? {
      return Err(AppError::site_not_found("site not found".to_string()));
    }

    let provider = self
      .repo
      .moderation_provider()
      .create(ModerationProviderCreateData {
        site_id: payload.site_id,
        provider_kind: payload.provider_kind,
        enabled: payload.enabled,
        config: payload.config,
        datetime: utc_now().naive_utc(),
      })
      .await
      .with_op("insert moderation provider")?;
    Ok(ModerationProviderView::from_model(provider))
  }

  pub async fn update_moderation_provider(
    &self,
    user_id: i64,
    id: i64,
    payload: UpdateModerationProviderPayload,
  ) -> Result<ModerationProviderView, AppError> {
    self
      .rbac
      .require_global_permission(user_id, MODERATION_PROVIDER_MANAGE)
      .await?;
    self
      .repo
      .moderation_provider()
      .find_by_id(id)
      .await
      .with_op("find moderation provider")?
      .ok_or_else(|| {
        AppError::moderation_provider_not_found("moderation provider not found".to_string())
      })?;

    let provider = self
      .repo
      .moderation_provider()
      .update(ModerationProviderUpdateData {
        id,
        enabled: payload.enabled,
        config: payload.config,
        datetime: utc_now().naive_utc(),
      })
      .await
      .with_op("update moderation provider")?;
    Ok(ModerationProviderView::from_model(provider))
  }

  pub async fn find_enabled_provider(
    &self,
    site_id: i64,
  ) -> Result<Option<ModerationProvider>, AppError> {
    self
      .repo
      .moderation_provider()
      .find_enabled_by_site(site_id)
      .await
      .with_op("find enabled moderation provider")
  }

  pub async fn evaluate_comment(
    site_id: i64,
    config: ModerationProviderConfig,
    input: ModerationInput,
  ) -> CommentStatus {
    let provider_kind = match &config {
      ModerationProviderConfig::LLM { .. } => provider_kind::LLM,
      ModerationProviderConfig::AKISMET { .. } => provider_kind::AKISMET,
    };
    match config {
      ModerationProviderConfig::LLM {
        model,
        api_base,
        api_key,
        rule,
      } => match LLMModerator::new(api_base, api_key, model, Some(rule))
        .check(input)
        .await
      {
        Ok(result) => {
          tracing::info!(
            provider = result.provider,
            ?result.decision,
            score = ?result.score,
            reason = ?result.reason,
            "comment moderation result"
          );
          match result.decision {
            ModerationDecision::Allow => CommentStatus::Approved,
            ModerationDecision::Review => CommentStatus::Pending,
            ModerationDecision::Reject => CommentStatus::Spam,
          }
        }
        Err(error) => {
          tracing::error!(?error, "comment moderation failed");
          CommentStatus::Pending
        }
      },
      ModerationProviderConfig::AKISMET { .. } => {
        tracing::warn!(
          site_id,
          provider = provider_kind,
          "akismet moderation provider configured but not implemented"
        );
        CommentStatus::Pending
      }
    }
  }
}
