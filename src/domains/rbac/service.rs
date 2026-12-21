use std::collections::{BTreeMap, BTreeSet, HashMap};

use helpers::time::utc_now;
use migration::enums::UserRoleBindingScopeType;

use super::{
  bootstrap::{bootstrap_rbac, ensure_super_admin_binding},
  model::{
    AdminCapabilitiesView, CreateUserRoleBindingPayload, PermissionView,
    ReplaceRolePermissionsPayload, RoleView, UserRoleBinding, UserRoleBindingView,
  },
  permissions::{codes::SITE_MANAGE, roles::SUPER_ADMIN},
  repository::{RbacRepository, RolePermissionCreateData, UserRoleBindingCreateData},
};
use crate::{
  domains::{identity::repository::UserRepository, site::repository::SiteRepository},
  shared::error::{AppError, ToAppError},
};

#[derive(Clone, Copy)]
pub struct RbacService {
  repo: RbacRepository,
  users: UserRepository,
  sites: SiteRepository,
}

impl RbacService {
  pub fn new(repo: RbacRepository, users: UserRepository, sites: SiteRepository) -> Self {
    Self { repo, users, sites }
  }

  pub async fn bootstrap(&self) -> Result<(), AppError> {
    bootstrap_rbac(&self.repo).await
  }

  /// Check whether `user_id` has `permission_name` for the given scope.
  pub async fn has_permission(
    &self,
    user_id: i64,
    permission_name: &str,
    scope_type: UserRoleBindingScopeType,
    scope_id: Option<&str>,
  ) -> Result<bool, AppError> {
    if self
      .users
      .find_by_id(user_id)
      .await
      .with_op("find user by id")?
      .is_none()
    {
      return Err(AppError::user_not_found("User not found".to_string()));
    }

    let permission = self
      .repo
      .permission()
      .find_by_name(permission_name)
      .await
      .with_op("find permission by name")?;

    let Some(permission) = permission else {
      return Ok(false);
    };

    let bindings = self
      .repo
      .user_role_binding()
      .find_all_by_user_and_scope(user_id, scope_type, scope_id)
      .await
      .with_op("find user role bindings by scope")?;

    for binding in bindings {
      let rp = self
        .repo
        .role_permission()
        .find_by_role_and_permission(binding.role_id, permission.id)
        .await
        .with_op("find role permission")?;

      if rp.is_some() {
        return Ok(true);
      }
    }

    Ok(false)
  }

  pub async fn require_permission(
    &self,
    user_id: i64,
    permission_name: &str,
    scope_type: UserRoleBindingScopeType,
    scope_id: Option<&str>,
  ) -> Result<(), AppError> {
    if !self
      .has_permission(user_id, permission_name, scope_type, scope_id)
      .await?
    {
      return Err(AppError::forbidden(format!(
        "Missing permission: {}",
        permission_name
      )));
    }

    Ok(())
  }

  pub async fn has_global_permission(
    &self,
    user_id: i64,
    permission_name: &str,
  ) -> Result<bool, AppError> {
    self
      .has_permission(
        user_id,
        permission_name,
        UserRoleBindingScopeType::Global,
        None,
      )
      .await
  }

  pub async fn require_global_permission(
    &self,
    user_id: i64,
    permission_name: &str,
  ) -> Result<(), AppError> {
    self
      .require_permission(
        user_id,
        permission_name,
        UserRoleBindingScopeType::Global,
        None,
      )
      .await
  }

  pub async fn has_site_permission(
    &self,
    user_id: i64,
    permission_name: &str,
    site_id: i64,
  ) -> Result<bool, AppError> {
    if self.has_global_permission(user_id, permission_name).await? {
      return Ok(true);
    }

    self
      .has_permission(
        user_id,
        permission_name,
        UserRoleBindingScopeType::Site,
        Some(&site_id.to_string()),
      )
      .await
  }

  pub async fn require_site_permission(
    &self,
    user_id: i64,
    permission_name: &str,
    site_id: i64,
  ) -> Result<(), AppError> {
    if !self
      .has_site_permission(user_id, permission_name, site_id)
      .await?
    {
      return Err(AppError::forbidden(format!(
        "Missing permission: {}",
        permission_name
      )));
    }
    Ok(())
  }

  /// Whether the user holds a global `super_admin` binding.
  pub async fn is_super_admin(&self, user_id: i64) -> Result<bool, AppError> {
    let role = self
      .repo
      .role()
      .find_by_name(SUPER_ADMIN)
      .await
      .with_op("find super admin role")?;
    let Some(role) = role else {
      return Ok(false);
    };
    let bindings = self
      .repo
      .user_role_binding()
      .find_all_by_user_and_scope(user_id, UserRoleBindingScopeType::Global, None)
      .await
      .with_op("find user global role bindings")?;
    Ok(bindings.iter().any(|binding| binding.role_id == role.id))
  }

