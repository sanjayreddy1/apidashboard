export type ProviderKind =
  | "openai"
  | "anthropic"
  | "gemini"
  | "github"
  | "stripe"
  | "cloudflare"
  | "custom";

export interface UsageSnapshot {
  id: number;
  key_id: number;
  status_code: number;
  latency_ms: number;
  rate_limit_limit: number | null;
  rate_limit_remaining: number | null;
  rate_limit_reset: string | null;
  quota_used_label: string | null;
  account_info: string | null;
  raw_summary: string;
  checked_at: string;
}

export interface ApiKeyRecord {
  id: number;
  name: string;
  provider: ProviderKind;
  masked_key: string;
  base_url: string | null;
  status: "healthy" | "rate_limited" | "invalid" | "error" | "pending";
  created_at: string;
  last_checked_at: string | null;
  latest_usage: UsageSnapshot | null;
}

export interface DashboardSummary {
  total_keys: number;
  healthy_keys: number;
  rate_limited_keys: number;
  error_keys: number;
  total_checks: number;
  avg_latency_ms: number;
}
