use std::sync::Arc;

use axum::extract::{Path, State};

use super::model::{
  CreateModerationProviderPayload, ModerationProviderView, UpdateModerationProviderPayload,
};
use crate::{
  app::AppState,
  shared::{
    error::AppError,
    extractor::{AppJson, RequireAuth},
    response::ApiResponse,
  },
};

pub async fn list_providers(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
) -> Result<ApiResponse<Vec<ModerationProviderView>>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .moderation
      .list_moderation_providers(require_auth.user_id)
      .await?,
  ))
}

pub async fn create_provider(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  AppJson(payload): AppJson<CreateModerationProviderPayload>,
) -> Result<ApiResponse<ModerationProviderView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .moderation
      .create_moderation_provider(require_auth.user_id, payload)
      .await?,
  ))
}

pub async fn update_provider(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  Path(id): Path<i64>,
  AppJson(payload): AppJson<UpdateModerationProviderPayload>,
) -> Result<ApiResponse<ModerationProviderView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .moderation
      .update_moderation_provider(require_auth.user_id, id, payload)
      .await?,
  ))
}
