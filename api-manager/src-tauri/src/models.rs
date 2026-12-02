use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    Openai,
    Anthropic,
    Gemini,
    Github,
    Stripe,
    Cloudflare,
    Custom,
}

impl ProviderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Openai => "openai",
            Self::Anthropic => "anthropic",
            Self::Gemini => "gemini",
            Self::Github => "github",
            Self::Stripe => "stripe",
            Self::Cloudflare => "cloudflare",
            Self::Custom => "custom",
        }
    }

    pub fn from_provider_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "openai" => Self::Openai,
            "anthropic" => Self::Anthropic,
            "gemini" => Self::Gemini,
            "github" => Self::Github,
            "stripe" => Self::Stripe,
            "cloudflare" => Self::Cloudflare,
            _ => Self::Custom,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSnapshot {
    pub id: i64,
    pub key_id: i64,
    pub status_code: u16,
    pub latency_ms: u64,
    pub rate_limit_limit: Option<u64>,
    pub rate_limit_remaining: Option<u64>,
    pub rate_limit_reset: Option<String>,
    pub quota_used_label: Option<String>,
    pub account_info: Option<String>,
    pub raw_summary: String,
    pub checked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyRecord {
    pub id: i64,
    pub name: String,
    pub provider: ProviderKind,
    pub masked_key: String,
    pub base_url: Option<String>,
    pub status: String,
    pub created_at: String,
    pub last_checked_at: Option<String>,
    pub latest_usage: Option<UsageSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub total_keys: usize,
    pub healthy_keys: usize,
    pub rate_limited_keys: usize,
    pub error_keys: usize,
    pub total_checks: u64,
    pub avg_latency_ms: u64,
}

pub fn mask_api_key(secret: &str) -> String {
    let trimmed = secret.trim();
    if trimmed.len() <= 8 {
        return "••••••••".to_string();
    }
    let prefix = &trimmed[..4];
    let suffix = &trimmed[trimmed.len() - 4..];
    format!("{prefix}••••{suffix}")
}
