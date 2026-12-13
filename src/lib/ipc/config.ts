import type { Cell } from '$lib/bindings/Cell';
import type { Config } from '$lib/bindings/Config';
import type { ConfigSnapshot } from '$lib/bindings/ConfigSnapshot';
import type { Settings } from '$lib/bindings/Settings';
import type { Widget } from '$lib/bindings/Widget';
import { call } from './invoke';

export type { Config, ConfigSnapshot, Settings };

/** The config at startup, plus a notice if it had to be recovered or is read-only. */
export function getConfig(): Promise<ConfigSnapshot> {
  return call<ConfigSnapshot>('get_config');
}

/** Saves the whole config; resolves with the normalized version Rust stored. */
export function saveConfig(config: Config): Promise<Config> {
  return call<Config>('save_config', { config });
}

/** Replaces the global settings only (widget geometry saved meanwhile is kept). */
export function updateSettings(settings: Settings): Promise<Config> {
  return call<Config>('update_settings', { settings });
}

/** Size of one desktop icon cell, in logical pixels. */
export function gridCell(): Promise<Cell> {
  return call<Cell>('grid_cell');
}

/** Adds a 4 × 2 widget on the first free slot; it opens its editor. */
export function createWidget(): Promise<Config> {
  return call<Config>('create_widget');
}

export function duplicateWidget(id: string): Promise<Config> {
  return call<Config>('duplicate_widget', { id });
}

export function deleteWidget(id: string): Promise<Config> {
  return call<Config>('delete_widget', { id });
}

/** Replaces a widget's content and settings; Rust keeps its position and size. */
export function updateWidget(widget: Widget): Promise<Config> {
  return call<Config>('update_widget', { widget });
}

/** Asks a widget to open its editor (inside the widget), on `tab` if given. */
export function openWidgetConfig(id: string, tab?: string): Promise<void> {
  return call<void>('open_widget_config', { id, tab: tab ?? null });
}

/**
 * The editor request waiting for this widget, removed once read: `undefined` if none,
 * else the tab asked for (`null` for the default one).
 */
export async function takeEditorRequest(id: string): Promise<string | null | undefined> {
  const request = await call<{ tab: string | null } | null>('take_editor_request', { id });
  return request === null ? undefined : request.tab;
}