  pub async fn ensure_super_admin_binding(&self, user_id: i64) -> Result<(), AppError> {
    ensure_super_admin_binding(&self.repo, user_id).await
  }

  pub async fn role_name_map(&self) -> Result<HashMap<i64, String>, AppError> {
    let roles = self
      .repo
      .role()
      .find_all()
      .await
      .with_op("find all roles")?;
    Ok(roles.into_iter().map(|role| (role.id, role.name)).collect())
  }

  pub async fn bindings_for_user(&self, user_id: i64) -> Result<Vec<UserRoleBinding>, AppError> {
    self
      .repo
      .user_role_binding()
      .find_all_by_user_id(user_id)
      .await
      .with_op("find user role bindings")
  }

  /// Get an admin user's capabilities.
  pub async fn get_admin_capabilities(
    &self,
    user_id: i64,
  ) -> Result<AdminCapabilitiesView, AppError> {
    let bindings = self
      .repo
      .user_role_binding()
      .find_all_by_user_id(user_id)
      .await
      .with_op("find user role bindings")?;

    let permissions = self
      .repo
      .permission()
      .find_all()
      .await
      .with_op("find all permissions")?;
    let permission_map: HashMap<i64, String> =
      permissions.into_iter().map(|p| (p.id, p.name)).collect();

    let mut global_permissions = BTreeSet::new();
    let mut site_permissions: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for binding in bindings {
      let role_permissions = self
        .repo
        .role_permission()
        .find_all_by_role_id(binding.role_id)
        .await
        .with_op("find role permissions by role id")?;

      for role_permission in role_permissions {
        let Some(permission_name) = permission_map.get(&role_permission.permission_id) else {
          continue;
        };

        match binding.scope_type {
          UserRoleBindingScopeType::Global => {
            global_permissions.insert(permission_name.clone());
          }
          UserRoleBindingScopeType::Site => {
            if let Some(scope_id) = binding.scope_id.as_ref() {
              site_permissions
                .entry(scope_id.clone())
                .or_default()
                .insert(permission_name.clone());
            }
          }
        }
      }
    }

    Ok(AdminCapabilitiesView {
      global_permissions: global_permissions.into_iter().collect(),
      site_permissions: site_permissions
        .into_iter()
        .map(|(site_id, permissions)| (site_id, permissions.into_iter().collect()))
        .collect(),
    })
  }

  pub async fn list_roles_for_admin(&self, user_id: i64) -> Result<Vec<RoleView>, AppError> {
    self.require_global_permission(user_id, SITE_MANAGE).await?;

    let roles = self
      .repo
      .role()
      .find_all()
      .await
      .with_op("find all roles")?;
    let permissions = self
      .repo
      .permission()
      .find_all()
      .await
      .with_op("find all permissions")?;
    let permission_map: HashMap<i64, String> =
      permissions.into_iter().map(|p| (p.id, p.name)).collect();

    let mut items = Vec::with_capacity(roles.len());
    for role in roles {
      let role_permissions = self
        .repo
        .role_permission()
        .find_all_by_role_id(role.id)
        .await
        .with_op("find role permissions by role id")?;
      let permission_names = role_permissions
        .into_iter()
        .filter_map(|rp| permission_map.get(&rp.permission_id).cloned())
        .collect();

      items.push(RoleView {
        id: role.id,
        name: role.name,
        description: role.description,
        permission_names,
      });
    }

    Ok(items)
  }

  pub async fn list_permissions_for_admin(
    &self,
    user_id: i64,
  ) -> Result<Vec<PermissionView>, AppError> {
    self.require_global_permission(user_id, SITE_MANAGE).await?;

    let permissions = self
      .repo
      .permission()
      .find_all()
      .await
      .with_op("find all permissions")?;

    Ok(
      permissions
        .into_iter()
        .map(|permission| PermissionView {
          id: permission.id,
          name: permission.name,
          description: permission.description,
        })
        .collect(),
    )
  }

