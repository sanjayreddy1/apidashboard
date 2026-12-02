import React, { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Activity,
  AlertTriangle,
  CheckCircle2,
  KeyRound,
  Plus,
  RefreshCw,
  ShieldAlert,
  Trash2,
  X,
} from "lucide-react";
import { ApiKeyRecord, DashboardSummary, ProviderKind, UsageSnapshot } from "./types";
import { Logo } from "./components/Logo";
import { AboutDownloadsPage } from "./components/AboutDownloadsPage";
import { DeveloperPage } from "./components/DeveloperPage";

const PROVIDERS: { value: ProviderKind; label: string }[] = [
  { value: "openai", label: "OpenAI" },
  { value: "anthropic", label: "Anthropic (Claude)" },
  { value: "gemini", label: "Google Gemini" },
  { value: "github", label: "GitHub" },
  { value: "stripe", label: "Stripe" },
  { value: "cloudflare", label: "Cloudflare" },
  { value: "custom", label: "Custom HTTP Endpoint" },
];

const STATUS_BADGE: Record<string, string> = {
  healthy: "bg-emerald-500/15 text-emerald-300 border-emerald-500/30",
  rate_limited: "bg-[#E87438]/15 text-[#E87438] border-[#E87438]/40",
  invalid: "bg-rose-500/15 text-rose-300 border-rose-500/30",
  error: "bg-rose-500/15 text-rose-300 border-rose-500/30",
  pending: "bg-[#8FA3C7]/15 text-[#8FA3C7] border-[#8FA3C7]/30",
};

type PageTab = "dashboard" | "about" | "developer";

