/** Mirrors the bounds enforced by `Config::normalize` in `src-tauri/src/config/schema.rs`. */
export const MIN_LINEAR_REFRESH_MINUTES = 2;
export const MAX_LINEAR_REFRESH_MINUTES = 24 * 60;

/** Bounds of a manual grid cell, mirroring MIN_CELL / MAX_CELL in schema.rs. */
export const MIN_CELL = 32;
export const MAX_CELL = 256;