  pub async fn list_user_role_bindings_for_admin(
    &self,
    user_id: i64,
  ) -> Result<Vec<UserRoleBindingView>, AppError> {
    self.require_global_permission(user_id, SITE_MANAGE).await?;

    let bindings = self
      .repo
      .user_role_binding()
      .find_all()
      .await
      .with_op("find all user role bindings")?;
    let role_map = self.role_name_map().await?;

    Ok(
      bindings
        .into_iter()
        .map(|binding| UserRoleBindingView {
          id: binding.id,
          user_id: binding.user_id,
          role_id: binding.role_id,
          role_name: role_map.get(&binding.role_id).cloned(),
          scope_type: match binding.scope_type {
            UserRoleBindingScopeType::Global => "global".to_string(),
            UserRoleBindingScopeType::Site => "site".to_string(),
          },
          scope_id: binding.scope_id,
          created_at: binding.created_at.and_utc().to_rfc3339(),
          updated_at: binding.updated_at.and_utc().to_rfc3339(),
        })
        .collect(),
    )
  }

  fn binding_scope_type(value: &str) -> Result<UserRoleBindingScopeType, AppError> {
    match value {
      "global" => Ok(UserRoleBindingScopeType::Global),
      "site" => Ok(UserRoleBindingScopeType::Site),
      _ => Err(AppError::bad_request("invalid scope_type".to_string())),
    }
  }

  fn binding_scope_label(scope_type: UserRoleBindingScopeType) -> String {
    match scope_type {
      UserRoleBindingScopeType::Global => "global".to_string(),
      UserRoleBindingScopeType::Site => "site".to_string(),
    }
  }

  async fn role_view_by_id(&self, role_id: i64) -> Result<RoleView, AppError> {
    let role = self
      .repo
      .role()
      .find_by_id(role_id)
      .await
      .with_op("find role by id")?
      .ok_or_else(|| AppError::bad_request("role not found".to_string()))?;
    let permissions = self
      .repo
      .permission()
      .find_all()
      .await
      .with_op("find all permissions")?;
    let permission_map: HashMap<i64, String> =
      permissions.into_iter().map(|p| (p.id, p.name)).collect();
    let role_permissions = self
      .repo
      .role_permission()
      .find_all_by_role_id(role.id)
      .await
      .with_op("find role permissions by role id")?;
    let permission_names = role_permissions
      .into_iter()
      .filter_map(|rp| permission_map.get(&rp.permission_id).cloned())
      .collect();
    Ok(RoleView {
      id: role.id,
      name: role.name,
      description: role.description,
      permission_names,
    })
  }

  async fn user_role_binding_view(
    &self,
    binding: UserRoleBinding,
  ) -> Result<UserRoleBindingView, AppError> {
    let role = self
      .repo
      .role()
      .find_by_id(binding.role_id)
      .await
      .with_op("find role by id")?;
    Ok(UserRoleBindingView {
      id: binding.id,
      user_id: binding.user_id,
      role_id: binding.role_id,
      role_name: role.map(|role| role.name),
      scope_type: Self::binding_scope_label(binding.scope_type),
      scope_id: binding.scope_id,
      created_at: binding.created_at.and_utc().to_rfc3339(),
      updated_at: binding.updated_at.and_utc().to_rfc3339(),
    })
  }

  async fn count_global_super_admin_bindings(&self) -> Result<usize, AppError> {
    let role = self
      .repo
      .role()
      .find_by_name(SUPER_ADMIN)
      .await
      .with_op("find super admin role")?
      .ok_or_else(|| AppError::Internal {
        msg: "super_admin role not initialized".to_string(),
        source: None,
      })?;
    let bindings = self
      .repo
      .user_role_binding()
      .find_all_by_role_and_scope(role.id, UserRoleBindingScopeType::Global, None)
      .await
      .with_op("find global super admin bindings")?;
    Ok(bindings.len())
  }

  pub async fn replace_role_permissions_for_admin(
    &self,
    user_id: i64,
    role_id: i64,
    payload: ReplaceRolePermissionsPayload,
  ) -> Result<RoleView, AppError> {
    self.require_global_permission(user_id, SITE_MANAGE).await?;

    let role = self
      .repo
      .role()
      .find_by_id(role_id)
      .await
      .with_op("find role by id")?
      .ok_or_else(|| AppError::bad_request("role not found".to_string()))?;

    let mut permission_ids = Vec::with_capacity(payload.permission_names.len());
    let mut seen = BTreeSet::new();
    for name in payload.permission_names {
      if !seen.insert(name.clone()) {
        continue;
      }
      let permission = self
        .repo
        .permission()
        .find_by_name(&name)
        .await
        .with_op("find permission by name")?
        .ok_or_else(|| AppError::bad_request(format!("unknown permission: {name}")))?;
      permission_ids.push(permission.id);
    }

    if role.name == SUPER_ADMIN {
      let site_manage = self
        .repo
        .permission()
        .find_by_name(SITE_MANAGE)
        .await
        .with_op("find site.manage permission")?
        .ok_or_else(|| AppError::Internal {
          msg: "site.manage permission not initialized".to_string(),
          source: None,
        })?;
      if !permission_ids.contains(&site_manage.id) {
        return Err(AppError::bad_request(
          "super_admin must keep site.manage".to_string(),
        ));
      }
    }

    self
      .repo
      .role_permission()
      .delete_by_role_id(role.id)
      .await
      .with_op("delete role permissions")?;

    let datetime = utc_now().naive_utc();
    for permission_id in permission_ids {
      self
        .repo
        .role_permission()
        .create(RolePermissionCreateData {
          role_id: role.id,
          permission_id,
          datetime,
        })
        .await
        .with_op("create role permission")?;
    }

    self.role_view_by_id(role.id).await
  }

