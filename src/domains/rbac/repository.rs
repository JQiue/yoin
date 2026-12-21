pub mod permission;
pub mod role;
pub mod role_permission;
pub mod user_role_binding;

pub use permission::{PermissionCreateData, PermissionRepository, PermissionUpdateData};
pub use role::{RoleCreateData, RoleRepository, RoleUpdateData};
pub use role_permission::{RolePermissionCreateData, RolePermissionRepository};
pub use user_role_binding::{
  UserRoleBindingCreateData, UserRoleBindingRepository, UserRoleBindingUpdateData,
};

use crate::shared::db::DatabaseConnection;

#[derive(Clone, Copy)]
pub struct RbacRepository {
  pub conn: &'static DatabaseConnection,
}

impl RbacRepository {
  pub fn new(conn: &'static DatabaseConnection) -> Self {
    Self { conn }
  }

  pub fn permission(&self) -> PermissionRepository {
    PermissionRepository { conn: self.conn }
  }

  pub fn role(&self) -> RoleRepository {
    RoleRepository { conn: self.conn }
  }

  pub fn role_permission(&self) -> RolePermissionRepository {
    RolePermissionRepository { conn: self.conn }
  }

  pub fn user_role_binding(&self) -> UserRoleBindingRepository {
    UserRoleBindingRepository { conn: self.conn }
  }
}
