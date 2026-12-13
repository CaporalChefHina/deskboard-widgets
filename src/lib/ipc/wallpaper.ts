import type { WallpaperInfo } from '$lib/bindings/WallpaperInfo';
import { call } from './invoke';

/** The desktop wallpaper and where this widget window is, or null without one. */
export function wallpaperInfo(): Promise<WallpaperInfo | null> {
  return call<WallpaperInfo | null>('wallpaper_info');
}

/** Calls `handler` with the window's new top-left corner (physical pixels) as it moves. */
export async function onWindowMoved(
  handler: (position: { x: number; y: number }) => void,
): Promise<() => void> {
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  return getCurrentWindow().onMoved(({ payload }) => handler({ x: payload.x, y: payload.y }));
}
