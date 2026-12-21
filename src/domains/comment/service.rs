use std::sync::Arc;

use helpers::time::utc_now;
use migration::enums::CommentStatus;

use super::{
  model::{
    AdminListQueryString, Comment, CommentView, CommentViewForAdmin, CreateCommentPayload,
    ListQueryString,
  },
  repository::{CommentCreateData, CommentListVisibility, CommentRepository},
};
use crate::{
  domains::{
    identity::IdentityService,
    moderation::{ModerationService, engine::ModerationInput},
    rbac::{
      RbacService,
      permissions::codes::{COMMENT_DELETE_ANY, COMMENT_MODERATE, SITE_MANAGE},
    },
    site::SiteService,
  },
  shared::{
    avatar::generate_avatar,
    error::{AppError, ToAppError},
    pagination::PageResponse,
    rate_limit::RateLimiter,
  },
};

#[derive(Hash, PartialEq, Eq, Clone, Debug)]
pub enum CommentRateLimitKey {
  UserId(i64),
  Ip(String),
}

#[derive(Clone)]
pub struct CommentService {
  repo: CommentRepository,
  sites: SiteService,
  rbac: RbacService,
  identity: IdentityService,
  moderation: ModerationService,
  rate_limiter: Arc<RateLimiter<(i64, CommentRateLimitKey)>>,
}

impl CommentService {
  pub fn new(
    repo: CommentRepository,
    sites: SiteService,
    rbac: RbacService,
    identity: IdentityService,
    moderation: ModerationService,
  ) -> Self {
    Self {
      repo,
      sites,
      rbac,
      identity,
      moderation,
      rate_limiter: Arc::new(RateLimiter::default()),
    }
  }

  async fn can_manage_site(&self, user_id: Option<i64>, site_id: i64) -> Result<bool, AppError> {
    match user_id {
      Some(id) => {
        self
          .rbac
          .has_site_permission(id, SITE_MANAGE, site_id)
          .await
      }
      None => Ok(false),
    }
  }

  fn can_delete_comment(comment: &Comment, user_id: Option<i64>) -> bool {
    matches!(
      (comment.user_id, user_id),
      (Some(author_id), Some(viewer_id)) if author_id == viewer_id
    )
  }

  fn is_comment_author(comment: &Comment, user_id: Option<i64>, guest_id: Option<&str>) -> bool {
    if let (Some(author_id), Some(viewer_id)) = (comment.user_id, user_id)
      && author_id == viewer_id
    {
      return true;
    }
    matches!(
      (comment.guest_id.as_deref(), guest_id),
      (Some(author_guest), Some(viewer_guest)) if author_guest == viewer_guest
    )
  }

  pub async fn can_see_private_comment(
    &self,
    comment: &Comment,
    user_id: Option<i64>,
    guest_id: Option<&str>,
  ) -> Result<bool, AppError> {
    if !comment.is_private {
      return Ok(true);
    }
    if Self::is_comment_author(comment, user_id, guest_id) {
      return Ok(true);
    }
    self.can_manage_site(user_id, comment.site_id).await
  }

  async fn comment_list_visibility(
    &self,
    user_id: Option<i64>,
    guest_id: Option<&str>,
    site_id: i64,
  ) -> Result<CommentListVisibility, AppError> {
    Ok(CommentListVisibility {
      include_all_private: self.can_manage_site(user_id, site_id).await?,
      viewer_user_id: user_id,
      viewer_guest_id: guest_id.filter(|id| !id.is_empty()).map(str::to_string),
    })
  }

  /// Validate that a comment is an eligible, visible target for a reaction.
  pub async fn ensure_comment_target_visible(
    &self,
    user_id: Option<i64>,
    guest_id: Option<&str>,
    site_id: i64,
    comment_id: i64,
    page_path: &str,
  ) -> Result<(), AppError> {
    let comment = self
      .repo
      .find_by_id(comment_id)
      .await
      .with_op("find comment by id")?
      .ok_or_else(|| AppError::comment_not_found("Comment not found".to_string()))?;

    if comment.site_id != site_id || comment.page_path != page_path {
      return Err(AppError::comment_not_found("Comment not found".to_string()));
    }
    if !matches!(comment.status, CommentStatus::Approved) {
      return Err(AppError::comment_not_found("Comment not found".to_string()));
    }
    if !self
      .can_see_private_comment(&comment, user_id, guest_id)
      .await?
    {
      return Err(AppError::comment_not_found("Comment not found".to_string()));
    }
    Ok(())
  }

