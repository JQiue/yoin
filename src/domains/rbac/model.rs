use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub mod permissions;
pub mod role_permissions;
pub mod roles;
pub mod user_role_bindings;

pub use permissions::Model as Permission;
pub use role_permissions::Model as RolePermission;
pub use roles::Model as Role;
pub use user_role_bindings::Model as UserRoleBinding;

#[derive(Serialize)]
pub struct AdminCapabilitiesView {
  pub global_permissions: Vec<String>,
  pub site_permissions: BTreeMap<String, Vec<String>>,
}

#[derive(Serialize)]
pub struct RoleView {
  pub id: i64,
  pub name: String,
  pub description: Option<String>,
  pub permission_names: Vec<String>,
}

#[derive(Serialize)]
pub struct PermissionView {
  pub id: i64,
  pub name: String,
  pub description: Option<String>,
}

#[derive(Serialize)]
pub struct UserRoleBindingView {
  pub id: i64,
  pub user_id: i64,
  pub role_id: i64,
  pub role_name: Option<String>,
  pub scope_type: String,
  pub scope_id: Option<String>,
  pub created_at: String,
  pub updated_at: String,
}

#[derive(Deserialize)]
pub struct ReplaceRolePermissionsPayload {
  pub permission_names: Vec<String>,
}

#[derive(Deserialize)]
pub struct CreateUserRoleBindingPayload {
  pub user_id: i64,
  pub role_id: i64,
  pub scope_type: String,
  pub scope_id: Option<String>,
}
