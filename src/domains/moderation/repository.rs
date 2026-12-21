pub mod moderation_provider;

pub use moderation_provider::{
  ModerationProviderCreateData, ModerationProviderRepository, ModerationProviderUpdateData,
};

use crate::shared::db::DatabaseConnection;

#[derive(Clone, Copy)]
pub struct ModerationRepository {
  pub conn: &'static DatabaseConnection,
}

impl ModerationRepository {
  pub fn new(conn: &'static DatabaseConnection) -> Self {
    Self { conn }
  }

  pub fn moderation_provider(&self) -> ModerationProviderRepository {
    ModerationProviderRepository { conn: self.conn }
  }
}
