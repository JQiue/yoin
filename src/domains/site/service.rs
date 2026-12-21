use std::{
  collections::{BTreeSet, HashMap},
  sync::Arc,
};

use helpers::time::utc_now;
use tokio::sync::Mutex;

use super::{
  model::{CreateSitePayload, PublicSiteConfigView, SiteConfig, SiteView, UpdateSitePayload},
  repository::{SiteCreateData, SiteRepository, SiteUpdateData},
};
use crate::{
  domains::{
    rbac::{RbacService, permissions::codes::SITE_MANAGE},
    reaction::constants,
  },
  shared::error::{AppError, ToAppError},
};

#[derive(Clone)]
pub struct SiteService {
  repo: SiteRepository,
  rbac: RbacService,
  site_config: Arc<Mutex<HashMap<i64, SiteConfig>>>,
}

impl SiteService {
  pub fn new(repo: SiteRepository, rbac: RbacService) -> Self {
    Self {
      repo,
      rbac,
      site_config: Arc::new(Mutex::new(HashMap::new())),
    }
  }

  pub async fn preload_configs(&self) -> Result<(), AppError> {
    let sites = self.repo.find_all().await.with_op("get all sites")?;
    let mut cache = self.site_config.lock().await;
    cache.clear();
    for site in sites {
      cache.insert(site.id, site.config);
    }
    Ok(())
  }

  pub async fn get_site_config(&self, site_id: i64) -> Result<SiteConfig, AppError> {
    {
      let cache = self.site_config.lock().await;
      if let Some(config) = cache.get(&site_id) {
        return Ok(config.clone());
      }
    }

    tracing::info!("Cache miss for site {}, fetching from DB", site_id);
    let all_sites = self.repo.find_all().await.with_op("get all sites")?;
    let mut cache = self.site_config.lock().await;
    for site in all_sites {
      cache.insert(site.id, site.config);
    }

    cache
      .get(&site_id)
      .cloned()
      .ok_or_else(|| AppError::site_not_found("Site not found".to_string()))
  }

  pub async fn site_exists(&self, site_id: i64) -> Result<bool, AppError> {
    Ok(
      self
        .repo
        .find_by_id(site_id)
        .await
        .with_op("find site by id")?
        .is_some(),
    )
  }

  async fn update_cached_config(&self, site_id: i64, config: SiteConfig) {
    let mut cache = self.site_config.lock().await;
    cache.insert(site_id, config);
  }

  pub async fn create_default_site(
    &self,
    datetime: chrono::NaiveDateTime,
  ) -> Result<super::model::Site, AppError> {
    let site = self
      .repo
      .create_default(datetime)
      .await
      .with_op("create default site")?;
    self
      .update_cached_config(site.id, site.config.clone())
      .await;
    Ok(site)
  }

  fn normalize_site_config(config: SiteConfig) -> Result<SiteConfig, AppError> {
    let mut seen = BTreeSet::new();
    let mut allowed_reactions = Vec::with_capacity(config.allowed_reactions.len());
    for reaction_type in config.allowed_reactions {
      if !constants::is_globally_allowed(&reaction_type) {
        return Err(AppError::bad_request(format!(
          "invalid reaction: {reaction_type}"
        )));
      }
      if seen.insert(reaction_type.clone()) {
        allowed_reactions.push(reaction_type);
      }
    }
    Ok(SiteConfig {
      allowed_reactions,
      ..config
    })
  }

  pub async fn get_public_site_config(
    &self,
    site_id: i64,
  ) -> Result<PublicSiteConfigView, AppError> {
    let config = self.get_site_config(site_id).await?;
    Ok(PublicSiteConfigView {
      allow_anonymous: config.allow_anonymous,
      allow_private: config.allow_private,
      max_comment_length: config.max_comment_length,
      comment_limit_seconds: config.comment_limit_seconds,
      allowed_reactions: config.allowed_reactions,
    })
  }

  pub async fn list_sites(&self, user_id: i64) -> Result<Vec<SiteView>, AppError> {
    self
      .rbac
      .require_global_permission(user_id, SITE_MANAGE)
      .await?;
    let sites = self.repo.find_all().await.with_op("find all sites")?;
    Ok(
      sites
        .into_iter()
        .map(|site| SiteView {
          id: site.id,
          name: site.name,
          config: site.config,
          url: site.url,
        })
        .collect(),
    )
  }

  pub async fn create_site(
    &self,
    user_id: i64,
    payload: CreateSitePayload,
  ) -> Result<SiteView, AppError> {
    self
      .rbac
      .require_global_permission(user_id, SITE_MANAGE)
      .await?;
    let datetime = utc_now().naive_utc();
    let config = Self::normalize_site_config(payload.config)?;
    let site = self
      .repo
      .create(SiteCreateData {
        name: payload.name,
        url: payload.url,
        config,
        datetime,
      })
      .await
      .with_op("insert_site")?;
    self
      .update_cached_config(site.id, site.config.clone())
      .await;
    Ok(SiteView {
      id: site.id,
      name: site.name,
      config: site.config,
      url: site.url,
    })
  }

  pub async fn update_site(
    &self,
    user_id: i64,
    payload: UpdateSitePayload,
  ) -> Result<SiteView, AppError> {
    self
      .rbac
      .require_global_permission(user_id, SITE_MANAGE)
      .await?;
    let site = self
      .repo
      .find_by_id(payload.id)
      .await
      .with_op("find site by id")?
      .ok_or(AppError::site_not_found("Site not found".to_string()))?;
    let config = payload
      .config
      .map(Self::normalize_site_config)
      .transpose()?;
    let site = self
      .repo
      .update(SiteUpdateData {
        id: site.id,
        name: payload.name,
        url: payload.url,
        config,
        datetime: utc_now().naive_utc(),
      })
      .await
      .with_op("update site")?;
    self
      .update_cached_config(site.id, site.config.clone())
      .await;
    Ok(SiteView {
      id: site.id,
      name: site.name,
      config: site.config,
      url: site.url,
    })
  }
}
