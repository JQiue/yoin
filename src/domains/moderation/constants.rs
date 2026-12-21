pub mod provider_kind {
  pub const LLM: &str = "llm";
  pub const AKISMET: &str = "akismet";
}

pub const LLM_DEFAULT_PROMPT: &str = r#"You are a comment moderation system.
Review the user comment and return only JSON.

Rules:

score is a float between 0 and 1 where higher means more risky
decision must be one of: allow, review, reject
reject for obvious spam, scams, malicious links, abusive or illegal content
review for borderline, ambiguous, or uncertain content
allow for normal comments
{{rule}}

Return exactly:
{"decision":"allow|review|reject","reason":"short reason","score":0.0}"#;
