pub mod comment;
pub mod identity;
pub mod moderation;
pub mod rbac;
pub mod reaction;
pub mod site;
pub mod subscription;

pub use comment::CommentService;
pub use identity::IdentityService;
pub use moderation::ModerationService;
pub use rbac::RbacService;
pub use reaction::ReactionService;
pub use site::SiteService;
pub use subscription::SubscriptionService;

use crate::shared::db::DatabaseConnection;

#[derive(Clone)]
pub struct Services {
  pub rbac: RbacService,
  pub sites: SiteService,
  pub identity: IdentityService,
  pub moderation: ModerationService,
  pub comments: CommentService,
  pub reactions: ReactionService,
  pub subscriptions: SubscriptionService,
}

impl Services {
  pub fn new(conn: &'static DatabaseConnection) -> Self {
    let rbac = RbacService::new(
      rbac::repository::RbacRepository::new(conn),
      identity::repository::UserRepository { conn },
      site::repository::SiteRepository { conn },
    );
    let sites = SiteService::new(site::repository::SiteRepository { conn }, rbac);
    let identity = IdentityService::new(
      identity::repository::IdentityRepository::new(conn),
      sites.clone(),
      rbac,
    );
    let moderation = ModerationService::new(
      moderation::repository::ModerationRepository::new(conn),
      sites.clone(),
      rbac,
    );
    let comments = CommentService::new(
      comment::repository::CommentRepository { conn },
      sites.clone(),
      rbac,
      identity.clone(),
      moderation.clone(),
    );
    let reactions = ReactionService::new(
      reaction::repository::ReactionRepository { conn },
      sites.clone(),
      comments.clone(),
    );
    let subscriptions = SubscriptionService;
    Self {
      rbac,
      sites,
      identity,
      moderation,
      comments,
      reactions,
      subscriptions,
    }
  }
}
