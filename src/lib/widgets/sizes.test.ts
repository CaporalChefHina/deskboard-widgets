import { describe, expect, it } from 'vitest';
import { columnsFor, foldedRowsFor, isNarrow } from './sizes';

describe('widget sizes', () => {
  it('lays one module per two cells of width, three at most', () => {
    expect(columnsFor({ cols: 2, rows: 2 })).toBe(1);
    expect(columnsFor({ cols: 3, rows: 2 })).toBe(1);
    expect(columnsFor({ cols: 4, rows: 2 })).toBe(2);
    expect(columnsFor({ cols: 6, rows: 2 })).toBe(3);
    expect(columnsFor({ cols: 12, rows: 2 })).toBe(3);
  });

  it('shows one row of modules per two cells of height while folded', () => {
    expect(foldedRowsFor({ cols: 4, rows: 2 })).toBe(1);
    expect(foldedRowsFor({ cols: 4, rows: 3 })).toBe(1);
    expect(foldedRowsFor({ cols: 4, rows: 4 })).toBe(2);
  });

  it('keeps the old family layouts', () => {
    // small 2×2, medium 4×2, large 4×4, extra large 8×4.
    expect([2, 4, 4, 8].map((cols) => columnsFor({ cols, rows: 2 }))).toEqual([1, 2, 2, 3]);
    expect(isNarrow({ cols: 2, rows: 4 })).toBe(true);
    expect(isNarrow({ cols: 3, rows: 2 })).toBe(false);
  });
});
