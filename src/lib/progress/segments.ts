import type { CacheEntry } from '$lib/bindings/CacheEntry';
import type { ManualSegment } from '$lib/bindings/ManualSegment';
import type { Progress } from '$lib/bindings/Progress';
import type { ProjectProgress } from '$lib/bindings/ProjectProgress';
import type { SegmentWidth } from '$lib/bindings/SegmentWidth';

/** One piece of the segmented bar (GitHub languages bar style). */
export interface Segment {
  key: string;
  name: string;
  done: number;
  total: number;
  color: string;
  /** Share of the bar width, between 0 and 1; the shares sum to 1. */
  width: number;
}

export interface Totals {
  done: number;
  total: number;
  ratio: number;
}

function withWidths(items: Omit<Segment, 'width'>[], mode: SegmentWidth): Segment[] {
  const sum = items.reduce((n, s) => n + s.total, 0);
  return items.map((s) => ({
    ...s,
    width: mode === 'equal' || sum === 0 ? 1 / items.length : s.total / sum,
  }));
}

export function totalsOf(segments: readonly { done: number; total: number }[]): Totals {
  const done = segments.reduce((n, s) => n + Math.min(s.done, s.total), 0);
  const total = segments.reduce((n, s) => n + s.total, 0);
  return { done, total, ratio: total === 0 ? 0 : done / total };
}

/** Segments from Linear data: milestone colours from the widget, else the palette in order. */
export function linearSegments(
  progress: ProjectProgress,
  options: {
    includeNoMilestone: boolean;
    segmentWidth: SegmentWidth;
    milestoneColors: Partial<Record<string, string>>;
    palette: readonly string[];
    noMilestoneLabel: string;
    noMilestoneColor: string;
  },
): Segment[] {
  const palette = options.palette.length ? options.palette : [options.noMilestoneColor];
  const items = progress.milestones
    .filter((m) => m.id !== null || options.includeNoMilestone)
    .filter((m) => m.total > 0)
    .map((m, i) => ({
      key: m.id ?? '__none__',
      name: m.id === null ? options.noMilestoneLabel : m.name,
      done: m.done,
      total: m.total,
      color:
        m.id === null
          ? options.noMilestoneColor
          : (options.milestoneColors[m.id] ?? palette[i % palette.length]!),
    }));
  return withWidths(items, options.segmentWidth);
}

export function manualSegments(segments: readonly ManualSegment[], mode: SegmentWidth): Segment[] {
  const items = segments
    .filter((s) => s.total > 0)
    .map((s) => ({
      key: s.id,
      name: s.name,
      done: Math.min(Math.max(0, s.done), s.total),
      total: s.total,
      color: s.color,
    }));
  return withWidths(items, mode);
}

/** "il y a X min" style age, as [key, vars] to translate; minutes under 1 → "à l'instant". */
export function ageOf(
  fetchedAt: number,
  now: number,
): { unit: 'now' | 'minutes' | 'hours' | 'days'; value: number } {
  const minutes = Math.floor(Math.max(0, now - fetchedAt) / 60_000);
  if (minutes < 1) return { unit: 'now', value: 0 };
  if (minutes < 60) return { unit: 'minutes', value: minutes };
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return { unit: 'hours', value: hours };
  return { unit: 'days', value: Math.floor(hours / 24) };
}

/** The segments a widget shows: manual ones, or the cached Linear milestones. */
export function widgetSegments(
  progress: Progress,
  entry: CacheEntry | null,
  palette: readonly string[],
  noMilestoneLabel: string,
): Segment[] {
  if (progress.source === 'manual') {
    return manualSegments(progress.manualSegments, progress.segmentWidth);
  }
  if (progress.source === 'linear' && entry) {
    return linearSegments(entry.progress, {
      includeNoMilestone: progress.includeNoMilestone,
      segmentWidth: progress.segmentWidth,
      milestoneColors: progress.milestoneColors,
      palette,
      noMilestoneLabel,
      noMilestoneColor: 'var(--color-text-muted)',
    });
  }
  return [];
}
