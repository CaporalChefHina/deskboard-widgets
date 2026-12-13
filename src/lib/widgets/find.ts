import type { Config } from '$lib/bindings/Config';
import type { Widget } from '$lib/bindings/Widget';

/** Id of the widget shown by this window, from `widget.html?id=<id>`. */
export function widgetIdFromUrl(search: string): string | null {
  const id = new URLSearchParams(search).get('id');
  return id && id.trim() !== '' ? id : null;
}

export function findWidget(config: Config | null, id: string | null): Widget | null {
  if (!config || !id) return null;
  return config.widgets.find((w) => w.id === id) ?? null;
}