  pub async fn create_user_role_binding_for_admin(
    &self,
    user_id: i64,
    payload: CreateUserRoleBindingPayload,
  ) -> Result<UserRoleBindingView, AppError> {
    self.require_global_permission(user_id, SITE_MANAGE).await?;

    let scope_type = Self::binding_scope_type(&payload.scope_type)?;
    let scope_id = match scope_type {
      UserRoleBindingScopeType::Global => {
        if payload.scope_id.is_some() {
          return Err(AppError::bad_request(
            "global bindings must not have scope_id".to_string(),
          ));
        }
        None
      }
      UserRoleBindingScopeType::Site => {
        let Some(scope_id) = payload.scope_id.filter(|value| !value.is_empty()) else {
          return Err(AppError::bad_request(
            "site bindings require scope_id".to_string(),
          ));
        };
        let site_id = scope_id
          .parse::<i64>()
          .map_err(|_| AppError::bad_request("invalid site scope_id".to_string()))?;
        if !self.site_exists(site_id).await? {
          return Err(AppError::site_not_found("Site not found".to_string()));
        }
        Some(scope_id)
      }
    };

    if !self.user_exists(payload.user_id).await? {
      return Err(AppError::user_not_found("User not found".to_string()));
    }
    self
      .repo
      .role()
      .find_by_id(payload.role_id)
      .await
      .with_op("find role by id")?
      .ok_or_else(|| AppError::bad_request("role not found".to_string()))?;

    let existing = self
      .repo
      .user_role_binding()
      .find_all_by_user_and_scope(payload.user_id, scope_type.clone(), scope_id.as_deref())
      .await
      .with_op("find user role bindings by scope")?;
    if existing
      .iter()
      .any(|binding| binding.role_id == payload.role_id)
    {
      return Err(AppError::bad_request(
        "role binding already exists".to_string(),
      ));
    }

    let binding = self
      .repo
      .user_role_binding()
      .create(UserRoleBindingCreateData {
        user_id: payload.user_id,
        role_id: payload.role_id,
        scope_type,
        scope_id,
        datetime: utc_now().naive_utc(),
      })
      .await
      .with_op("create user role binding")?;

    self.user_role_binding_view(binding).await
  }

  pub async fn delete_user_role_binding_for_admin(
    &self,
    user_id: i64,
    binding_id: i64,
  ) -> Result<(), AppError> {
    self.require_global_permission(user_id, SITE_MANAGE).await?;

    let binding = self
      .repo
      .user_role_binding()
      .find_by_id(binding_id)
      .await
      .with_op("find user role binding by id")?
      .ok_or_else(|| AppError::bad_request("role binding not found".to_string()))?;

    if binding.scope_type == UserRoleBindingScopeType::Global && binding.scope_id.is_none() {
      let role = self
        .repo
        .role()
        .find_by_id(binding.role_id)
        .await
        .with_op("find role by id")?;
      if role.is_some_and(|role| role.name == SUPER_ADMIN)
        && self.count_global_super_admin_bindings().await? <= 1
      {
        return Err(AppError::bad_request(
          "cannot remove the last global super_admin".to_string(),
        ));
      }
    }

    self
      .repo
      .user_role_binding()
      .delete_by_id(binding_id)
      .await
      .with_op("delete user role binding")?;
    Ok(())
  }

  async fn user_exists(&self, user_id: i64) -> Result<bool, AppError> {
    Ok(
      self
        .users
        .find_by_id(user_id)
        .await
        .with_op("find user by id")?
        .is_some(),
    )
  }

  async fn site_exists(&self, site_id: i64) -> Result<bool, AppError> {
    Ok(
      self
        .sites
        .find_by_id(site_id)
        .await
        .with_op("find site by id")?
        .is_some(),
    )
  }
}
