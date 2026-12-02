use crate::models::{ProviderKind, UsageSnapshot};
use reqwest::header::HeaderMap;
use serde_json::Value;
use std::time::{Duration, Instant};

fn header_u64(headers: &HeaderMap, name: &str) -> Option<u64> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
}

fn header_str(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

fn classify_status(code: u16) -> &'static str {
    match code {
        200..=299 => "healthy",
        429 => "rate_limited",
        401 | 403 => "invalid",
        _ => "error",
    }
}

/// Access the configured provider API using the user's API key and return
/// `(status_label, UsageSnapshot)`.
pub async fn probe_api_key(
    key_id: i64,
    provider: ProviderKind,
    secret_key: &str,
    base_url: Option<&str>,
) -> (String, UsageSnapshot) {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("ApiPulse/0.1")
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    let start = Instant::now();
    let req = match provider {
        ProviderKind::Openai => client
            .get("https://api.openai.com/v1/models")
            .bearer_auth(secret_key),
        ProviderKind::Anthropic => client
            .get("https://api.anthropic.com/v1/models")
            .header("x-api-key", secret_key)
            .header("anthropic-version", "2023-06-01"),
        ProviderKind::Gemini => client.get(format!(
            "https://generativelanguage.googleapis.com/v1beta/models?key={}",
            secret_key.trim()
        )),
        ProviderKind::Github => client
            .get("https://api.github.com/rate_limit")
            .bearer_auth(secret_key)
            .header("Accept", "application/vnd.github+json"),
        ProviderKind::Stripe => client
            .get("https://api.stripe.com/v1/balance")
            .bearer_auth(secret_key),
        ProviderKind::Cloudflare => client
            .get("https://api.cloudflare.com/client/v4/user/tokens/verify")
            .bearer_auth(secret_key),
        ProviderKind::Custom => {
            let url = base_url.unwrap_or("https://httpbin.org/status/200");
            client
                .get(url)
                .bearer_auth(secret_key)
                .header("x-api-key", secret_key)
        }
    };

    let res = req.send().await;
    let latency_ms = start.elapsed().as_millis() as u64;
    let checked_at = chrono::Utc::now().to_rfc3339();

    match res {
        Ok(resp) => {
            let code = resp.status().as_u16();
            let status_label = classify_status(code).to_string();
            let headers = resp.headers().clone();

            let mut rl_limit = header_u64(&headers, "x-ratelimit-limit")
                .or_else(|| header_u64(&headers, "x-ratelimit-limit-requests"))
                .or_else(|| header_u64(&headers, "anthropic-ratelimit-requests-limit"));
            let mut rl_rem = header_u64(&headers, "x-ratelimit-remaining")
                .or_else(|| header_u64(&headers, "x-ratelimit-remaining-requests"))
                .or_else(|| header_u64(&headers, "anthropic-ratelimit-requests-remaining"));
            let rl_reset = header_str(&headers, "x-ratelimit-reset")
                .or_else(|| header_str(&headers, "x-ratelimit-reset-requests"))
                .or_else(|| header_str(&headers, "anthropic-ratelimit-requests-reset"));

            let body_text = resp.text().await.unwrap_or_default();
            let json_val: Option<Value> = serde_json::from_str(&body_text).ok();

            let (quota_used_label, account_info, raw_summary) =
                extract_provider_details(provider, code, json_val.as_ref(), &mut rl_limit, &mut rl_rem);

            let snap = UsageSnapshot {
                id: 0,
                key_id,
                status_code: code,
                latency_ms,
                rate_limit_limit: rl_limit,
                rate_limit_remaining: rl_rem,
                rate_limit_reset: rl_reset,
                quota_used_label,
                account_info,
                raw_summary,
                checked_at,
            };
            (status_label, snap)
        }
        Err(err) => {
            let snap = UsageSnapshot {
                id: 0,
                key_id,
                status_code: 0,
                latency_ms,
                rate_limit_limit: None,
                rate_limit_remaining: None,
                rate_limit_reset: None,
                quota_used_label: None,
                account_info: None,
                raw_summary: format!("Request failed: {err}"),
                checked_at,
            };
            ("error".to_string(), snap)
        }
    }
}

fn extract_provider_details(
    provider: ProviderKind,
    code: u16,
    json: Option<&Value>,
    rl_limit: &mut Option<u64>,
    rl_rem: &mut Option<u64>,
) -> (Option<String>, Option<String>, String) {
    if code >= 400 {
        let msg = json
            .and_then(|v| v.get("error").and_then(|e| e.get("message")).or_else(|| v.get("message")))
            .and_then(|v| v.as_str())
            .unwrap_or("Authentication or endpoint error");
        return (None, None, format!("HTTP {code}: {msg}"));
    }

    match provider {
        ProviderKind::Github => {
            if let Some(core) = json.and_then(|v| v.get("resources")).and_then(|r| r.get("core")) {
                let limit = core.get("limit").and_then(|v| v.as_u64());
                let used = core.get("used").and_then(|v| v.as_u64());
                let rem = core.get("remaining").and_then(|v| v.as_u64());
                if limit.is_some() {
                    *rl_limit = limit;
                }
                if rem.is_some() {
                    *rl_rem = rem;
                }
                let label = format!("{} / {} core reqs", used.unwrap_or(0), limit.unwrap_or(0));
                return (Some(label.clone()), Some("GitHub REST API".into()), label);
            }
        }
        ProviderKind::Openai => {
            let count = json
                .and_then(|v| v.get("data"))
                .and_then(|d| d.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            let label = format!("{count} models accessible");
            return (Some(label.clone()), Some("OpenAI API".into()), label);
        }
        ProviderKind::Anthropic => {
            let count = json
                .and_then(|v| v.get("data"))
                .and_then(|d| d.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            let label = format!("{count} Claude models");
            return (Some(label.clone()), Some("Anthropic API".into()), label);
        }
        ProviderKind::Gemini => {
            let count = json
                .and_then(|v| v.get("models"))
                .and_then(|d| d.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            let label = format!("{count} Gemini models");
            return (Some(label.clone()), Some("Google Gemini API".into()), label);
        }
        ProviderKind::Stripe => {
            if let Some(avail) = json.and_then(|v| v.get("available")).and_then(|a| a.as_array()) {
                let summary: Vec<String> = avail
                    .iter()
                    .filter_map(|item| {
                        let amt = item.get("amount")?.as_i64()?;
                        let cur = item.get("currency")?.as_str()?.to_ascii_uppercase();
                        Some(format!("{:.2} {cur}", amt as f64 / 100.0))
                    })
                    .collect();
                let label = if summary.is_empty() {
                    "0.00 balance".into()
                } else {
                    summary.join(", ")
                };
                return (Some(label.clone()), Some("Stripe Balance".into()), label);
            }
        }
        ProviderKind::Cloudflare => {
            let status = json
                .and_then(|v| v.get("result"))
                .and_then(|r| r.get("status"))
                .and_then(|s| s.as_str())
                .unwrap_or("active");
            let label = format!("Token {status}");
            return (Some(label.clone()), Some("Cloudflare API".into()), label);
        }
        ProviderKind::Custom => {}
    }

    (
        Some(format!("HTTP {code} OK")),
        None,
        format!("Endpoint responded HTTP {code}"),
    )
}
