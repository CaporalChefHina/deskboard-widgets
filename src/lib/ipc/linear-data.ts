import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { LinearSnapshot } from '$lib/bindings/LinearSnapshot';
import type { ProjectSummary } from '$lib/bindings/ProjectSummary';
import { call } from './invoke';

export type { LinearSnapshot, ProjectSummary };

/** Must match `LINEAR_UPDATED_EVENT` in `src-tauri/src/linear/sync.rs`. */
export const LINEAR_UPDATED_EVENT = 'linear-updated';

/** Cached progress per project, with the last error of each. */
export function linearSnapshot(): Promise<LinearSnapshot> {
  return call<LinearSnapshot>('linear_snapshot');
}

/** Refresh button. Rust ignores it if the project was asked less than 30 s ago. */
export function refreshLinear(projectId: string): Promise<LinearSnapshot> {
  return call<LinearSnapshot>('refresh_linear', { projectId });
}

export function listLinearProjects(): Promise<ProjectSummary[]> {
  return call<ProjectSummary[]>('list_linear_projects');
}

export function onLinearUpdated(handler: (snapshot: LinearSnapshot) => void): Promise<UnlistenFn> {
  return listen<LinearSnapshot>(LINEAR_UPDATED_EVENT, (event) => handler(event.payload));
}
