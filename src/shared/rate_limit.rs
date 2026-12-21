use std::{collections::HashMap, hash::Hash};

use jiff::Timestamp;
use tokio::sync::Mutex;

pub struct RateLimiter<T> {
  // TODO: There is no expiration clearance mechanism.
  // TODO: All rate-limit requests contend on one mutex; consider sharded locks under concurrency.
  cache: Mutex<HashMap<T, Timestamp>>,
}

impl<T> Default for RateLimiter<T> {
  fn default() -> Self {
    Self {
      cache: Default::default(),
    }
  }
}

impl<T: Eq + PartialEq + Hash> RateLimiter<T> {
  pub async fn check_rate_limit(&self, key: T, limit_seconds: i64) -> bool {
    let mut cache = self.cache.lock().await;
    let now = Timestamp::now();
    let Some(last_comment_time) = cache.get(&key) else {
      cache.insert(key, now);
      return false;
    };

    let elapsed = now.duration_since(*last_comment_time).as_secs_f64();
    if elapsed < limit_seconds as f64 {
      return true;
    }

    cache.insert(key, now);
    false
  }
}
