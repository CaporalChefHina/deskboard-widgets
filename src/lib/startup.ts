import type { ConfigSnapshot } from '$lib/bindings/ConfigSnapshot';
import { detectLanguage, setLanguage } from '$lib/i18n';
import { getConfig } from '$lib/ipc/config';
import type {} from '$lib/ipc/visual-mocks';

/**
 * Loads the config and applies its global settings (language, theme) before a window
 * mounts. Falls back to the system language if the config cannot be read.
 */
export async function loadStartupConfig(): Promise<ConfigSnapshot | null> {
  // Playwright visual checks inject a fixture into the dev server; the mocks module is
  // only loaded then, and is left out of production builds.
  const fixture = import.meta.env.DEV ? window.__DESKBOARD_VISUAL__ : undefined;
  if (import.meta.env.DEV && fixture)
    (await import('$lib/ipc/visual-mocks')).installVisualMocks(fixture);
  try {
    const snapshot = await getConfig();
    setLanguage(snapshot.config.settings.language);
    document.documentElement.dataset.theme = snapshot.config.settings.theme;
    return snapshot;
  } catch (error) {
    console.error('Could not load the config', error);
    setLanguage(detectLanguage(navigator.language));
    return null;
  }
}
