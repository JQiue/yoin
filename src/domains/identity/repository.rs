pub mod oauth_provider;
pub mod user;
pub mod user_identity;

pub use oauth_provider::{
  OauthProviderCreateData, OauthProviderRepository, OauthProviderUpdateData,
};
pub use user::{UserCreateData, UserRepository, UserUpdateData};
pub use user_identity::{UserIdentityCreateData, UserIdentityRepository, UserIdentityUpdateData};

use crate::shared::db::DatabaseConnection;

#[derive(Clone, Copy)]
pub struct IdentityRepository {
  pub conn: &'static DatabaseConnection,
}

impl IdentityRepository {
  pub fn new(conn: &'static DatabaseConnection) -> Self {
    Self { conn }
  }

  pub fn user(&self) -> UserRepository {
    UserRepository { conn: self.conn }
  }

  pub fn oauth_provider(&self) -> OauthProviderRepository {
    OauthProviderRepository { conn: self.conn }
  }

  pub fn user_identity(&self) -> UserIdentityRepository {
    UserIdentityRepository { conn: self.conn }
  }
}