  pub async fn create_comment(
    &self,
    user_id: Option<i64>,
    guest_id: Option<&str>,
    remote_ip: &str,
    payload: CreateCommentPayload,
  ) -> Result<CommentView, AppError> {
    let site_config = self.sites.get_site_config(payload.site_id).await?;
    let is_admin = match user_id {
      Some(id) => self.rbac.is_super_admin(id).await?,
      None => false,
    };
    if !is_admin {
      if payload.is_anonymous && !site_config.allow_anonymous {
        return Err(AppError::forbidden(
          "anonymous comments are not allowed".to_string(),
        ));
      }
      if payload.is_private && !site_config.allow_private {
        return Err(AppError::forbidden(
          "private comments are not allowed".to_string(),
        ));
      }

      let key = match user_id {
        Some(id) => (payload.site_id, CommentRateLimitKey::UserId(id)),
        None => (
          payload.site_id,
          CommentRateLimitKey::Ip(remote_ip.to_string()),
        ),
      };
      if self
        .rate_limiter
        .check_rate_limit(key, site_config.comment_limit_seconds)
        .await
      {
        return Err(AppError::bad_request(
          "The comment is too fast.".to_string(),
        ));
      }

      if payload.content.chars().count() > site_config.max_comment_length {
        return Err(AppError::bad_request("comment too long".to_string()));
      }
    }

    let thread_id = if let Some(parent_id) = payload.parent_id {
      let parent = self
        .repo
        .find_by_id(parent_id)
        .await
        .with_op("find comment by id")?
        .ok_or(AppError::comment_not_found("Comment not found".to_string()))?;

      if parent.site_id != payload.site_id || parent.page_path != payload.page_path {
        return Err(AppError::bad_request(
          "Parent comment does not belong to the current site or page".to_string(),
        ));
      }

      if matches!(parent.status, CommentStatus::Deleted | CommentStatus::Spam) {
        return Err(AppError::bad_request(
          "Parent comment is not available for reply".to_string(),
        ));
      }

      if !self
        .can_see_private_comment(&parent, user_id, guest_id)
        .await?
      {
        return Err(AppError::comment_not_found("Comment not found".to_string()));
      }

      Some(parent.thread_id.unwrap_or(parent.id))
    } else {
      None
    };

    let device = "unknown".to_string();
    let location = "unknown".to_string();
    let (nickname, avatar) = if let Some(user_id) = user_id {
      self.identity.user_display(user_id).await?
    } else {
      (payload.nickname, generate_avatar(&payload.email))
    };
    let moderation_provider = self
      .moderation
      .find_enabled_provider(payload.site_id)
      .await?;
    let initial_status = if moderation_provider.is_some() {
      CommentStatus::Pending
    } else {
      CommentStatus::Approved
    };
    let comment = self
      .repo
      .create(CommentCreateData {
        site_id: payload.site_id,
        user_id,
        guest_id: if user_id.is_none() {
          guest_id.filter(|id| !id.is_empty()).map(str::to_string)
        } else {
          None
        },
        thread_id,
        parent_id: payload.parent_id,
        nickname,
        page_path: payload.page_path,
        website: payload.website,
        content: payload.content.clone(),
        email: payload.email.clone(),
        avatar,
        device,
        status: initial_status,
        location,
        is_sticky: false,
        is_anonymous: payload.is_anonymous,
        is_private: payload.is_private,
        datetime: utc_now().naive_utc(),
      })
      .await
      .with_op("insert comment")?;

    if let Some(moderation_provider) = moderation_provider {
      let comment_repo = self.repo;
      let comment_id = comment.id;
      let site_id = moderation_provider.site_id;
      let moderation_input = ModerationInput {
        content: payload.content,
        email: payload.email,
      };
      tokio::spawn(async move {
        let status = ModerationService::evaluate_comment(
          site_id,
          moderation_provider.config,
          moderation_input,
        )
        .await;
        if let Err(e) = comment_repo
          .update_status_if_pending(comment_id, status)
          .await
          .with_op("update comment status")
        {
          tracing::error!(?e, "failed to update comment status");
        }
      });
    }

    let reveal_identity = self.can_manage_site(user_id, comment.site_id).await?;
    let can_delete = Self::can_delete_comment(&comment, user_id);
    let can_pin = reveal_identity && comment.parent_id.is_none();
    Ok(CommentView::from_model(
      comment,
      reveal_identity,
      can_delete,
      can_pin,
    ))
  }

