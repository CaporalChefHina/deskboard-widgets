import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { Config } from '$lib/bindings/Config';

/** Must match `CONFIG_CHANGED_EVENT` in `src-tauri/src/config/mod.rs`. */
export const CONFIG_CHANGED_EVENT = 'config-changed';

export function onConfigChanged(handler: (config: Config) => void): Promise<UnlistenFn> {
  return listen<Config>(CONFIG_CHANGED_EVENT, (event) => handler(event.payload));
}

/** Must match `OPEN_EDITOR_EVENT` in `src-tauri/src/windows.rs`. */
export const OPEN_EDITOR_EVENT = 'open-editor';

/** Sent to one widget when it should open its editor (read the request to know the tab). */
export function onOpenEditor(handler: () => void): Promise<UnlistenFn> {
  return listen(OPEN_EDITOR_EVENT, () => handler());
}
