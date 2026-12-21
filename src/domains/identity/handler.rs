use std::sync::Arc;

use axum::{
  extract::{Path, Query, State},
  response::Html,
};
use helpers::jwt;
use serde::{Deserialize, Serialize};

use super::{
  model::{
    CreateOauthProviderPayload, ExternalExchangePayload, LoginPayload, OauthProviderView,
    OauthStartPayload, PublicOauthProviderView, RegisterPayload, UpdateOauthProviderPayload,
    UpdateProfilePayload, UserProfile, UserView, UserWithToken,
  },
  oauth_client::OauthService,
};
use crate::{
  app::AppState,
  shared::{
    error::AppError,
    extractor::{AppJson, RequireAuth},
    response::ApiResponse,
  },
};

pub async fn register(
  State(state): State<Arc<AppState>>,
  AppJson(payload): AppJson<RegisterPayload>,
) -> Result<ApiResponse<UserWithToken>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .identity
      .create_user_with_token(payload, &state.jwt_key)
      .await?,
  ))
}

pub async fn login(
  State(state): State<Arc<AppState>>,
  AppJson(payload): AppJson<LoginPayload>,
) -> Result<ApiResponse<UserWithToken>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .identity
      .login_user(payload, &state.jwt_key)
      .await?,
  ))
}

pub async fn external_exchange(
  State(state): State<Arc<AppState>>,
  AppJson(payload): AppJson<ExternalExchangePayload>,
) -> Result<ApiResponse<UserWithToken>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .identity
      .external_auth_exchange(payload, &state.jwt_key)
      .await?,
  ))
}

pub async fn profile(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
) -> Result<ApiResponse<UserProfile>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .identity
      .fetch_profile(require_auth.user_id)
      .await?,
  ))
}

pub async fn update_profile(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  AppJson(payload): AppJson<UpdateProfilePayload>,
) -> Result<ApiResponse<UserProfile>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .identity
      .update_user_profile(require_auth.user_id, payload)
      .await?,
  ))
}

pub async fn list_users(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
) -> Result<ApiResponse<Vec<UserView>>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .identity
      .list_users_for_admin(require_auth.user_id)
      .await?,
  ))
}

pub async fn list_oauth_providers(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
) -> Result<ApiResponse<Vec<OauthProviderView>>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .identity
      .list_oauth_providers(require_auth.user_id)
      .await?,
  ))
}

pub async fn create_oauth_provider(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  AppJson(payload): AppJson<CreateOauthProviderPayload>,
) -> Result<ApiResponse<OauthProviderView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .identity
      .create_oauth_provider(require_auth.user_id, payload)
      .await?,
  ))
}

pub async fn update_oauth_provider(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  Path(id): Path<i64>,
  AppJson(payload): AppJson<UpdateOauthProviderPayload>,
) -> Result<ApiResponse<OauthProviderView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .identity
      .update_oauth_provider(require_auth.user_id, id, payload)
      .await?,
  ))
}

#[derive(Debug, Serialize, Deserialize)]
struct OauthJWTClaims {
  provider: String,
}

pub async fn list_public_oauth_providers(
  State(state): State<Arc<AppState>>,
) -> Result<ApiResponse<Vec<PublicOauthProviderView>>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .identity
      .list_public_oauth_providers()
      .await?,
  ))
}

pub async fn oauth_start(
  State(state): State<Arc<AppState>>,
  Path(provider): Path<String>,
) -> Result<ApiResponse<OauthStartPayload>, AppError> {
  let provider_config = state
    .services
    .identity
    .get_oauth_provider_config(&provider)
    .await?;
  let payload = OauthJWTClaims {
    provider: provider.clone(),
  };
  let signed_state = jwt::sign(payload, &state.jwt_key, 180).unwrap();
  let mut oauth = OauthService::new(&provider)?;
  oauth.config.state = &signed_state;
  oauth.config.client_id = &provider_config.client_id;
  oauth.config.redirect_uri = &provider_config.redirect_uri;
  let auth_url = oauth.authorize_url()?;
  Ok(ApiResponse::success(OauthStartPayload { auth_url }))
}

#[derive(Debug, Deserialize)]
pub struct OauthCallbackQueryString {
  pub code: String,
  pub state: String,
}

pub async fn oauth_callback(
  State(state): State<Arc<AppState>>,
  Path(provider): Path<String>,
  Query(qs): Query<OauthCallbackQueryString>,
) -> Result<Html<String>, AppError> {
  let provider_config = state
    .services
    .identity
    .get_oauth_provider_config(&provider)
    .await?;
  let token_data = jwt::verify::<OauthJWTClaims>(&qs.state, &state.jwt_key)
    .map_err(|_| AppError::forbidden("token invalid or expired".to_string()))?;

  if token_data.claims.data.provider != provider {
    return Err(AppError::forbidden("oauth provider mismatch".to_string()));
  }

  let mut oauth = OauthService::new(&provider)?;
  oauth.config.client_id = &provider_config.client_id;
  oauth.config.client_secret = &provider_config.client_secret;
  oauth.config.redirect_uri = &provider_config.redirect_uri;
  oauth.config.code = &qs.code;
  let access_token = oauth.exchange_code()?;
  let profile = oauth.fetch_profile(access_token)?;
  let user = state
    .services
    .identity
    .login_or_register_oauth_user(&provider, profile, &state.jwt_key)
    .await?;
  Ok(Html(oauth_callback_page(&user)))
}

fn oauth_callback_page(user: &UserWithToken) -> String {
  let payload = serde_json::to_string(user)
    .unwrap_or_else(|_| "{}".to_string())
    .replace('<', "\\u003c");
  format!(
    r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <title>Yoin</title>
  </head>
  <body>
    <script type="application/json" id="yoin-oauth">{payload}</script>
    <script>
      (function () {{
        var node = document.getElementById("yoin-oauth");
        var payload = {{}};
        try {{
          payload = JSON.parse(node && node.textContent ? node.textContent : "{{}}");
        }} catch (error) {{}}
        if (window.opener) {{
          window.opener.postMessage({{ type: "yoin-oauth", payload: payload }}, "*");
        }}
        window.close();
      }})();
    </script>
    <p>Signed in. You can close this window.</p>
  </body>
</html>"#
  )
}
