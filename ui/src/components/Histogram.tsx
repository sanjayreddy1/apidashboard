import React from "react";
import { HistogramBucket } from "../types";

interface Props {
  buckets: HistogramBucket[];
  selectedRange: [number, number] | null;
  onSelectBucket: (bucket: HistogramBucket) => void;
  onClearRange: () => void;
}

export const Histogram: React.FC<Props> = ({
  buckets,
  selectedRange,
  onSelectBucket,
  onClearRange,
}) => {
  if (buckets.length === 0) {
    return null;
  }

  const maxTotal = Math.max(1, ...buckets.map((b) => b.total));

  return (
    <div className="border-b border-slate-800 bg-slate-900/70 px-3 py-2">
      <div className="mb-1 flex items-center justify-between text-[11px] text-slate-400">
        <span>
          Event Histogram ({buckets[0] ? new Date(buckets[0].start_ms).toISOString() : ""} →{" "}
          {buckets[buckets.length - 1]
            ? new Date(buckets[buckets.length - 1].end_ms).toISOString()
            : ""}
          )
        </span>
        {selectedRange && (
          <button
            onClick={onClearRange}
            className="rounded bg-indigo-500/20 px-2 py-0.5 text-indigo-300 hover:bg-indigo-500/30"
          >
            Clear time filter
          </button>
        )}
      </div>
      <div className="flex h-12 items-end gap-0.5">
        {buckets.map((b, i) => {
          const totalH = Math.max(4, Math.round((b.total / maxTotal) * 100));
          const errH = b.total > 0 ? Math.round((b.error / b.total) * totalH) : 0;
          const warnH = b.total > 0 ? Math.round((b.warn / b.total) * totalH) : 0;
          const isSelected =
            selectedRange &&
            b.start_ms >= selectedRange[0] &&
            b.end_ms <= selectedRange[1];

          return (
            <button
              key={i}
              title={`${new Date(b.start_ms).toISOString()}\nTotal: ${b.total} | Warn: ${b.warn} | Error: ${b.error}`}
              onClick={() => onSelectBucket(b)}
              className={`group relative flex h-full flex-1 flex-col justify-end rounded-t transition-colors ${
                isSelected ? "bg-indigo-500/20 ring-1 ring-indigo-400" : "hover:bg-slate-800"
              }`}
            >
              <div
                style={{ height: `${totalH}%` }}
                className="flex w-full flex-col justify-end overflow-hidden rounded-t bg-sky-500/50"
              >
                {warnH > 0 && (
                  <div style={{ height: `${(warnH / totalH) * 100}%` }} className="bg-amber-400" />
                )}
                {errH > 0 && (
                  <div style={{ height: `${(errH / totalH) * 100}%` }} className="bg-rose-500" />
                )}
              </div>
            </button>
          );
        })}
      </div>
    </div>
  );
};
