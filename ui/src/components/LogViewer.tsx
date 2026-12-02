import React, { useEffect, useMemo, useRef, useState } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { Bookmark as BookmarkIcon } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { LineView, LogLevel } from "../types";
import { TabState } from "../store";

interface Props {
  tab: TabState;
  onToggleBookmark: (lineNumber: number) => void;
}

const LEVEL_STYLES: Record<LogLevel, string> = {
  trace: "text-slate-400 bg-slate-800/70",
  debug: "text-cyan-300 bg-cyan-950/60",
  info: "text-emerald-300 bg-emerald-950/60",
  warn: "text-amber-300 bg-amber-950/70",
  error: "text-rose-300 bg-rose-950/80",
  fatal: "text-fuchsia-200 bg-fuchsia-950/90 font-semibold",
  unknown: "text-slate-400 bg-slate-800/40",
};

const PAGE_SIZE = 200;

export const LogViewer: React.FC<Props> = ({ tab, onToggleBookmark }) => {
  const parentRef = useRef<HTMLDivElement>(null);
  const [lineCache, setLineCache] = useState<Map<number, LineView>>(new Map());
  const [selectedLine, setSelectedLine] = useState<LineView | null>(null);
  const inFlightPages = useRef<Set<number>>(new Set());

  const showingSearch =
    tab.searchQuery.trim().length > 0 ||
    tab.levelFilter.length > 0 ||
    tab.timeRange !== null;

  const totalCount = showingSearch ? tab.searchHits.length : tab.stats.total_lines;

  const bookmarkedSet = useMemo(
    () => new Set(tab.bookmarks.map((b) => b.line_number)),
    [tab.bookmarks]
  );

  // Reset cache when tab changes or file is truncated
  useEffect(() => {
    setLineCache(new Map());
    inFlightPages.current.clear();
  }, [tab.tabId]);

  const rowVirtualizer = useVirtualizer({
    count: totalCount,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 26,
    overscan: 20,
  });

  const virtualItems = rowVirtualizer.getVirtualItems();

  // Jump to line when requested
  useEffect(() => {
    if (tab.jumpToLine !== null && tab.jumpToLine >= 0 && tab.jumpToLine < totalCount) {
      rowVirtualizer.scrollToIndex(tab.jumpToLine, { align: "center" });
    }
  }, [tab.jumpToLine, totalCount, rowVirtualizer]);

  // Fetch visible pages from Rust backend on demand
  useEffect(() => {
    if (showingSearch || virtualItems.length === 0) return;

    const firstIdx = virtualItems[0].index;
    const lastIdx = virtualItems[virtualItems.length - 1].index;
    const startPage = Math.floor(firstIdx / PAGE_SIZE);
    const endPage = Math.floor(lastIdx / PAGE_SIZE);

    for (let page = startPage; page <= endPage; page++) {
      const startLine = page * PAGE_SIZE;
      if (lineCache.has(startLine) || inFlightPages.current.has(page)) continue;

      inFlightPages.current.add(page);
      invoke<LineView[]>("get_lines", {
        tabId: tab.tabId,
        startLine,
        count: PAGE_SIZE,
      })
        .then((rows) => {
          setLineCache((prev) => {
            const next = new Map(prev);
            for (const r of rows) {
              next.set(r.line_number, r);
            }
            // Bound cache to ~10,000 lines in RAM
            if (next.size > 10000) {
              const keys = Array.from(next.keys()).slice(0, 2000);
              for (const k of keys) next.delete(k);
            }
            return next;
          });
        })
        .finally(() => {
          inFlightPages.current.delete(page);
        });
    }
  }, [virtualItems, showingSearch, tab.tabId, lineCache]);

  const structuredColumns = useMemo(() => {
    const sample = showingSearch
      ? tab.searchHits.slice(0, 20)
      : Array.from(lineCache.values()).slice(0, 20);
    const freq = new Map<string, number>();
    for (const row of sample) {
      for (const k of Object.keys(row.parsed.fields)) {
        if (["ts", "time", "timestamp", "level", "lvl", "msg", "message"].includes(k)) {
          continue;
        }
        freq.set(k, (freq.get(k) ?? 0) + 1);
      }
    }
    return Array.from(freq.entries())
      .sort((a, b) => b[1] - a[1])
      .slice(0, 3)
      .map(([k]) => k);
  }, [showingSearch, tab.searchHits, lineCache]);

  return (
    <div className="flex min-h-0 flex-1">
      <div ref={parentRef} className="min-h-0 flex-1 overflow-auto font-mono text-xs">
        <div
          style={{
            height: `${rowVirtualizer.getTotalSize()}px`,
            width: "100%",
            position: "relative",
          }}
        >
          {virtualItems.map((vi) => {
            const item: LineView | undefined = showingSearch
              ? tab.searchHits[vi.index]
              : lineCache.get(vi.index);

            const lineNum = item ? item.line_number : vi.index;
            const isBookmarked = bookmarkedSet.has(lineNum);
            const tsStr = item?.parsed.timestamp_ms
              ? new Date(item.parsed.timestamp_ms).toISOString().replace("T", " ").slice(0, 23)
              : "";

            return (
              <div
                key={vi.key}
                onClick={() => item && setSelectedLine(item)}
                style={{
                  position: "absolute",
                  top: 0,
                  left: 0,
                  width: "100%",
                  height: `${vi.size}px`,
                  transform: `translateY(${vi.start}px)`,
                }}
                className={`flex cursor-pointer items-center gap-2 border-b border-slate-900/80 px-2 hover:bg-slate-800/60 ${
                  selectedLine?.line_number === lineNum ? "bg-indigo-950/50" : ""
                }`}
              >
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    onToggleBookmark(lineNum);
                  }}
                  className={`shrink-0 ${
                    isBookmarked
                      ? "text-amber-400"
                      : "text-slate-700 hover:text-slate-400"
                  }`}
                  title="Toggle bookmark"
                >
                  <BookmarkIcon className="h-3.5 w-3.5" fill={isBookmarked ? "currentColor" : "none"} />
                </button>
                <span className="w-16 shrink-0 text-right text-slate-500">
                  {lineNum + 1}
                </span>
                {item ? (
                  <>
                    <span className="w-44 shrink-0 truncate text-slate-400">{tsStr}</span>
                    <span
                      className={`w-14 shrink-0 rounded px-1 text-center text-[10px] uppercase ${
                        LEVEL_STYLES[item.parsed.level]
                      }`}
                    >
                      {item.parsed.level}
                    </span>
                    {structuredColumns.map((col) => (
                      <span
                        key={col}
                        className="w-28 shrink-0 truncate rounded bg-slate-900 px-1.5 text-indigo-300"
                        title={`${col}=${item.parsed.fields[col] ?? ""}`}
                      >
                        {item.parsed.fields[col] ?? ""}
                      </span>
                    ))}
                    <span className="min-w-0 flex-1 truncate text-slate-200">
                      {item.parsed.message}
                    </span>
                  </>
                ) : (
                  <span className="text-slate-600">Loading...</span>
                )}
              </div>
            );
          })}
        </div>
      </div>

      {selectedLine && (
        <div className="w-96 shrink-0 overflow-auto border-l border-slate-800 bg-slate-900/90 p-3 text-xs">
          <div className="mb-2 flex items-center justify-between">
            <span className="font-semibold text-slate-200">
              Line #{selectedLine.line_number + 1}
            </span>
            <button
              onClick={() => setSelectedLine(null)}
              className="text-slate-400 hover:text-slate-200"
            >
              Close
            </button>
          </div>
          <div className="mb-3 rounded bg-slate-950 p-2 font-mono text-[11px] break-all text-slate-300">
            {selectedLine.raw}
          </div>
          <div className="mb-1 font-semibold text-slate-400">Parsed Fields</div>
          <div className="space-y-1">
            {Object.entries(selectedLine.parsed.fields).map(([k, v]) => (
              <div
                key={k}
                className="flex justify-between gap-2 rounded bg-slate-950/70 px-2 py-1 font-mono text-[11px]"
              >
                <span className="text-indigo-300">{k}</span>
                <span className="break-all text-slate-200">{v}</span>
              </div>
            ))}
            {Object.keys(selectedLine.parsed.fields).length === 0 && (
              <div className="text-slate-500">No structured fields</div>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