export function App() {
  const [page, setPage] = useState<PageTab>("dashboard");
  const [keys, setKeys] = useState<ApiKeyRecord[]>([]);
  const [summary, setSummary] = useState<DashboardSummary>({
    total_keys: 0,
    healthy_keys: 0,
    rate_limited_keys: 0,
    error_keys: 0,
    total_checks: 0,
    avg_latency_ms: 0,
  });
  const [loading, setLoading] = useState(false);
  const [refreshingId, setRefreshingId] = useState<number | null>(null);
  const [showAdd, setShowAdd] = useState(false);
  const [selectedKey, setSelectedKey] = useState<ApiKeyRecord | null>(null);
  const [history, setHistory] = useState<UsageSnapshot[]>([]);

  // Form state
  const [name, setName] = useState("");
  const [provider, setProvider] = useState<ProviderKind>("openai");
  const [secretKey, setSecretKey] = useState("");
  const [baseUrl, setBaseUrl] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const loadDashboard = useCallback(async () => {
    const [k, s] = await Promise.all([
      invoke<ApiKeyRecord[]>("list_api_keys"),
      invoke<DashboardSummary>("get_dashboard_summary"),
    ]);
    setKeys(k);
    setSummary(s);
  }, []);

  useEffect(() => {
    loadDashboard().catch(() => {});
  }, [loadDashboard]);

  const handleAddKey = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !secretKey.trim()) return;
    setSubmitting(true);
    setErrorMsg(null);
    try {
      await invoke<ApiKeyRecord>("add_api_key", {
        name: name.trim(),
        provider,
        secretKey: secretKey.trim(),
        baseUrl: provider === "custom" ? baseUrl.trim() || null : null,
      });
      setName("");
      setSecretKey("");
      setBaseUrl("");
      setShowAdd(false);
      await loadDashboard();
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleRefreshOne = async (id: number) => {
    setRefreshingId(id);
    try {
      await invoke("refresh_key_usage", { keyId: id });
      await loadDashboard();
      if (selectedKey?.id === id) {
        const hist = await invoke<UsageSnapshot[]>("get_usage_history", { keyId: id });
        setHistory(hist);
      }
    } finally {
      setRefreshingId(null);
    }
  };

  const handleRefreshAll = async () => {
    setLoading(true);
    try {
      await invoke<ApiKeyRecord[]>("refresh_all_keys");
      await loadDashboard();
    } finally {
      setLoading(false);
    }
  };

  const handleDelete = async (id: number) => {
    await invoke("delete_api_key", { keyId: id });
    if (selectedKey?.id === id) {
      setSelectedKey(null);
      setHistory([]);
    }
    await loadDashboard();
  };

  const openHistory = async (rec: ApiKeyRecord) => {
    setSelectedKey(rec);
    const hist = await invoke<UsageSnapshot[]>("get_usage_history", { keyId: rec.id });
    setHistory(hist);
  };

  return (
    <div className="flex min-h-screen flex-col bg-[#0A0F1E] text-white">
      {/* Header */}
      <header className="flex flex-wrap items-center justify-between gap-4 border-b border-[#8FA3C7]/20 bg-[#0A0F1E]/95 px-6 py-3">
        <div className="flex items-center gap-6">
          <div className="flex items-center gap-2.5">
            <Logo className="h-9 w-9" />
            <div>
              <h1 className="text-sm font-bold tracking-tight text-white">ApiPulse</h1>
              <p className="text-[11px] text-[#8FA3C7]">
                API Key Management &amp; Live Usage
              </p>
            </div>
          </div>

          <nav className="flex items-center gap-1 rounded-lg border border-[#8FA3C7]/20 bg-[#0F162B] p-1 text-xs">
            <button
              onClick={() => setPage("dashboard")}
              className={`rounded-md px-3 py-1.5 font-medium transition-colors ${
                page === "dashboard"
                  ? "bg-[#E87438] text-[#0A0F1E]"
                  : "text-[#8FA3C7] hover:text-white"
              }`}
            >
              Dashboard
            </button>
            <button
              onClick={() => setPage("about")}
              className={`rounded-md px-3 py-1.5 font-medium transition-colors ${
                page === "about"
                  ? "bg-[#E87438] text-[#0A0F1E]"
                  : "text-[#8FA3C7] hover:text-white"
              }`}
            >
              About &amp; Downloads
            </button>
            <button
              onClick={() => setPage("developer")}
              className={`rounded-md px-3 py-1.5 font-medium transition-colors ${
                page === "developer"
                  ? "bg-[#E87438] text-[#0A0F1E]"
                  : "text-[#8FA3C7] hover:text-white"
              }`}
            >
              Developer
            </button>
          </nav>
        </div>

        {page === "dashboard" && (
          <div className="flex items-center gap-2">
            <button
              onClick={handleRefreshAll}
              disabled={loading || keys.length === 0}
              className="flex items-center gap-1.5 rounded-lg border border-[#8FA3C7]/30 bg-[#0F162B] px-3 py-1.5 text-xs font-medium text-[#8FA3C7] hover:border-[#8FA3C7] hover:text-white disabled:opacity-50"
            >
              <RefreshCw className={`h-3.5 w-3.5 ${loading ? "animate-spin" : ""}`} />
              Refresh All
            </button>
            <button
              onClick={() => setShowAdd(true)}
              className="flex items-center gap-1.5 rounded-lg bg-[#E87438] px-3.5 py-1.5 text-xs font-semibold text-[#0A0F1E] hover:opacity-90"
            >
              <Plus className="h-3.5 w-3.5" />
              Add API Key
            </button>
          </div>
        )}
      </header>

      <div className="flex-1">
        {page === "about" && (
          <AboutDownloadsPage onOpenDevPage={() => setPage("developer")} />
        )}

        {page === "developer" && <DeveloperPage />}

        {page === "dashboard" && (
          <main className="mx-auto w-full max-w-7xl space-y-6 p-6">
            {/* KPI Summary Cards */}
            <section className="grid grid-cols-2 gap-4 md:grid-cols-4">
              <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-4">
                <div className="flex items-center justify-between text-xs text-[#8FA3C7]">
                  <span>Total API Keys</span>
                  <KeyRound className="h-4 w-4 text-[#E87438]" />
                </div>
                <div className="mt-2 text-2xl font-bold text-white">{summary.total_keys}</div>
                <div className="mt-1 text-[11px] text-[#8FA3C7]/80">
                  {summary.total_checks} total usage probes
                </div>
              </div>

              <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-4">
                <div className="flex items-center justify-between text-xs text-[#8FA3C7]">
                  <span>Healthy Keys</span>
                  <CheckCircle2 className="h-4 w-4 text-emerald-400" />
                </div>
                <div className="mt-2 text-2xl font-bold text-emerald-400">
                  {summary.healthy_keys}
                </div>
                <div className="mt-1 text-[11px] text-[#8FA3C7]/80">Verified &amp; active</div>
              </div>

              <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-4">
                <div className="flex items-center justify-between text-xs text-[#8FA3C7]">
                  <span>Rate Limited / Errors</span>
                  <ShieldAlert className="h-4 w-4 text-[#E87438]" />
                </div>
                <div className="mt-2 text-2xl font-bold text-[#E87438]">
                  {summary.rate_limited_keys + summary.error_keys}
                </div>
                <div className="mt-1 text-[11px] text-[#8FA3C7]/80">
                  {summary.rate_limited_keys} limited · {summary.error_keys} invalid/error
                </div>
              </div>

              <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-4">
                <div className="flex items-center justify-between text-xs text-[#8FA3C7]">
                  <span>Avg API Latency</span>
                  <Activity className="h-4 w-4 text-[#8FA3C7]" />
                </div>
                <div className="mt-2 text-2xl font-bold text-[#8FA3C7]">
                  {summary.avg_latency_ms} ms
                </div>
                <div className="mt-1 text-[11px] text-[#8FA3C7]/80">Across all endpoints</div>
              </div>
            </section>

            {/* All API Keys Dashboard */}
            <section className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B]">
              <div className="flex items-center justify-between border-b border-[#8FA3C7]/15 px-5 py-3">
                <h2 className="text-sm font-semibold text-white">Managed API Keys</h2>
                <span className="text-xs text-[#8FA3C7]">{keys.length} configured</span>
              </div>

              {keys.length === 0 ? (
                <div className="flex flex-col items-center justify-center gap-3 py-14 text-center">
                  <Logo className="h-12 w-12 opacity-90" />
                  <div>
                    <p className="text-sm font-medium text-white">No API keys added yet</p>
                    <p className="mt-1 max-w-md text-xs text-[#8FA3C7]">
                      Add an OpenAI, Anthropic, Gemini, GitHub, Stripe, Cloudflare, or custom key
                      to inspect live usage and rate limits.
                    </p>
                  </div>
                  <button
                    onClick={() => setShowAdd(true)}
                    className="mt-1 rounded-lg bg-[#E87438] px-4 py-2 text-xs font-semibold text-[#0A0F1E] hover:opacity-90"
                  >
                    Add Your First API Key
                  </button>
                </div>
              ) : (
                <div className="divide-y divide-[#8FA3C7]/15">
                  {keys.map((k) => {
                    const u = k.latest_usage;
                    const rlPct =
                      u?.rate_limit_limit && u?.rate_limit_remaining !== null
                        ? Math.round((u.rate_limit_remaining / u.rate_limit_limit) * 100)
                        : null;

                    return (
                      <div
                        key={k.id}
                        onClick={() => openHistory(k)}
                        className="flex cursor-pointer flex-wrap items-center justify-between gap-4 px-5 py-3.5 transition-colors hover:bg-[#0A0F1E]/60"
                      >
                        <div className="min-w-[220px] flex-1">
                          <div className="flex items-center gap-2">
                            <span className="font-medium text-white">{k.name}</span>
                            <span className="rounded bg-[#0A0F1E] px-2 py-0.5 text-[10px] uppercase tracking-wider text-[#8FA3C7]">
                              {k.provider}
                            </span>
                            <span
                              className={`rounded-full border px-2 py-0.5 text-[10px] font-medium uppercase ${
                                STATUS_BADGE[k.status] ?? STATUS_BADGE.pending
                              }`}
                            >
                              {k.status}
                            </span>
                          </div>
                          <div className="mt-1 flex items-center gap-3 font-mono text-xs text-[#8FA3C7]">
                            <span>{k.masked_key}</span>
                            {k.base_url && (
                              <span className="truncate text-[#8FA3C7]/70">{k.base_url}</span>
                            )}
                          </div>
                        </div>

                        {/* Usage & Rate Limit Info */}
                        <div className="min-w-[240px] flex-1 space-y-1 text-xs">
                          <div className="text-white">
                            {u?.quota_used_label ?? u?.raw_summary ?? "Pending first check"}
                          </div>
                          {rlPct !== null && u && (
                            <div className="flex items-center gap-2">
                              <div className="h-1.5 w-32 overflow-hidden rounded-full bg-[#0A0F1E]">
                                <div
                                  style={{ width: `${rlPct}%` }}
                                  className={`h-full ${
                                    rlPct > 30 ? "bg-[#8FA3C7]" : "bg-[#E87438]"
                                  }`}
                                />
                              </div>
                              <span className="text-[11px] text-[#8FA3C7]">
                                {u.rate_limit_remaining}/{u.rate_limit_limit} left
                              </span>
                            </div>
                          )}
                        </div>

                        {/* Latency & Actions */}
                        <div className="flex items-center gap-3 text-xs">
                          {u && (
                            <span className="rounded bg-[#0A0F1E] px-2 py-1 font-mono text-[11px] text-[#8FA3C7]">
                              HTTP {u.status_code} · {u.latency_ms}ms
                            </span>
                          )}
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleRefreshOne(k.id);
                            }}
                            className="rounded-lg border border-[#8FA3C7]/25 p-1.5 text-[#8FA3C7] hover:border-[#E87438] hover:text-white"
                            title="Refresh usage"
                          >
                            <RefreshCw
                              className={`h-3.5 w-3.5 ${
                                refreshingId === k.id ? "animate-spin" : ""
                              }`}
                            />
                          </button>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleDelete(k.id);
                            }}
                            className="rounded-lg border border-[#8FA3C7]/25 p-1.5 text-rose-400 hover:bg-rose-950/60"
                            title="Delete key"
                          >
                            <Trash2 className="h-3.5 w-3.5" />
                          </button>
                        </div>
                      </div>
                    );
                  })}
                </div>
              )}
            </section>

            {/* Usage History Drawer */}
            {selectedKey && (
              <section className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-5">
                <div className="mb-3 flex items-center justify-between">
                  <div>
                    <h3 className="text-sm font-semibold text-white">
                      Usage History — {selectedKey.name} ({selectedKey.provider})
                    </h3>
                    <p className="text-xs text-[#8FA3C7]">{selectedKey.masked_key}</p>
                  </div>
                  <button
                    onClick={() => setSelectedKey(null)}
                    className="text-[#8FA3C7] hover:text-white"
                  >
                    <X className="h-4 w-4" />
                  </button>
                </div>
                <div className="max-h-60 space-y-1.5 overflow-auto font-mono text-xs">
                  {history.map((h) => (
                    <div
                      key={h.id}
                      className="flex items-center justify-between rounded bg-[#0A0F1E] px-3 py-2"
                    >
                      <span className="text-[#8FA3C7]">{h.checked_at}</span>
                      <span className="text-white">{h.raw_summary}</span>
                      <span className="text-[#E87438]">
                        HTTP {h.status_code} · {h.latency_ms}ms
                      </span>
                    </div>
                  ))}
                </div>
              </section>
            )}
          </main>
        )}
      </div>

      {/* Footer */}
      <footer className="border-t border-[#8FA3C7]/15 bg-[#0A0F1E] px-6 py-3 text-[11px] text-[#8FA3C7]">
        <div className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-2">
          <span>
            ApiPulse · Developed by{" "}
            <button
              onClick={() => setPage("developer")}
              className="font-medium text-white hover:text-[#E87438]"
            >
              Sanjay Kumar
            </button>
          </span>
          <div className="flex items-center gap-4">
            <a
              href="https://sanjaykumard.vercel.app"
              target="_blank"
              rel="noreferrer"
              className="hover:text-[#E87438]"
            >
              sanjaykumard.vercel.app
            </a>
            <a href="mailto:sanjaykumar4112006@gmail.com" className="hover:text-[#E87438]">
              sanjaykumar4112006@gmail.com
            </a>
          </div>
        </div>
      </footer>

      {/* Add API Key Modal */}
      {showAdd && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4">
          <div className="w-full max-w-md rounded-xl border border-[#8FA3C7]/25 bg-[#0F162B] p-5 shadow-2xl">
            <div className="mb-4 flex items-center justify-between">
              <h2 className="text-sm font-semibold text-white">Add API Key</h2>
              <button
                onClick={() => setShowAdd(false)}
                className="text-[#8FA3C7] hover:text-white"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            {errorMsg && (
              <div className="mb-3 flex items-center gap-2 rounded bg-rose-950/60 p-2.5 text-xs text-rose-300">
                <AlertTriangle className="h-4 w-4 shrink-0" />
                <span>{errorMsg}</span>
              </div>
            )}

            <form onSubmit={handleAddKey} className="space-y-3 text-xs">
              <div>
                <label className="mb-1 block text-[#8FA3C7]">Label / Name</label>
                <input
                  required
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="e.g. Production OpenAI"
                  className="w-full rounded-lg border border-[#8FA3C7]/25 bg-[#0A0F1E] px-3 py-2 text-white outline-none focus:border-[#E87438]"
                />
              </div>

              <div>
                <label className="mb-1 block text-[#8FA3C7]">Provider</label>
                <select
                  value={provider}
                  onChange={(e) => setProvider(e.target.value as ProviderKind)}
                  className="w-full rounded-lg border border-[#8FA3C7]/25 bg-[#0A0F1E] px-3 py-2 text-white outline-none focus:border-[#E87438]"
                >
                  {PROVIDERS.map((p) => (
                    <option key={p.value} value={p.value}>
                      {p.label}
                    </option>
                  ))}
                </select>
              </div>

              {provider === "custom" && (
                <div>
                  <label className="mb-1 block text-[#8FA3C7]">Endpoint URL</label>
                  <input
                    required
                    value={baseUrl}
                    onChange={(e) => setBaseUrl(e.target.value)}
                    placeholder="https://api.example.com/v1/usage"
                    className="w-full rounded-lg border border-[#8FA3C7]/25 bg-[#0A0F1E] px-3 py-2 text-white outline-none focus:border-[#E87438]"
                  />
                </div>
              )}

              <div>
                <label className="mb-1 block text-[#8FA3C7]">API Key / Token</label>
                <input
                  required
                  type="password"
                  value={secretKey}
                  onChange={(e) => setSecretKey(e.target.value)}
                  placeholder="Paste API key..."
                  className="w-full rounded-lg border border-[#8FA3C7]/25 bg-[#0A0F1E] px-3 py-2 font-mono text-white outline-none focus:border-[#E87438]"
                />
              </div>

              <div className="flex justify-end gap-2 pt-2">
                <button
                  type="button"
                  onClick={() => setShowAdd(false)}
                  className="rounded-lg border border-[#8FA3C7]/25 px-3 py-1.5 text-[#8FA3C7] hover:bg-[#0A0F1E]"
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  disabled={submitting}
                  className="rounded-lg bg-[#E87438] px-4 py-1.5 font-semibold text-[#0A0F1E] hover:opacity-90 disabled:opacity-50"
                >
                  {submitting ? "Verifying & Adding..." : "Add & Check Usage"}
                </button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;
