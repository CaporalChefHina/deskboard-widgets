import type { GridSize } from '$lib/bindings/GridSize';

/** Mirrors `GridSize::MIN` in `src-tauri/src/grid.rs`. */
export const MIN_SIZE: GridSize = { cols: 2, rows: 2 };

/** Two cells wide: no room for the links row nor for modules side by side. */
export function isNarrow(size: GridSize): boolean {
  return size.cols <= MIN_SIZE.cols;
}

/** Modules side by side in a row: one per two cells of width, three at most. */
export function columnsFor(size: GridSize): number {
  return Math.min(3, Math.max(1, Math.floor(size.cols / 2)));
}

/** Rows of modules shown while folded: one per two cells of height. */
export function foldedRowsFor(size: GridSize): number {
  return Math.max(1, Math.floor(size.rows / 2));
}
