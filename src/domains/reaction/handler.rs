use std::sync::Arc;

use axum::extract::{Query, State};

use super::model::{ListReactionsQuery, ReactionSummaryView, UpsertReactionPayload};
use crate::{
  app::AppState,
  shared::{
    error::AppError,
    extractor::{AppJson, OptionnalAuth},
    guest::GuestId,
    response::ApiResponse,
  },
};

pub async fn upsert(
  State(state): State<Arc<AppState>>,
  optional_auth: OptionnalAuth,
  guest_id: GuestId,
  AppJson(payload): AppJson<UpsertReactionPayload>,
) -> Result<ApiResponse<ReactionSummaryView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .reactions
      .upsert_reaction(optional_auth.user_id, Some(&guest_id.value), payload)
      .await?,
  ))
}

pub async fn list(
  State(state): State<Arc<AppState>>,
  optional_auth: OptionnalAuth,
  guest_id: GuestId,
  Query(qs): Query<ListReactionsQuery>,
) -> Result<ApiResponse<ReactionSummaryView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .reactions
      .list_reactions(optional_auth.user_id, Some(&guest_id.value), qs)
      .await?,
  ))
}
