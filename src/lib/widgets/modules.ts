import type { Module } from '$lib/bindings/Module';
import type { ModuleKind } from '$lib/bindings/ModuleKind';

/** Every module kind, in the default order (mirrors `ModuleKind::ALL` in Rust). */
export const MODULE_KINDS: readonly ModuleKind[] = ['overall', 'actions', 'todos', 'milestones'];

/**
 * Size limits of a module: `w` in icon cells, `h` in half cells. A missing maximum means
 * "as large as the widget allows".
 */
export type Limits = { minW: number; minH: number; maxW?: number; maxH?: number };

export const LIMITS: Record<ModuleKind, Limits> = {
  // A strip: two cells wide at least, one cell high at most.
  overall: { minW: 2, minH: 1, maxH: 2 },
  actions: { minW: 1, minH: 2 },
  todos: { minW: 1, minH: 2 },
  milestones: { minW: 2, minH: 2 },
};

/** Mirrors `MAX_MODULE_H` in `src-tauri/src/config/schema.rs`. */
const MAX_H = 24;

/** `w × h` brought within the kind's limits and the widget's `cols`. */
export function clampSize(kind: ModuleKind, w: number, h: number, cols: number) {
  const { minW, minH, maxW, maxH } = LIMITS[kind];
  const widest = Math.max(1, Math.min(cols, maxW ?? cols));
  return {
    w: Math.min(widest, Math.max(Math.min(minW, widest), Math.round(w))),
    h: Math.min(maxH ?? MAX_H, Math.max(minH, Math.round(h))),
  };
}

/**
 * A new module of `kind`: two cells wide (or as wide as the widget) and one cell high;
 * the overall progress spans the widget, half a cell high.
 */
export function newModule(kind: ModuleKind, cols: number): Module {
  const [w, h] = kind === 'overall' ? [cols, 1] : [2, 2];
  return {
    id: crypto.randomUUID(),
    kind,
    ...clampSize(kind, w, h, cols),
    title: '',
    icon: '',
    color: '',
    tasks: [],
    tickets: NO_TICKETS,
  };
}

/** A category that sends its tasks nowhere (the default). */
export const NO_TICKETS: Module['tickets'] = {
  service: 'none',
  linearProjectId: '',
  githubRepo: '',
};

/**
 * Kinds offered by "add a module": the ones the widget does not show yet, and always a
 * tasks module (one per category).
 */
export function missingModules(modules: readonly Module[]): ModuleKind[] {
  return MODULE_KINDS.filter((kind) => kind === 'todos' || !modules.some((m) => m.kind === kind));
}

export function addModule(modules: readonly Module[], kind: ModuleKind, cols: number): Module[] {
  return [...modules, newModule(kind, cols)];
}

export function removeModule(modules: readonly Module[], id: string): Module[] {
  return modules.filter((m) => m.id !== id);
}

/** Moves the module at `from` to index `to`, shifting the ones in between. */
export function moveModule(modules: readonly Module[], from: number, to: number): Module[] {
  const next = [...modules];
  if (from < 0 || from >= next.length || to < 0 || to >= next.length) return next;
  const [moved] = next.splice(from, 1);
  next.splice(to, 0, moved!);
  return next;
}

export function resizeModule(
  modules: readonly Module[],
  id: string,
  w: number,
  h: number,
  cols: number,
): Module[] {
  return modules.map((m) => (m.id === id ? { ...m, ...clampSize(m.kind, w, h, cols) } : m));
}

/** Where a module sits: column `x`, half-cell row `y`, spanning `w × h`. */
export type Placement = { id: string; x: number; y: number; w: number; h: number };

/**
 * Lays the modules out in order, each on the first free place that fits it (row by row,
 * left to right), like icons fill an iOS home screen. A module wider than the widget is
 * narrowed to it.
 */
export function pack(modules: readonly Module[], cols: number): Placement[] {
  const taken: boolean[][] = [];
  const free = (x: number, y: number, w: number, h: number) => {
    for (let r = y; r < y + h; r++) {
      for (let c = x; c < x + w; c++) if (taken[r]?.[c]) return false;
    }
    return true;
  };
  return modules.map((m) => {
    const w = Math.max(1, Math.min(m.w, cols));
    const h = Math.max(1, m.h);
    let y = 0;
    for (;;) {
      for (let x = 0; x + w <= cols; x++) {
        if (!free(x, y, w, h)) continue;
        for (let r = y; r < y + h; r++) {
          taken[r] ??= [];
          for (let c = x; c < x + w; c++) taken[r]![c] = true;
        }
        return { id: m.id, x, y, w, h };
      }
      y++;
    }
  });
}
