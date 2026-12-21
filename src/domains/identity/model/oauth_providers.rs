use chrono::NaiveDateTime as DateTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
  pub id: i64,
  pub site_id: Option<i64>,
  pub enabled: bool,
  pub provider_code: String,
  pub client_id: String,
  pub client_secret: String,
  pub redirect_uri: String,
  pub created_at: DateTime,
  pub updated_at: DateTime,
}
