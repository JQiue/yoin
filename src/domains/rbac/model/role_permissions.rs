use chrono::NaiveDateTime as DateTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
  pub id: i64,
  pub role_id: i64,
  pub permission_id: i64,
  pub created_at: DateTime,
  pub updated_at: DateTime,
}