  pub async fn list_comments(
    &self,
    user_id: Option<i64>,
    guest_id: Option<&str>,
    qs: ListQueryString,
  ) -> Result<PageResponse<CommentView>, AppError> {
    let visibility = self
      .comment_list_visibility(user_id, guest_id, qs.site_id)
      .await?;
    let reveal_identity = visibility.include_all_private;
    let (roots, total, total_pages) = self
      .repo
      .find_roots_paged(
        qs.site_id,
        &qs.page_path,
        qs.page_size,
        qs.page_offset,
        &qs.sort,
        &visibility,
      )
      .await
      .with_op("query comments")?;
    let root_ids: Vec<i64> = roots.iter().map(|c| c.id).collect();
    let reply_limit = 3;
    let preview_replies = self
      .repo
      .find_preview_replies_by_thread_ids(root_ids, reply_limit, &visibility)
      .await
      .with_op("find all replies by thread ids")?;
    let items: Vec<CommentView> = roots
      .into_iter()
      .map(|root| {
        let can_delete = Self::can_delete_comment(&root, user_id);
        let can_pin = reveal_identity;
        let mut view = CommentView::from_model(root, reveal_identity, can_delete, can_pin);
        let mut thread_replies: Vec<CommentView> = preview_replies
          .iter()
          .filter(|r| r.thread_id == Some(view.id))
          .map(|r| {
            let can_delete = Self::can_delete_comment(r, user_id);
            CommentView::from_model(r.clone(), reveal_identity, can_delete, false)
          })
          .collect();

        if thread_replies.len() > reply_limit {
          view.has_more = Some(true);
          thread_replies.truncate(reply_limit);
        } else {
          view.has_more = Some(false);
        }

        view.replies = if thread_replies.is_empty() {
          None
        } else {
          Some(thread_replies)
        };
        view
      })
      .collect();

    Ok(PageResponse {
      items,
      page_size: qs.page_size,
      page_offset: qs.page_offset,
      total_pages,
      total,
    })
  }

  pub async fn list_replies(
    &self,
    user_id: Option<i64>,
    guest_id: Option<&str>,
    id: i64,
    qs: ListQueryString,
  ) -> Result<PageResponse<CommentView>, AppError> {
    let visibility = self
      .comment_list_visibility(user_id, guest_id, qs.site_id)
      .await?;
    let reveal_identity = visibility.include_all_private;
    let (replies, total, total_pages) = self
      .repo
      .find_thread_replies_paged(
        id,
        qs.site_id,
        &qs.page_path,
        qs.page_size,
        qs.page_offset,
        &visibility,
      )
      .await
      .with_op("query replies")?;
    let items: Vec<CommentView> = replies
      .into_iter()
      .map(|comment| {
        let can_delete = Self::can_delete_comment(&comment, user_id);
        CommentView::from_model(comment, reveal_identity, can_delete, false)
      })
      .collect();
    Ok(PageResponse {
      items,
      page_size: qs.page_size,
      page_offset: qs.page_offset,
      total_pages,
      total,
    })
  }

  pub async fn delete_comment(&self, user_id: i64, id: i64) -> Result<(), AppError> {
    let comment = self
      .repo
      .find_by_id(id)
      .await
      .with_op("find comment by id")?
      .ok_or(AppError::comment_not_found("Comment not found".to_string()))?;

    if comment.user_id != Some(user_id) {
      return Err(AppError::forbidden(
        "You are not the owner of this comment".to_string(),
      ));
    }

    if comment.parent_id.is_none() {
      self
        .repo
        .soft_delete_thread(comment.id)
        .await
        .with_op("delete comment thread")?;
    } else {
      self
        .repo
        .soft_delete(comment)
        .await
        .with_op("delete comment")?;
    }

    Ok(())
  }

