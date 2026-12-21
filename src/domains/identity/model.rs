use serde::{Deserialize, Serialize};

pub mod oauth_providers;
pub mod user_identities;
pub mod users;

pub use oauth_providers::Model as OauthProvider;
pub use user_identities::Model as UserIdentity;
pub use users::Model as User;

#[derive(Deserialize)]
pub struct RegisterPayload {
  pub email: String,
  pub password: String,
  pub nickname: String,
  pub website: String,
}

#[derive(Deserialize)]
pub struct LoginPayload {
  pub email: String,
  pub password: String,
}

#[derive(Serialize)]
pub struct UserWithToken {
  pub token: String,
  #[serde(flatten)]
  pub user: UserProfile,
}

#[derive(Serialize)]
pub struct UserProfile {
  pub avatar: String,
  pub nickname: String,
  pub website: String,
  pub email: String,
}

#[derive(Deserialize)]
pub struct UpdateProfilePayload {
  pub nickname: Option<String>,
  pub avatar: Option<String>,
  pub website: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ExternalExchangePayload {
  pub provider: String,
  pub token: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateOauthProviderPayload {
  pub site_id: Option<i64>,
  pub provider_code: String,
  pub enabled: Option<bool>,
  pub client_id: String,
  pub client_secret: String,
  pub redirect_uri: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOauthProviderPayload {
  pub site_id: Option<Option<i64>>,
  pub enabled: Option<bool>,
  pub client_id: Option<String>,
  pub client_secret: Option<String>,
  pub redirect_uri: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct OauthProviderView {
  pub id: i64,
  pub site_id: Option<i64>,
  pub enabled: bool,
  pub provider_code: String,
  pub client_id: String,
  pub redirect_uri: String,
}

impl OauthProviderView {
  pub fn from_model(model: OauthProvider) -> Self {
    Self {
      id: model.id,
      site_id: model.site_id,
      enabled: model.enabled,
      provider_code: model.provider_code,
      client_id: model.client_id,
      redirect_uri: model.redirect_uri,
    }
  }
}

#[derive(Serialize)]
pub struct PublicOauthProviderView {
  pub provider_code: String,
}

#[derive(Serialize)]
pub struct OauthStartPayload {
  pub auth_url: String,
}

#[derive(Serialize)]
pub struct UserIdentityView {
  pub id: i64,
  pub provider: String,
  pub provider_user_id: String,
  pub email: Option<String>,
}

#[derive(Serialize)]
pub struct UserBindingSummaryView {
  pub id: i64,
  pub role_id: i64,
  pub role_name: Option<String>,
  pub scope_type: String,
  pub scope_id: Option<String>,
}

#[derive(Serialize)]
pub struct UserView {
  pub id: i64,
  pub nickname: String,
  pub email: String,
  pub website: String,
  pub avatar: String,
  pub created_at: String,
  pub identities: Vec<UserIdentityView>,
  pub role_bindings: Vec<UserBindingSummaryView>,
}
