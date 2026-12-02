import React from "react";
import { PatternCluster } from "../types";

interface Props {
  clusters: PatternCluster[];
  onJumpToLine: (line: number) => void;
}

export const ClusterView: React.FC<Props> = ({ clusters, onJumpToLine }) => {
  return (
    <div className="min-h-0 flex-1 overflow-auto p-4">
      <div className="mb-3 flex items-center justify-between">
        <h2 className="text-sm font-semibold text-slate-200">
          Pattern Clusters ({clusters.length})
        </h2>
      </div>
      <div className="space-y-1.5">
        {clusters.map((c) => (
          <div
            key={c.id}
            onClick={() => onJumpToLine(c.sample_line)}
            className="flex cursor-pointer items-center justify-between gap-4 rounded border border-slate-800 bg-slate-900/70 px-3 py-2 hover:border-indigo-500/50 hover:bg-slate-800/70"
          >
            <div className="min-w-0 flex-1 font-mono text-xs text-slate-200">
              {c.template}
            </div>
            <div className="flex shrink-0 items-center gap-3 text-xs">
              <span className="rounded bg-indigo-500/20 px-2 py-0.5 font-semibold text-indigo-300">
                {c.count.toLocaleString()}x
              </span>
              <span className="text-slate-400">Line {c.sample_line + 1}</span>
            </div>
          </div>
        ))}
        {clusters.length === 0 && (
          <div className="text-sm text-slate-500">No patterns clustered yet.</div>
        )}
      </div>
    </div>
  );
};
