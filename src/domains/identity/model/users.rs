use chrono::NaiveDateTime as DateTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
  pub id: i64,
  pub nickname: String,
  pub password: String,
  pub email: String,
  pub avatar: String,
  pub website: String,
  pub created_at: DateTime,
  pub updated_at: DateTime,
}
