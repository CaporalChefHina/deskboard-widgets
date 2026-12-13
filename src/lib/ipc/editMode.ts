import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { Edges } from '$lib/bindings/Edges';
import { call } from './invoke';

/** Must match `EDIT_MODE_EVENT` in `src-tauri/src/edit_mode.rs`. */
export const EDIT_MODE_EVENT = 'edit-mode-changed';

/** Ids of the unlocked widgets. */
export function getEditMode(): Promise<string[]> {
  return call<string[]>('get_edit_mode');
}

/** Unlocks or locks one widget (`id`), or every widget when `id` is null. */
export function setEditMode(id: string | null, editing: boolean): Promise<void> {
  return call<void>('set_edit_mode', { id, editing });
}

export function onEditModeChanged(handler: (ids: string[]) => void): Promise<UnlistenFn> {
  return listen<string[]>(EDIT_MODE_EVENT, (event) => handler(event.payload));
}

/** Starts resizing an unlocked widget by `edges`: Rust follows the cursor until the
 * button is up, then snaps the widget to the nearest whole number of cells. */
export function startResize(id: string, edges: Edges): Promise<void> {
  return call<void>('start_resize', { id, edges });
}

/** Starts dragging an unlocked widget: Rust follows the cursor until the button is up. */
export function startDrag(id: string): Promise<void> {
  return call<void>('start_drag', { id });
}
