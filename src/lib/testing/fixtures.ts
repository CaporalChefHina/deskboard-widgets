import type { Config } from '$lib/bindings/Config';
import type { Settings } from '$lib/bindings/Settings';
import type { Module } from '$lib/bindings/Module';
import type { ModuleKind } from '$lib/bindings/ModuleKind';
import type { Task } from '$lib/bindings/Task';
import type { Widget } from '$lib/bindings/Widget';

/**
 * Typed test data shared by unit tests and Playwright visual checks. When the Rust
 * schema changes, the typecheck points here instead of at every test.
 */
/** Modules of these kinds, two cells wide and one cell high, with their kind as id. */
export function modules(...kinds: ModuleKind[]): Module[] {
  return kinds.map((kind) => ({
    id: kind,
    kind,
    ...(kind === 'overall' ? { w: 4, h: 1 } : { w: 2, h: 2 }),
    title: '',
    icon: '',
    color: '',
    tasks: [],
    tickets: { service: 'none', linearProjectId: '', githubRepo: '' },
  }));
}

/** A task; `done` ones are checked at `doneAt` (default 1). */
export function task(title: string, overrides: Partial<Task> = {}): Task {
  return {
    id: title,
    title,
    description: '',
    done: false,
    doneAt: null,
    ticket: null,
    ...overrides,
    ...(overrides.done ? { doneAt: overrides.doneAt ?? 1 } : {}),
  };
}

/** A tasks module (a category) holding `tasks`. */
export function category(title: string, tasks: Task[], overrides: Partial<Module> = {}): Module {
  return { ...modules('todos')[0]!, id: `cat-${title}`, title, tasks, ...overrides };
}

export function settings(overrides: Partial<Settings> = {}): Settings {
  return {
    theme: 'dark',
    language: 'fr',
    linearRefreshMinutes: 10,
    widgetDefaults: { size: { cols: 4, rows: 2 }, opacity: 0.08, accent: '#4ea7fc' },
    grid: { auto: true, cellWidth: 96, cellHeight: 84 },
    palette: ['#4ea7fc', '#4cb782', '#f2c94c', '#eb5757'],
    claudeCommand: 'claude',
    linkIcons: [],
    vibrancy: false,
    glass: 'blur',
    ticketPrefix: '[Deskboard]',
    ...overrides,
  };
}

export function widget(overrides: Partial<Widget> = {}): Widget {
  return {
    id: 'w1',
    name: 'Deskboard',
    accent: '#4cb782',
    icon: '',
    size: { cols: 4, rows: 2 },
    window: { x: 0, y: 0, opacity: 0.08 },
    collapsed: { links: false, progress: false, actions: false, todos: false },
    links: [],
    progress: {
      source: 'none',
      display: 'global',
      linearProjectId: null,
      includeNoMilestone: true,
      segmentWidth: 'byIssueCount',
      milestoneColors: {},
      manualSegments: [],
    },
    actions: [],
    todos: '',
    modules: modules('overall', 'actions', 'todos', 'milestones'),
    ...overrides,
  };
}

export function config(widgets: Widget[] = [], overrides: Partial<Settings> = {}): Config {
  return { version: 2, settings: settings(overrides), widgets };
}
