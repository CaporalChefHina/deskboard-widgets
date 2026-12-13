import { describe, expect, it } from 'vitest';
import { ageOf, linearSegments, manualSegments, totalsOf } from './segments';

const progress = {
  milestones: [
    { id: 'a', name: 'V1', done: 12, total: 20 },
    { id: 'b', name: 'V2', done: 0, total: 10 },
    { id: 'empty', name: 'V3', done: 0, total: 0 },
    { id: null, name: '', done: 1, total: 10 },
  ],
  done: 13,
  total: 40,
};

const options = {
  includeNoMilestone: true,
  segmentWidth: 'byIssueCount' as const,
  milestoneColors: { b: '#ff0000' },
  palette: ['#111111', '#222222'],
  noMilestoneLabel: 'Sans palier',
  noMilestoneColor: '#999999',
};

describe('linearSegments', () => {
  it('keeps Linear order, sizes by issue count and colours each milestone', () => {
    const segments = linearSegments(progress, options);
    expect(segments.map((s) => [s.name, s.color, s.width])).toEqual([
      ['V1', '#111111', 0.5],
      ['V2', '#ff0000', 0.25],
      ['Sans palier', '#999999', 0.25],
    ]);
  });

  it('can hide the issues without a milestone and use equal widths', () => {
    const segments = linearSegments(progress, {
      ...options,
      includeNoMilestone: false,
      segmentWidth: 'equal',
    });
    expect(segments.map((s) => [s.name, s.width])).toEqual([
      ['V1', 0.5],
      ['V2', 0.5],
    ]);
  });

  it('widths always sum to 1', () => {
    const sum = linearSegments(progress, options).reduce((n, s) => n + s.width, 0);
    expect(sum).toBeCloseTo(1);
  });
});

describe('manualSegments and totals', () => {
  it('clamps done and skips empty segments', () => {
    const segments = manualSegments(
      [
        { id: 's1', name: 'A', done: 15, total: 10, color: '#a' },
        { id: 's2', name: 'B', done: 2, total: 0, color: '#b' },
        { id: 's3', name: 'C', done: -1, total: 30, color: '#c' },
      ],
      'byIssueCount',
    );
    expect(segments.map((s) => [s.name, s.done, s.width])).toEqual([
      ['A', 10, 0.25],
      ['C', 0, 0.75],
    ]);
    expect(totalsOf(segments)).toEqual({ done: 10, total: 40, ratio: 0.25 });
  });
});

describe('ageOf', () => {
  it.each([
    [10_000, { unit: 'now', value: 0 }],
    [5 * 60_000, { unit: 'minutes', value: 5 }],
    [3 * 3_600_000, { unit: 'hours', value: 3 }],
    [50 * 3_600_000, { unit: 'days', value: 2 }],
    [-60_000, { unit: 'now', value: 0 }],
  ])('%d ms ago', (elapsed, expected) => {
    expect(ageOf(1_000_000_000 - elapsed, 1_000_000_000)).toEqual(expected);
  });
});
