import { describe, expect, it } from 'vitest';
import type { Module } from '$lib/bindings/Module';
import type { ModuleKind } from '$lib/bindings/ModuleKind';
import {
  addModule,
  clampSize,
  missingModules,
  moveModule,
  pack,
  removeModule,
  resizeModule,
  NO_TICKETS,
} from './modules';

const mod = (id: string, kind: ModuleKind, w: number, h: number): Module => ({
  id,
  kind,
  w,
  h,
  title: '',
  icon: '',
  color: '',
  tasks: [],
  tickets: NO_TICKETS,
});

describe('widget modules', () => {
  it('offers only the kinds not shown yet', () => {
    // A tasks module is always offered: one per category.
    expect(missingModules([mod('a', 'todos', 2, 2)])).toEqual([
      'overall',
      'actions',
      'todos',
      'milestones',
    ]);
    expect(missingModules([mod('a', 'overall', 4, 1)])).not.toContain('overall');
  });

  it('adds a module two cells wide and one cell high, narrower in a small widget', () => {
    const [added] = addModule([], 'actions', 4);
    expect(added).toMatchObject({ kind: 'actions', w: 2, h: 2 });
    expect(addModule([], 'actions', 1)[0]).toMatchObject({ w: 1 });
  });

  it('removes and moves modules by id and index', () => {
    const list = [mod('a', 'todos', 2, 2), mod('b', 'actions', 2, 2)];
    expect(removeModule(list, 'a').map((m) => m.id)).toEqual(['b']);
    expect(moveModule(list, 0, 1).map((m) => m.id)).toEqual(['b', 'a']);
    expect(moveModule(list, 0, 5).map((m) => m.id)).toEqual(['a', 'b']);
  });

  it('keeps each kind within its limits and the widget width', () => {
    expect(clampSize('todos', 0, 0, 4)).toEqual({ w: 1, h: 2 });
    expect(clampSize('milestones', 1, 2, 4)).toEqual({ w: 2, h: 2 });
    expect(clampSize('actions', 9, 3, 4)).toEqual({ w: 4, h: 3 });
    // The overall progress: two cells wide at least, one cell (two half cells) high at most.
    expect(clampSize('overall', 1, 5, 4)).toEqual({ w: 2, h: 2 });
    expect(addModule([], 'overall', 4)[0]).toMatchObject({ w: 4, h: 1 });
    expect(resizeModule([mod('a', 'todos', 2, 2)], 'a', 3.4, 5.6, 4)[0]).toMatchObject({
      w: 3,
      h: 6,
    });
  });
});

describe('pack', () => {
  it('fills rows left to right, then the first free place below', () => {
    const placed = pack(
      [mod('a', 'todos', 2, 2), mod('b', 'actions', 2, 4), mod('c', 'todos', 2, 2)],
      4,
    );
    expect(placed).toEqual([
      { id: 'a', x: 0, y: 0, w: 2, h: 2 },
      { id: 'b', x: 2, y: 0, w: 2, h: 4 },
      { id: 'c', x: 0, y: 2, w: 2, h: 2 },
    ]);
  });

  it('narrows a module wider than the widget', () => {
    expect(pack([mod('a', 'todos', 6, 2)], 4)[0]).toMatchObject({ x: 0, w: 4 });
  });
});
