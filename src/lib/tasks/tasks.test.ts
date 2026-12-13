import { describe, expect, it } from 'vitest';
import type { Task } from '$lib/bindings/Task';
import { addTask, counts, newTask, removeTask, shownTasks, toggleTask, updateTask } from './tasks';

const task = (id: string, done = false, doneAt: number | null = null): Task => ({
  id,
  title: id,
  description: '',
  done,
  doneAt,
  ticket: null,
});

describe('tasks', () => {
  it('adds, edits and removes tasks', () => {
    const added = addTask([], newTask('  Deploy  ', 'notes'));
    expect(added[0]).toMatchObject({ title: 'Deploy', description: 'notes', done: false });
    const id = added[0]!.id;
    expect(updateTask(added, id, { title: 'Ship' })[0]!.title).toBe('Ship');
    expect(removeTask(added, id)).toEqual([]);
  });

  it('remembers when a task was checked, and forgets it when unchecked', () => {
    const checked = toggleTask([task('a')], 'a', 42);
    expect(checked[0]).toMatchObject({ done: true, doneAt: 42 });
    expect(toggleTask(checked, 'a', 50)[0]).toMatchObject({ done: false, doneAt: null });
  });

  it('shows the latest checked task on top, then the open ones', () => {
    const shown = shownTasks([task('a', true, 1), task('b'), task('c', true, 9), task('d')]);
    expect(shown.latestDone?.id).toBe('c');
    expect(shown.open.map((t) => t.id)).toEqual(['b', 'd']);
    expect(shownTasks([task('x')]).latestDone).toBeNull();
    expect(counts([task('a', true, 1), task('b')])).toEqual({ done: 1, total: 2 });
  });
});