  pub async fn set_comment_sticky(
    &self,
    user_id: i64,
    id: i64,
    is_sticky: bool,
  ) -> Result<CommentView, AppError> {
    let comment = self
      .repo
      .find_by_id(id)
      .await
      .with_op("find comment by id")?
      .ok_or(AppError::comment_not_found("Comment not found".to_string()))?;

    if comment.parent_id.is_some() {
      return Err(AppError::bad_request(
        "only root comments can be pinned".to_string(),
      ));
    }

    if !self
      .rbac
      .has_site_permission(user_id, SITE_MANAGE, comment.site_id)
      .await?
    {
      return Err(AppError::forbidden(
        "you cannot pin comments on this site".to_string(),
      ));
    }

    let comment = self
      .repo
      .set_sticky(comment, is_sticky)
      .await
      .with_op("set comment sticky")?;
    let can_delete = Self::can_delete_comment(&comment, Some(user_id));
    Ok(CommentView::from_model(comment, true, can_delete, true))
  }

  pub async fn list_comments_for_admin(
    &self,
    user_id: i64,
    qs: AdminListQueryString,
  ) -> Result<PageResponse<CommentViewForAdmin>, AppError> {
    self
      .rbac
      .require_site_permission(user_id, COMMENT_MODERATE, qs.site_id)
      .await?;
    let page_path = qs.page_path.trim();
    let (replies, total, total_pages) = self
      .repo
      .find_all_paged(
        qs.site_id,
        Some(page_path),
        qs.page_size,
        qs.page_offset,
        &qs.sort,
        qs.status,
      )
      .await
      .with_op("query replies")?;
    let items = replies
      .into_iter()
      .map(CommentViewForAdmin::from_model)
      .collect();
    Ok(PageResponse {
      items,
      page_size: qs.page_size,
      page_offset: qs.page_offset,
      total,
      total_pages,
    })
  }

  pub async fn update_comment_status_for_admin(
    &self,
    user_id: i64,
    id: i64,
    status: CommentStatus,
  ) -> Result<(), AppError> {
    let comment = self
      .repo
      .find_by_id(id)
      .await
      .with_op("find comment by id")?
      .ok_or(AppError::comment_not_found("Comment not found".to_string()))?;
    self
      .rbac
      .require_site_permission(user_id, COMMENT_MODERATE, comment.site_id)
      .await?;
    self
      .repo
      .update_status(id, status)
      .await
      .with_op("update comment status")?;
    Ok(())
  }

  pub async fn delete_comment_for_admin(&self, user_id: i64, id: i64) -> Result<(), AppError> {
    let comment = self
      .repo
      .find_by_id(id)
      .await
      .with_op("find comment by id")?
      .ok_or(AppError::comment_not_found("Comment not found".to_string()))?;
    self
      .rbac
      .require_site_permission(user_id, COMMENT_DELETE_ANY, comment.site_id)
      .await?;

    if comment.parent_id.is_none() {
      self
        .repo
        .soft_delete_thread(comment.id)
        .await
        .with_op("delete comment thread")?;
    } else {
      self
        .repo
        .soft_delete(comment)
        .await
        .with_op("delete comment")?;
    }
    Ok(())
  }

  pub async fn list_pending_comments(&self) -> Result<Vec<CommentView>, AppError> {
    Ok(
      self
        .repo
        .find_pending()
        .await
        .with_op("find pending comments")?
        .into_iter()
        .map(|comment| CommentView::from_model(comment, true, false, false))
        .collect(),
    )
  }

  pub async fn approve_comment(&self, user_id: i64, id: i64) -> Result<(), AppError> {
    self
      .set_pending_comment_status(user_id, id, CommentStatus::Approved)
      .await
  }

  pub async fn reject_comment(&self, user_id: i64, id: i64) -> Result<(), AppError> {
    self
      .set_pending_comment_status(user_id, id, CommentStatus::Spam)
      .await
  }

  async fn set_pending_comment_status(
    &self,
    user_id: i64,
    id: i64,
    status: CommentStatus,
  ) -> Result<(), AppError> {
    let comment = self
      .repo
      .find_by_id(id)
      .await
      .with_op("find comment by id")?
      .ok_or(AppError::comment_not_found("Comment not found".to_string()))?;
    self
      .rbac
      .require_site_permission(user_id, COMMENT_MODERATE, comment.site_id)
      .await?;
    if comment.status != CommentStatus::Pending {
      return Err(AppError::bad_request(
        "only pending comments can be approved or rejected".to_string(),
      ));
    }
    self
      .repo
      .update_status(id, status)
      .await
      .with_op("update comment status")?;
    Ok(())
  }
}
