import React, { useEffect, useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  Bookmark as BookmarkIcon,
  Download,
  FileText,
  FolderOpen,
  Layers,
  Play,
  Radio,
  Search,
  Square,
  X,
} from "lucide-react";
import { TabState, useAppStore } from "./store";
import {
  Bookmark,
  HistogramBucket,
  IndexStats,
  LogLevel,
  PatternCluster,
  SearchMode,
  SearchStreamEvent,
  TabOpenResult,
} from "./types";
import { Histogram } from "./components/Histogram";
import { LogViewer } from "./components/LogViewer";
import { ClusterView } from "./components/ClusterView";

const ALL_LEVELS: LogLevel[] = ["trace", "debug", "info", "warn", "error", "fatal"];

export function App() {
  const {
    tabs,
    activeTabId,
    viewMode,
    recentFiles,
    addTab,
    removeTab,
    setActiveTab,
    setViewMode,
    setRecentFiles,
    updateTab,
    appendSearchHits,
  } = useAppStore();

  const [jumpTimeInput, setJumpTimeInput] = useState("");
  const [redactExport, setRedactExport] = useState(true);

  const activeTab = tabs.find((t) => t.tabId === activeTabId) ?? null;

  useEffect(() => {
    invoke<string[]>("list_recent_files")
      .then(setRecentFiles)
      .catch(() => {});
  }, [setRecentFiles]);

  const openLogPath = async (filePath: string) => {
    const progressChannel = new Channel<IndexStats>();
    let createdTabId = "";

    progressChannel.onmessage = (stats) => {
      if (createdTabId) {
        updateTab(createdTabId, { stats });
        if (stats.complete) {
          invoke<HistogramBucket[]>("get_histogram", {
            tabId: createdTabId,
            buckets: 60,
          })
            .then((histogram) => updateTab(createdTabId, { histogram }))
            .catch(() => {});
        }
      }
    };

    const res = await invoke<TabOpenResult>("open_file", {
      path: filePath,
      onProgress: progressChannel,
    });
    createdTabId = res.tab_id;

    const bookmarks = await invoke<Bookmark[]>("list_bookmarks", {
      filePath,
    }).catch(() => []);

    const name = filePath.split(/[/\\]/).pop() ?? filePath;
    const fmt =
      typeof res.info.detected_format === "string"
        ? res.info.detected_format
        : res.info.detected_format.custom;

    const newTab: TabState = {
      tabId: res.tab_id,
      path: filePath,
      name,
      format: fmt,
      stats: res.info.stats,
      following: false,
      histogram: [],
      clusters: [],
      bookmarks,
      searchQuery: "",
      searchMode: "query",
      caseSensitive: false,
      levelFilter: [],
      timeRange: null,
      searching: false,
      activeSearchId: null,
      searchHits: [],
      searchSummary: null,
      jumpToLine: null,
    };

    addTab(newTab);

    invoke<HistogramBucket[]>("get_histogram", { tabId: res.tab_id, buckets: 60 })
      .then((histogram) => updateTab(res.tab_id, { histogram }))
      .catch(() => {});
  };

  const handleOpenDialog = async () => {
    const selected = await open({
      multiple: false,
      filters: [
        {
          name: "Logs & Archives",
          extensions: ["log", "txt", "json", "jsonl", "gz", "zst", "zip", "tar", "tgz"],
        },
      ],
    });
    if (typeof selected === "string") {
      await openLogPath(selected);
    }
  };

  const handleCloseTab = async (tabId: string) => {
    await invoke("close_file", { tabId }).catch(() => {});
    removeTab(tabId);
  };

  const runSearch = async (tab: TabState, overrides?: Partial<TabState>) => {
    const t = { ...tab, ...overrides };
    if (
      t.searchQuery.trim() === "" &&
      t.levelFilter.length === 0 &&
      t.timeRange === null
    ) {
      updateTab(t.tabId, {
        searching: false,
        searchHits: [],
        searchSummary: null,
      });
      return;
    }

    const channel = new Channel<SearchStreamEvent>();
    updateTab(t.tabId, {
      searching: true,
      searchHits: [],
      searchSummary: null,
    });

    channel.onmessage = (ev) => {
      if (ev.type === "hits") {
        appendSearchHits(t.tabId, ev.hits);
      } else if (ev.type === "done") {
        updateTab(t.tabId, {
          searching: false,
          activeSearchId: null,
          searchSummary: ev.summary,
        });
      }
    };

    const searchId = await invoke<string>("start_search", {
      tabId: t.tabId,
      request: {
        query: t.searchQuery,
        mode: t.searchMode,
        case_sensitive: t.caseSensitive,
        levels: t.levelFilter,
        start_time_ms: t.timeRange ? t.timeRange[0] : null,
        end_time_ms: t.timeRange ? t.timeRange[1] : null,
        max_hits: 10000,
      },
      onEvent: channel,
    });
    updateTab(t.tabId, { activeSearchId: searchId });
  };

  const cancelActiveSearch = async (tab: TabState) => {
    if (tab.activeSearchId) {
      await invoke("cancel_search", { searchId: tab.activeSearchId }).catch(() => {});
    }
  };

  const toggleFollow = async (tab: TabState) => {
    const next = !tab.following;
    const channel = new Channel<IndexStats>();
    channel.onmessage = (stats) => {
      updateTab(tab.tabId, { stats, jumpToLine: Math.max(0, stats.total_lines - 1) });
    };
    await invoke("toggle_follow", {
      tabId: tab.tabId,
      enabled: next,
      onUpdate: channel,
    });
    updateTab(tab.tabId, { following: next });
  };

  const loadClusters = async (tab: TabState) => {
    setViewMode("clusters");
    const clusters = await invoke<PatternCluster[]>("get_clusters", {
      tabId: tab.tabId,
      maxLines: 50000,
      threshold: 0.5,
    });
    updateTab(tab.tabId, { clusters });
  };

  const handleJumpToTime = async (tab: TabState) => {
    if (!jumpTimeInput.trim()) return;
    const ln = await invoke<number | null>("jump_to_time", {
      tabId: tab.tabId,
      timeStr: jumpTimeInput.trim(),
    });
    if (ln !== null) {
      setViewMode("logs");
      updateTab(tab.tabId, { jumpToLine: ln });
    }
  };

  const handleExport = async (tab: TabState, format: "csv" | "jsonl") => {
    const outPath = await save({
      defaultPath: `${tab.name}.${format}`,
      filters: [{ name: format.toUpperCase(), extensions: [format] }],
    });
    if (!outPath) return;
    await invoke("export_filtered", {
      tabId: tab.tabId,
      outPath,
      format,
      query: tab.searchQuery,
      redact: redactExport,
    });
  };

  const handleToggleBookmark = async (tab: TabState, lineNumber: number) => {
    const exists = tab.bookmarks.some((b) => b.line_number === lineNumber);
    if (exists) {
      await invoke("remove_bookmark", { filePath: tab.path, lineNumber });
    } else {
      await invoke("add_bookmark", { filePath: tab.path, lineNumber, note: "" });
    }
    const bookmarks = await invoke<Bookmark[]>("list_bookmarks", {
      filePath: tab.path,
    });
    updateTab(tab.tabId, { bookmarks });
  };

  return (
    <div className="flex h-screen flex-col bg-slate-950 text-slate-100">
      {/* Top Bar & Tabs */}
      <header className="flex items-center gap-2 border-b border-slate-800 bg-slate-900 px-3 py-1.5">
        <div className="flex items-center gap-1.5 pr-2 font-semibold text-indigo-400">
          <FileText className="h-4 w-4" />
          <span className="text-sm tracking-tight">LogLens</span>
        </div>

        <button
          onClick={handleOpenDialog}
          className="flex items-center gap-1.5 rounded bg-indigo-600 px-2.5 py-1 text-xs font-medium text-white hover:bg-indigo-500"
        >
          <FolderOpen className="h-3.5 w-3.5" />
          Open Log
        </button>

        <div className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
          {tabs.map((t) => (
            <div
              key={t.tabId}
              onClick={() => setActiveTab(t.tabId)}
              className={`flex cursor-pointer items-center gap-2 rounded px-2.5 py-1 text-xs ${
                t.tabId === activeTabId
                  ? "bg-slate-800 text-slate-100 ring-1 ring-slate-700"
                  : "text-slate-400 hover:bg-slate-800/50"
              }`}
            >
              <span className="max-w-[160px] truncate">{t.name}</span>
              <span className="rounded bg-slate-950 px-1 text-[10px] text-slate-400">
                {t.format}
              </span>
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  handleCloseTab(t.tabId);
                }}
                className="text-slate-500 hover:text-slate-200"
              >
                <X className="h-3 w-3" />
              </button>
            </div>
          ))}
        </div>
      </header>

      {activeTab ? (
        <>
          {/* Search & Controls Toolbar */}
          <div className="flex flex-wrap items-center gap-2 border-b border-slate-800 bg-slate-900/60 px-3 py-2 text-xs">
            <div className="flex min-w-[280px] flex-1 items-center gap-1 rounded border border-slate-700 bg-slate-950 px-2 py-1">
              <Search className="h-3.5 w-3.5 text-slate-400" />
              <input
                value={activeTab.searchQuery}
                onChange={(e) =>
                  updateTab(activeTab.tabId, { searchQuery: e.target.value })
                }
                onKeyDown={(e) => e.key === "Enter" && runSearch(activeTab)}
                placeholder="Search (e.g. level:error AND service:auth NOT healthcheck)"
                className="w-full bg-transparent text-xs text-slate-100 outline-none placeholder:text-slate-500"
              />
              <select
                value={activeTab.searchMode}
                onChange={(e) =>
                  updateTab(activeTab.tabId, {
                    searchMode: e.target.value as SearchMode,
                  })
                }
                className="rounded bg-slate-800 px-1.5 py-0.5 text-[11px] text-slate-300 outline-none"
              >
                <option value="query">Query</option>
                <option value="plain">Plain</option>
                <option value="regex">Regex</option>
              </select>
              {activeTab.searching ? (
                <button
                  onClick={() => cancelActiveSearch(activeTab)}
                  className="flex items-center gap-1 rounded bg-rose-600/80 px-2 py-0.5 text-[11px] text-white"
                >
                  <Square className="h-3 w-3" /> Stop
                </button>
              ) : (
                <button
                  onClick={() => runSearch(activeTab)}
                  className="flex items-center gap-1 rounded bg-indigo-600 px-2 py-0.5 text-[11px] text-white hover:bg-indigo-500"
                >
                  <Play className="h-3 w-3" /> Run
                </button>
              )}
            </div>

            {/* Level Filter Pills */}
            <div className="flex items-center gap-1">
              {ALL_LEVELS.map((lvl) => {
                const active = activeTab.levelFilter.includes(lvl);
                return (
                  <button
                    key={lvl}
                    onClick={() => {
                      const next = active
                        ? activeTab.levelFilter.filter((l) => l !== lvl)
                        : [...activeTab.levelFilter, lvl];
                      updateTab(activeTab.tabId, { levelFilter: next });
                      runSearch(activeTab, { levelFilter: next });
                    }}
                    className={`rounded px-1.5 py-0.5 text-[10px] uppercase ${
                      active
                        ? "bg-indigo-600 text-white"
                        : "bg-slate-800 text-slate-400 hover:text-slate-200"
                    }`}
                  >
                    {lvl}
                  </button>
                );
              })}
            </div>

            {/* Jump to time */}
            <div className="flex items-center gap-1">
              <input
                value={jumpTimeInput}
                onChange={(e) => setJumpTimeInput(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && handleJumpToTime(activeTab)}
                placeholder="Jump ISO time..."
                className="w-36 rounded border border-slate-700 bg-slate-950 px-2 py-1 text-[11px] outline-none"
              />
            </div>

            {/* Mode & Actions */}
            <div className="flex items-center gap-1.5">
              <button
                onClick={() => setViewMode("logs")}
                className={`rounded px-2 py-1 ${
                  viewMode === "logs" ? "bg-slate-800 text-white" : "text-slate-400"
                }`}
              >
                Logs
              </button>
              <button
                onClick={() => loadClusters(activeTab)}
                className={`flex items-center gap-1 rounded px-2 py-1 ${
                  viewMode === "clusters"
                    ? "bg-slate-800 text-white"
                    : "text-slate-400"
                }`}
              >
                <Layers className="h-3.5 w-3.5" /> Patterns
              </button>
              <button
                onClick={() => setViewMode("bookmarks")}
                className={`flex items-center gap-1 rounded px-2 py-1 ${
                  viewMode === "bookmarks"
                    ? "bg-slate-800 text-white"
                    : "text-slate-400"
                }`}
              >
                <BookmarkIcon className="h-3.5 w-3.5" /> ({activeTab.bookmarks.length})
              </button>
              <button
                onClick={() => toggleFollow(activeTab)}
                className={`flex items-center gap-1 rounded px-2 py-1 ${
                  activeTab.following
                    ? "bg-emerald-600/30 text-emerald-300 ring-1 ring-emerald-500/50"
                    : "bg-slate-800 text-slate-400"
                }`}
              >
                <Radio className="h-3.5 w-3.5" /> Follow
              </button>
              <label className="flex items-center gap-1 text-[11px] text-slate-400">
                <input
                  type="checkbox"
                  checked={redactExport}
                  onChange={(e) => setRedactExport(e.target.checked)}
                />
                Redact
              </label>
              <button
                onClick={() => handleExport(activeTab, "jsonl")}
                className="flex items-center gap-1 rounded bg-slate-800 px-2 py-1 text-slate-300 hover:bg-slate-700"
                title="Export JSONL"
              >
                <Download className="h-3.5 w-3.5" /> JSONL
              </button>
              <button
                onClick={() => handleExport(activeTab, "csv")}
                className="flex items-center gap-1 rounded bg-slate-800 px-2 py-1 text-slate-300 hover:bg-slate-700"
                title="Export CSV"
              >
                <Download className="h-3.5 w-3.5" /> CSV
              </button>
            </div>
          </div>

          <Histogram
            buckets={activeTab.histogram}
            selectedRange={activeTab.timeRange}
            onSelectBucket={(b) => {
              const range: [number, number] = [b.start_ms, b.end_ms];
              updateTab(activeTab.tabId, { timeRange: range });
              runSearch(activeTab, { timeRange: range });
            }}
            onClearRange={() => {
              updateTab(activeTab.tabId, { timeRange: null });
              runSearch(activeTab, { timeRange: null });
            }}
          />

          {viewMode === "logs" && (
            <LogViewer
              tab={activeTab}
              onToggleBookmark={(ln) => handleToggleBookmark(activeTab, ln)}
            />
          )}
          {viewMode === "clusters" && (
            <ClusterView
              clusters={activeTab.clusters}
              onJumpToLine={(ln) => {
                setViewMode("logs");
                updateTab(activeTab.tabId, { jumpToLine: ln });
              }}
            />
          )}
          {viewMode === "bookmarks" && (
            <div className="min-h-0 flex-1 overflow-auto p-4">
              <h2 className="mb-3 text-sm font-semibold text-slate-200">
                Bookmarks ({activeTab.bookmarks.length})
              </h2>
              <div className="space-y-1.5">
                {activeTab.bookmarks.map((bm) => (
                  <div
                    key={bm.id}
                    onClick={() => {
                      setViewMode("logs");
                      updateTab(activeTab.tabId, { jumpToLine: bm.line_number });
                    }}
                    className="flex cursor-pointer items-center justify-between rounded border border-slate-800 bg-slate-900 px-3 py-2 text-xs hover:bg-slate-800"
                  >
                    <span className="font-mono text-amber-300">
                      Line #{bm.line_number + 1}
                    </span>
                    <span className="text-slate-400">{bm.created_at}</span>
                  </div>
                ))}
              </div>
            </div>
          )}

          {/* Status Footer */}
          <footer className="flex items-center justify-between border-t border-slate-800 bg-slate-900 px-3 py-1 text-[11px] text-slate-400">
            <div>
              {activeTab.stats.total_lines.toLocaleString()} lines |{" "}
              {(activeTab.stats.file_size / (1024 * 1024)).toFixed(2)} MiB |{" "}
              {activeTab.stats.complete ? "Indexed" : "Indexing in background..."}
            </div>
            <div>
              {activeTab.searchSummary
                ? `${activeTab.searchSummary.total_hits.toLocaleString()} hits${
                    activeTab.searchSummary.truncated ? " (truncated)" : ""
                  }`
                : "Local-only • Zero network telemetry"}
            </div>
          </footer>
        </>
      ) : (
        <main className="flex flex-1 flex-col items-center justify-center gap-4 p-8 text-center">
          <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-8 max-w-md">
            <FileText className="mx-auto mb-3 h-10 w-10 text-indigo-400" />
            <h1 className="mb-1 text-lg font-semibold">LogLens</h1>
            <p className="mb-4 text-xs text-slate-400">
              Open multi-GB logs locally with memory-mapped parallel indexing. Zero uploads, zero telemetry.
            </p>
            <button
              onClick={handleOpenDialog}
              className="rounded bg-indigo-600 px-4 py-2 text-xs font-medium text-white hover:bg-indigo-500"
            >
              Open Log File or Archive
            </button>
            {recentFiles.length > 0 && (
              <div className="mt-5 text-left">
                <div className="mb-1.5 text-[11px] font-semibold uppercase text-slate-500">
                  Recent Files
                </div>
                <div className="space-y-1">
                  {recentFiles.slice(0, 5).map((f) => (
                    <button
                      key={f}
                      onClick={() => openLogPath(f)}
                      className="block w-full truncate rounded bg-slate-950 px-2 py-1 text-left font-mono text-[11px] text-slate-300 hover:bg-slate-800"
                    >
                      {f}
                    </button>
                  ))}
                </div>
              </div>
            )}
          </div>
        </main>
      )}
    </div>
  );
}

export default App;
