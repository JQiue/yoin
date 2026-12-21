use serde::{Deserialize, Serialize};

pub mod sites;

pub use sites::{Model as Site, SiteConfig};

#[derive(Serialize)]
pub struct SiteView {
  pub id: i64,
  pub name: String,
  pub config: SiteConfig,
  pub url: String,
}

#[derive(Serialize)]
pub struct PublicSiteConfigView {
  pub allow_anonymous: bool,
  pub allow_private: bool,
  pub max_comment_length: usize,
  pub comment_limit_seconds: i64,
  pub allowed_reactions: Vec<String>,
}

#[derive(Deserialize)]
pub struct CreateSitePayload {
  pub name: String,
  pub url: String,
  pub config: SiteConfig,
}

#[derive(Deserialize)]
pub struct UpdateSitePayload {
  pub id: i64,
  pub name: Option<String>,
  pub url: Option<String>,
  pub config: Option<SiteConfig>,
}
