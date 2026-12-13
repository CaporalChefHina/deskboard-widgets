import { invoke, type InvokeArgs } from '@tauri-apps/api/core';
import { toDeskboardError } from '$lib/errors';

/**
 * The only place that talks to Tauri commands. Components use the typed wrappers
 * in `src/lib/ipc/`, which call this; every failure becomes a DeskboardError.
 */
export async function call<T>(command: string, args?: InvokeArgs): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw toDeskboardError(error);
  }
}
