use migration::enums::CommentStatus;
use serde::{Deserialize, Serialize};

use super::constants::{ANONYMOUS_AVATAR, ANONYMOUS_NICKNAME};
use crate::domains::reaction::model::ReactionSummaryView;

pub mod comments;

pub use comments::Model as Comment;

#[derive(Debug, Deserialize)]
pub struct CreateCommentPayload {
  pub site_id: i64,
  pub nickname: String,
  pub website: String,
  pub content: String,
  pub page_path: String,
  pub email: String,
  pub parent_id: Option<i64>,
  #[serde(default)]
  pub is_anonymous: bool,
  #[serde(default)]
  pub is_private: bool,
}

#[derive(Serialize, Deserialize)]
pub struct CommentView {
  pub id: i64,
  pub thread_id: Option<i64>,
  pub parent_id: Option<i64>,
  pub nickname: String,
  pub website: String,
  pub content: String,
  pub device: String,
  pub location: String,
  pub is_sticky: bool,
  pub is_anonymous: bool,
  pub is_private: bool,
  pub avatar: String,
  pub created_at: String,
  pub can_delete: bool,
  pub can_pin: bool,
  pub reactions: ReactionSummaryView,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub replies: Option<Vec<CommentView>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub has_more: Option<bool>,
}

impl CommentView {
  pub fn from_model(
    model: Comment,
    reveal_identity: bool,
    can_delete: bool,
    can_pin: bool,
  ) -> Self {
    let parser = pulldown_cmark::Parser::new(&model.content);
    let mut html_output = String::new();
    pulldown_cmark::html::push_html(&mut html_output, parser);
    let is_anonymous = model.is_anonymous;
    let (nickname, website, avatar) = if is_anonymous && !reveal_identity {
      (
        ANONYMOUS_NICKNAME.to_string(),
        String::new(),
        ANONYMOUS_AVATAR.to_string(),
      )
    } else {
      (model.nickname, model.website, model.avatar)
    };
    Self {
      id: model.id,
      thread_id: model.thread_id,
      parent_id: model.parent_id,
      nickname,
      website,
      content: html_output,
      avatar,
      device: model.device,
      location: model.location,
      is_sticky: model.is_sticky,
      is_anonymous,
      is_private: model.is_private,
      created_at: model.created_at.and_utc().to_rfc3339(),
      can_delete,
      can_pin,
      reactions: ReactionSummaryView::default(),
      replies: None,
      has_more: None,
    }
  }
}

#[derive(Serialize, Deserialize)]
pub struct CommentViewForAdmin {
  pub id: i64,
  pub thread_id: Option<i64>,
  pub parent_id: Option<i64>,
  pub nickname: String,
  pub website: String,
  pub content: String,
  pub device: String,
  pub location: String,
  pub is_sticky: bool,
  pub is_anonymous: bool,
  pub is_private: bool,
  pub avatar: String,
  pub created_at: String,
  pub updated_at: String,
  pub status: CommentStatus,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub replies: Option<Vec<CommentViewForAdmin>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub has_more: Option<bool>,
}

impl CommentViewForAdmin {
  pub fn from_model(model: Comment) -> Self {
    let parser = pulldown_cmark::Parser::new(&model.content);
    let mut html_output = String::new();
    pulldown_cmark::html::push_html(&mut html_output, parser);
    Self {
      id: model.id,
      thread_id: model.thread_id,
      parent_id: model.parent_id,
      nickname: model.nickname,
      website: model.website,
      content: html_output,
      avatar: model.avatar,
      device: model.device,
      location: model.location,
      is_sticky: model.is_sticky,
      is_anonymous: model.is_anonymous,
      is_private: model.is_private,
      status: model.status,
      created_at: model.created_at.and_utc().to_rfc3339(),
      updated_at: model.updated_at.and_utc().to_rfc3339(),
      replies: None,
      has_more: None,
    }
  }
}

#[derive(Debug, Deserialize)]
pub struct ListQueryString {
  pub site_id: i64,
  pub page_path: String,
  pub page_size: u64,
  pub page_offset: u64,
  pub sort: String,
}

#[derive(Debug, Deserialize)]
pub struct AdminListQueryString {
  pub site_id: i64,
  pub page_path: String,
  pub page_size: u64,
  pub page_offset: u64,
  pub sort: String,
  pub status: Option<CommentStatus>,
}

#[derive(Debug, Deserialize)]
pub struct SetStickyPayload {
  pub is_sticky: bool,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCommentStatusPayload {
  pub status: CommentStatus,
}
