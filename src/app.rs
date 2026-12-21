use std::sync::Arc;

use axum::{
  Router,
  http::StatusCode,
  middleware::{self, from_extractor, from_extractor_with_state},
  response::{IntoResponse, Response},
  routing::{delete, get, patch, post},
};
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{
  domains::{
    Services,
    comment::{admin as comment_admin, handler as comment},
    identity::handler as identity,
    moderation::handler as moderation,
    rbac::handler as rbac,
    reaction::handler as reaction,
    site::handler as site,
    subscription::handler as subscription,
  },
  shared::{
    assets,
    db::DatabaseConnection,
    error::AppError,
    extractor::{OptionnalAuth, RemoteIp, RequireAuth},
    guest::ensure_guest_id,
    health,
  },
};

pub struct AppState {
  pub jwt_key: String,
  pub services: Services,
}

fn create_router(state: Arc<AppState>) -> Router {
  let public_routes = Router::new()
    .route("/health", get(health::health_check))
    .route("/auth/register", post(identity::register))
    .route("/auth/login", post(identity::login))
    .route("/auth/external/exchange", post(identity::external_exchange))
    .route(
      "/auth/oauth/providers",
      get(identity::list_public_oauth_providers),
    )
    .route("/auth/oauth/{provider}/start", get(identity::oauth_start))
    .route(
      "/auth/oauth/{provider}/callback",
      get(identity::oauth_callback),
    )
    .route("/sites/{id}/config", get(site::public_config))
    .route("/comments", post(comment::create).get(comment::list))
    .route("/comments/{id}/replies", get(comment::list_replies))
    .route("/reactions", post(reaction::upsert).get(reaction::list))
    .route_layer(from_extractor_with_state::<OptionnalAuth, Arc<AppState>>(
      state.clone(),
    ));

  let private_routes = Router::new()
    .route(
      "/users/me",
      get(identity::profile).patch(identity::update_profile),
    )
    .route("/comments/{id}", delete(comment::delete))
    .route("/comments/{id}/sticky", patch(comment::set_sticky))
    .route(
      "/comment-subscriptions",
      get(subscription::list).post(subscription::create),
    )
    .route("/comment-subscriptions/{id}", delete(subscription::delete))
    .route(
      "/sites",
      post(site::create).get(site::list).patch(site::update),
    )
    .route(
      "/admin/oauth/providers",
      get(identity::list_oauth_providers).post(identity::create_oauth_provider),
    )
    .route(
      "/admin/oauth/providers/{id}",
      patch(identity::update_oauth_provider),
    )
    .route(
      "/admin/moderation/providers",
      get(moderation::list_providers).post(moderation::create_provider),
    )
    .route(
      "/admin/moderation/providers/{id}",
      patch(moderation::update_provider),
    )
    .route("/admin/me/capabilities", get(rbac::me_capabilities))
    .route("/admin/users", get(identity::list_users))
    .route("/admin/rbac/roles", get(rbac::list_roles))
    .route(
      "/admin/rbac/roles/{id}/permissions",
      patch(rbac::replace_role_permissions),
    )
    .route("/admin/rbac/permissions", get(rbac::list_permissions))
    .route(
      "/admin/rbac/user-role-bindings",
      get(rbac::list_user_role_bindings).post(rbac::create_user_role_binding),
    )
    .route(
      "/admin/rbac/user-role-bindings/{id}",
      delete(rbac::delete_user_role_binding),
    )
    .route("/admin/comments", get(comment_admin::list_comments))
    .route(
      "/admin/comments/{id}",
      patch(comment_admin::update_comment_status),
    )
    .route_layer(from_extractor_with_state::<RequireAuth, Arc<AppState>>(
      Arc::clone(&state),
    ));

  let api_routes = Router::new()
    .merge(public_routes)
    .merge(private_routes)
    .route_layer(from_extractor::<RemoteIp>())
    .layer(middleware::from_fn(ensure_guest_id));

  Router::new()
    .route("/admin", get(assets::handle_admin_page))
    .route("/admin/", get(assets::handle_admin_page))
    .route("/static/client.js", get(assets::handle_client_js))
    .route("/static/admin.js", get(assets::handle_admin_js))
    .nest("/api", api_routes)
    .layer(ServiceBuilder::new().layer(TraceLayer::new_for_http()))
    .layer(middleware::map_response(common_error_interceptor))
    .layer(CorsLayer::permissive())
    .with_state(state)
}

async fn common_error_interceptor(res: Response) -> Response {
  let status = res.status();
  if status == StatusCode::METHOD_NOT_ALLOWED {
    let msg = "Method not allowed";
    return AppError::bad_request(msg.to_string()).into_response();
  }
  res
}

pub async fn app(conn: &'static DatabaseConnection, jwt_key: String) -> Result<Router, AppError> {
  let services = Services::new(conn);
  let state = Arc::new(AppState { jwt_key, services });
  state.services.rbac.bootstrap().await?;
  state.services.sites.preload_configs().await?;
  Ok(create_router(state))
}
