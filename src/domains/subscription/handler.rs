use std::sync::Arc;

use axum::extract::{Path, State};

use super::model::{CommentSubscriptionView, CreateCommentSubscriptionPayload};
use crate::{
  app::AppState,
  shared::{
    error::AppError,
    extractor::{AppJson, RequireAuth},
    response::ApiResponse,
  },
};

pub async fn list(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
) -> Result<ApiResponse<Vec<CommentSubscriptionView>>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .subscriptions
      .list_comment_subscriptions(require_auth.user_id)
      .await?,
  ))
}

pub async fn create(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  AppJson(payload): AppJson<CreateCommentSubscriptionPayload>,
) -> Result<ApiResponse<CommentSubscriptionView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .subscriptions
      .create_comment_subscription(require_auth.user_id, payload)
      .await?,
  ))
}

pub async fn delete(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  Path(id): Path<i64>,
) -> Result<ApiResponse<()>, AppError> {
  state
    .services
    .subscriptions
    .delete_comment_subscription(require_auth.user_id, id)
    .await?;
  Ok(ApiResponse::success(()))
}
