use std::sync::Arc;

use axum::extract::{Path, Query, State};

use super::model::{AdminListQueryString, CommentViewForAdmin, UpdateCommentStatusPayload};
use crate::{
  app::AppState,
  shared::{
    error::AppError,
    extractor::{AppJson, RequireAuth},
    pagination::PageResponse,
    response::ApiResponse,
  },
};

// FIXME: Cursor pagination
pub async fn list_comments(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  Query(qs): Query<AdminListQueryString>,
) -> Result<ApiResponse<PageResponse<CommentViewForAdmin>>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .comments
      .list_comments_for_admin(require_auth.user_id, qs)
      .await?,
  ))
}

pub async fn update_comment_status(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  Path(id): Path<i64>,
  payload: AppJson<UpdateCommentStatusPayload>,
) -> Result<ApiResponse<()>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .comments
      .update_comment_status_for_admin(require_auth.user_id, id, payload.0.status)
      .await?,
  ))
}
