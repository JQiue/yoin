use std::sync::Arc;

use axum::extract::{Path, Query, State};

use super::model::{CommentView, CreateCommentPayload, ListQueryString, SetStickyPayload};
use crate::{
  app::AppState,
  shared::{
    error::AppError,
    extractor::{AppJson, OptionnalAuth, RemoteIp, RequireAuth},
    guest::GuestId,
    pagination::PageResponse,
    response::ApiResponse,
  },
};

pub async fn create(
  State(state): State<Arc<AppState>>,
  optional_auth: OptionnalAuth,
  guest_id: GuestId,
  remote_ip: RemoteIp,
  AppJson(payload): AppJson<CreateCommentPayload>,
) -> Result<ApiResponse<CommentView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .comments
      .create_comment(
        optional_auth.user_id,
        Some(&guest_id.value),
        &remote_ip.ip,
        payload,
      )
      .await?,
  ))
}

fn actor_id(user_id: Option<i64>, guest_id: &str) -> Option<String> {
  match user_id {
    Some(id) => Some(id.to_string()),
    None => Some(guest_id.to_string()),
  }
}

pub async fn list(
  State(state): State<Arc<AppState>>,
  optional_auth: OptionnalAuth,
  guest_id: GuestId,
  Query(qs): Query<ListQueryString>,
) -> Result<ApiResponse<PageResponse<CommentView>>, AppError> {
  let mut page = state
    .services
    .comments
    .list_comments(optional_auth.user_id, Some(&guest_id.value), qs)
    .await?;
  let actor_id = actor_id(optional_auth.user_id, &guest_id.value);
  state
    .services
    .reactions
    .attach_comment_reactions(&mut page.items, actor_id.as_deref())
    .await?;
  Ok(ApiResponse::success(page))
}

pub async fn list_replies(
  State(state): State<Arc<AppState>>,
  optional_auth: OptionnalAuth,
  guest_id: GuestId,
  Path(id): Path<i64>,
  Query(qs): Query<ListQueryString>,
) -> Result<ApiResponse<PageResponse<CommentView>>, AppError> {
  let mut page = state
    .services
    .comments
    .list_replies(optional_auth.user_id, Some(&guest_id.value), id, qs)
    .await?;
  let actor_id = actor_id(optional_auth.user_id, &guest_id.value);
  state
    .services
    .reactions
    .attach_comment_reactions(&mut page.items, actor_id.as_deref())
    .await?;
  Ok(ApiResponse::success(page))
}

pub async fn delete(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  Path(id): Path<i64>,
) -> Result<ApiResponse<()>, AppError> {
  state
    .services
    .comments
    .delete_comment(require_auth.user_id, id)
    .await?;
  Ok(ApiResponse::success(()))
}

pub async fn set_sticky(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  Path(id): Path<i64>,
  AppJson(payload): AppJson<SetStickyPayload>,
) -> Result<ApiResponse<CommentView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .comments
      .set_comment_sticky(require_auth.user_id, id, payload.is_sticky)
      .await?,
  ))
}
