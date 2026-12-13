import type { ManualSegment } from '$lib/bindings/ManualSegment';

export interface ProgressTotals {
  done: number;
  total: number;
  /** Between 0 and 1; 0 when there is nothing to do. */
  ratio: number;
}

/** Global progress of manual segments (each `done` is capped by its `total`). */
export function manualTotals(segments: readonly ManualSegment[]): ProgressTotals {
  let done = 0;
  let total = 0;
  for (const s of segments) {
    const t = Math.max(0, s.total);
    total += t;
    done += Math.min(Math.max(0, s.done), t);
  }
  return { done, total, ratio: total === 0 ? 0 : done / total };
}

/** Whole percentage, rounded down so 99.6 % never shows as 100 % before it is done. */
export function percent(ratio: number): number {
  return Math.floor(Math.min(Math.max(ratio, 0), 1) * 100);
}
