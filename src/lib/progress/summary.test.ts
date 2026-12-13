import { describe, expect, it } from 'vitest';
import { manualTotals, percent } from './summary';

const seg = (done: number, total: number) => ({ id: 'x', name: 'V', done, total, color: '#fff' });

describe('manualTotals', () => {
  it('sums every segment', () => {
    expect(manualTotals([seg(4, 10), seg(6, 10)])).toEqual({ done: 10, total: 20, ratio: 0.5 });
  });

  it('caps done by total and ignores negative values', () => {
    expect(manualTotals([seg(12, 10), seg(-3, 5)])).toEqual({
      done: 10,
      total: 15,
      ratio: 10 / 15,
    });
  });

  it('is zero without segments', () => {
    expect(manualTotals([])).toEqual({ done: 0, total: 0, ratio: 0 });
  });
});

describe('percent', () => {
  it('rounds down and clamps', () => {
    expect(percent(0.996)).toBe(99);
    expect(percent(1)).toBe(100);
    expect(percent(1.5)).toBe(100);
    expect(percent(-1)).toBe(0);
  });
});
