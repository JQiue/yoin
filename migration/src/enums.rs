use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

macro_rules! string_enum {
  ($name:ident { $($variant:ident => $value:literal),+ $(,)? }) => {
    impl $name {
      pub const fn as_str(&self) -> &'static str {
        match self {
          $(Self::$variant => $value),+
        }
      }
    }

    impl fmt::Display for $name {
      fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
      }
    }

    impl FromStr for $name {
      type Err = String;

      fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
          $($value => Ok(Self::$variant),)+
          _ => Err(format!("unknown {} value: {value}", stringify!($name))),
        }
      }
    }
  };
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CommentStatus {
  Pending,
  Approved,
  Spam,
  Deleted,
}

string_enum!(CommentStatus {
  Pending => "pending",
  Approved => "approved",
  Spam => "spam",
  Deleted => "deleted",
});

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReactionActorType {
  User,
  Guest,
}

string_enum!(ReactionActorType {
  User => "user",
  Guest => "guest",
});

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReactionTargetType {
  Comment,
  Page,
}

string_enum!(ReactionTargetType {
  Comment => "comment",
  Page => "page",
});

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CommentSubscriptionEventType {
  Reply,
  Mention,
}

string_enum!(CommentSubscriptionEventType {
  Reply => "reply",
  Mention => "mention",
});

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UserRoleBindingScopeType {
  Global,
  Site,
}

string_enum!(UserRoleBindingScopeType {
  Global => "global",
  Site => "site",
});

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModerationProviderType {
  LLM,
  AKISMET,
}

string_enum!(ModerationProviderType {
  LLM => "llm",
  AKISMET => "akismet",
});
