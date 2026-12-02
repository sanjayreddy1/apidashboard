export type LogLevel =
  | "trace"
  | "debug"
  | "info"
  | "warn"
  | "error"
  | "fatal"
  | "unknown";

export interface ParsedLogLine {
  format: string | { custom: string };
  timestamp_ms: number | null;
  level: LogLevel;
  message: string;
  fields: Record<string, string>;
}

export interface LineView {
  line_number: number;
  raw: string;
  parsed: ParsedLogLine;
}

export interface IndexStats {
  file_size: number;
  total_lines: number;
  indexed_bytes: number;
  complete: boolean;
}

export interface OpenFileInfo {
  path: string;
  detected_format: string | { custom: string };
  stats: IndexStats;
}

export interface TabOpenResult {
  tab_id: string;
  info: OpenFileInfo;
}

export type SearchMode = "plain" | "regex" | "query";

export interface SearchRequest {
  query: string;
  mode: SearchMode;
  case_sensitive: boolean;
  levels: LogLevel[];
  start_time_ms: number | null;
  end_time_ms: number | null;
  max_hits: number;
}

export interface SearchHit {
  line_number: number;
  raw: string;
  parsed: ParsedLogLine;
}

export interface SearchSummary {
  total_hits: number;
  truncated: boolean;
  cancelled: boolean;
}

export type SearchStreamEvent =
  | { type: "hits"; hits: SearchHit[] }
  | { type: "done"; summary: SearchSummary };

export interface HistogramBucket {
  start_ms: number;
  end_ms: number;
  total: number;
  warn: number;
  error: number;
}

export interface PatternCluster {
  id: number;
  template: string;
  count: number;
  sample_line: number;
  first_seen_ms: number | null;
  last_seen_ms: number | null;
}

export interface Bookmark {
  id: number;
  file_path: string;
  line_number: number;
  note: string;
  created_at: string;
}
