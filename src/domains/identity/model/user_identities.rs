use chrono::NaiveDateTime as DateTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
  pub id: i64,
  pub user_id: i64,
  pub provider: String,
  pub provider_user_id: String,
  pub email: Option<String>,
  pub profile: Option<serde_json::Value>,
  pub created_at: DateTime,
  pub updated_at: DateTime,
}
