use std::sync::Arc;

use axum::extract::{Path, State};

use super::model::{
  AdminCapabilitiesView, CreateUserRoleBindingPayload, PermissionView,
  ReplaceRolePermissionsPayload, RoleView, UserRoleBindingView,
};
use crate::{
  app::AppState,
  shared::{
    error::AppError,
    extractor::{AppJson, RequireAuth},
    response::ApiResponse,
  },
};

pub async fn me_capabilities(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
) -> Result<ApiResponse<AdminCapabilitiesView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .rbac
      .get_admin_capabilities(require_auth.user_id)
      .await?,
  ))
}

pub async fn list_roles(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
) -> Result<ApiResponse<Vec<RoleView>>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .rbac
      .list_roles_for_admin(require_auth.user_id)
      .await?,
  ))
}

pub async fn list_permissions(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
) -> Result<ApiResponse<Vec<PermissionView>>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .rbac
      .list_permissions_for_admin(require_auth.user_id)
      .await?,
  ))
}

pub async fn list_user_role_bindings(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
) -> Result<ApiResponse<Vec<UserRoleBindingView>>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .rbac
      .list_user_role_bindings_for_admin(require_auth.user_id)
      .await?,
  ))
}

pub async fn replace_role_permissions(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  Path(role_id): Path<i64>,
  AppJson(payload): AppJson<ReplaceRolePermissionsPayload>,
) -> Result<ApiResponse<RoleView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .rbac
      .replace_role_permissions_for_admin(require_auth.user_id, role_id, payload)
      .await?,
  ))
}

pub async fn create_user_role_binding(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  AppJson(payload): AppJson<CreateUserRoleBindingPayload>,
) -> Result<ApiResponse<UserRoleBindingView>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .rbac
      .create_user_role_binding_for_admin(require_auth.user_id, payload)
      .await?,
  ))
}

pub async fn delete_user_role_binding(
  State(state): State<Arc<AppState>>,
  require_auth: RequireAuth,
  Path(id): Path<i64>,
) -> Result<ApiResponse<()>, AppError> {
  Ok(ApiResponse::success(
    state
      .services
      .rbac
      .delete_user_role_binding_for_admin(require_auth.user_id, id)
      .await?,
  ))
}
