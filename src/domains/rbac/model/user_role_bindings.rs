use chrono::NaiveDateTime as DateTime;

use crate::shared::enums::UserRoleBindingScopeType;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
  pub id: i64,
  pub user_id: i64,
  pub role_id: i64,
  pub scope_type: UserRoleBindingScopeType,
  pub scope_id: Option<String>,
  pub created_at: DateTime,
  pub updated_at: DateTime,
}
