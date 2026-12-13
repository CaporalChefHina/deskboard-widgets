import type { Task } from '$lib/bindings/Task';

/** A new open task. */
export function newTask(title: string, description = ''): Task {
  return {
    id: crypto.randomUUID(),
    title: title.trim(),
    description,
    done: false,
    doneAt: null,
    ticket: null,
  };
}

export function addTask(tasks: readonly Task[], task: Task): Task[] {
  return [...tasks, task];
}

/** Checks or unchecks a task; a checked task remembers when (`now`, ms). */
export function toggleTask(tasks: readonly Task[], id: string, now: number): Task[] {
  return tasks.map((t) => (t.id === id ? { ...t, done: !t.done, doneAt: t.done ? null : now } : t));
}

export function updateTask(
  tasks: readonly Task[],
  id: string,
  patch: Partial<Pick<Task, 'title' | 'description'>>,
): Task[] {
  return tasks.map((t) => (t.id === id ? { ...t, ...patch } : t));
}

export function removeTask(tasks: readonly Task[], id: string): Task[] {
  return tasks.filter((t) => t.id !== id);
}

/**
 * What a tasks module shows: the latest checked task on top (struck through), then the
 * open tasks in their order. Older checked tasks are kept but not shown.
 */
export function shownTasks(tasks: readonly Task[]): { latestDone: Task | null; open: Task[] } {
  const done = tasks.filter((t) => t.done);
  const latestDone = done.reduce<Task | null>(
    (latest, t) => (latest === null || (t.doneAt ?? 0) >= (latest.doneAt ?? 0) ? t : latest),
    null,
  );
  return { latestDone, open: tasks.filter((t) => !t.done) };
}

export function counts(tasks: readonly Task[]): { done: number; total: number } {
  return { done: tasks.filter((t) => t.done).length, total: tasks.length };
}
