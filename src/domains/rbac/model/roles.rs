use chrono::NaiveDateTime as DateTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
  pub id: i64,
  pub name: String,
  pub description: Option<String>,
  pub created_at: DateTime,
  pub updated_at: DateTime,
}
