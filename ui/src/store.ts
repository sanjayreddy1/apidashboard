import { create } from "zustand";
import {
  Bookmark,
  HistogramBucket,
  IndexStats,
  LogLevel,
  PatternCluster,
  SearchHit,
  SearchMode,
  SearchSummary,
} from "./types";

export interface TabState {
  tabId: string;
  path: string;
  name: string;
  format: string;
  stats: IndexStats;
  following: boolean;
  histogram: HistogramBucket[];
  clusters: PatternCluster[];
  bookmarks: Bookmark[];
  searchQuery: string;
  searchMode: SearchMode;
  caseSensitive: boolean;
  levelFilter: LogLevel[];
  timeRange: [number, number] | null;
  searching: boolean;
  activeSearchId: string | null;
  searchHits: SearchHit[];
  searchSummary: SearchSummary | null;
  jumpToLine: number | null;
}

interface AppStore {
  tabs: TabState[];
  activeTabId: string | null;
  viewMode: "logs" | "clusters" | "bookmarks";
  recentFiles: string[];
  addTab: (tab: TabState) => void;
  removeTab: (tabId: string) => void;
  setActiveTab: (tabId: string) => void;
  setViewMode: (mode: "logs" | "clusters" | "bookmarks") => void;
  setRecentFiles: (files: string[]) => void;
  updateTab: (tabId: string, patch: Partial<TabState>) => void;
  appendSearchHits: (tabId: string, hits: SearchHit[]) => void;
}

export const useAppStore = create<AppStore>((set) => ({
  tabs: [],
  activeTabId: null,
  viewMode: "logs",
  recentFiles: [],
  addTab: (tab) =>
    set((s) => ({
      tabs: [...s.tabs, tab],
      activeTabId: tab.tabId,
    })),
  removeTab: (tabId) =>
    set((s) => {
      const next = s.tabs.filter((t) => t.tabId !== tabId);
      const active =
        s.activeTabId === tabId
          ? next[next.length - 1]?.tabId ?? null
          : s.activeTabId;
      return { tabs: next, activeTabId: active };
    }),
  setActiveTab: (tabId) => set({ activeTabId: tabId }),
  setViewMode: (viewMode) => set({ viewMode }),
  setRecentFiles: (recentFiles) => set({ recentFiles }),
  updateTab: (tabId, patch) =>
    set((s) => ({
      tabs: s.tabs.map((t) => (t.tabId === tabId ? { ...t, ...patch } : t)),
    })),
  appendSearchHits: (tabId, hits) =>
    set((s) => ({
      tabs: s.tabs.map((t) =>
        t.tabId === tabId
          ? { ...t, searchHits: [...t.searchHits, ...hits] }
          : t
      ),
    })),
}));
