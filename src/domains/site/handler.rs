use std::sync::Arc;

use axum::extract::{Path, State};

use super::model::{CreateSitePayload, PublicSiteConfigView, SiteView, UpdateSitePayload};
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
) -> Result<ApiResponse<Vec<SiteView>>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .sites
      .list_sites(require_auth.user_id)
      .await?,
  ))
}

pub async fn public_config(
  State(state): State<Arc<AppState>>,
  Path(id): Path<i64>,
) -> Result<ApiResponse<PublicSiteConfigView>, AppError> {
  Ok(ApiResponse::success(
    state.services.sites.get_public_site_config(id).await?,
  ))
}

pub async fn create(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  AppJson(payload): AppJson<CreateSitePayload>,
) -> Result<ApiResponse<SiteView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .sites
      .create_site(require_auth.user_id, payload)
      .await?,
  ))
}

pub async fn update(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  AppJson(payload): AppJson<UpdateSitePayload>,
) -> Result<ApiResponse<SiteView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .sites
      .update_site(require_auth.user_id, payload)
      .await?,
  ))
}
