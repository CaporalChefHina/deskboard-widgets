import type { PapiconPath } from './papicons';
import { CORE_PAPICONS } from './papicons-core';

/**
 * Where icons are looked up: the controls' icons at once, the full Papicons set (60 KB)
 * only once an icon outside them is needed (a project or category icon, the picker).
 */
class Icons {
  full = $state<Record<string, readonly PapiconPath[]> | null>(null);
  #loading: Promise<void> | null = null;

  /** Loads the full set; resolves once it is there. */
  load(): Promise<void> {
    this.#loading ??= import('./papicons').then((m) => {
      this.full = m.PAPICONS;
    });
    return this.#loading;
  }

  /** The paths of `name`, or null while the full set is not loaded (it is then asked). */
  get(name: string): readonly PapiconPath[] | null {
    const core = CORE_PAPICONS[name];
    if (core) return core;
    if (this.full) return this.full[name] ?? null;
    void this.load();
    return null;
  }
}

export const icons = new Icons();
