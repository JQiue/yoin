use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct PageResponse<T> {
  pub items: Vec<T>,
  pub page_size: u64,
  pub page_offset: u64,
  pub total: u64,
  pub total_pages: u64,
}
