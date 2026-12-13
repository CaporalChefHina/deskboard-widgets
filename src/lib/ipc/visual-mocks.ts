import { emit } from '@tauri-apps/api/event';
import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import { CONFIG_CHANGED_EVENT, OPEN_EDITOR_EVENT } from './events';
import { EDIT_MODE_EVENT } from './editMode';
import type { Config } from '$lib/bindings/Config';
import type { Edges } from '$lib/bindings/Edges';
import type { LinearSnapshot } from '$lib/bindings/LinearSnapshot';

/** A test wallpaper: diagonal stripes, so that the glass bending them shows. */
const STRIPES = `data:image/svg+xml,${encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080"><defs><pattern id="p" width="40" height="40" patternUnits="userSpaceOnUse" patternTransform="rotate(30)"><rect width="40" height="40" fill="#24476e"/><rect width="20" height="40" fill="#e8a23a"/></pattern></defs><rect width="1920" height="1080" fill="url(#p)"/></svg>',
)}`;

/**
 * Visual checks run the front in plain Chromium. Playwright injects a fixture as
 * `window.__DESKBOARD_VISUAL__` before the page loads; the entry points then call
 * `installVisualMocks()` so every IPC command is answered from that fixture.
 */
export interface VisualFixture {
  /** Label of the window being rendered, e.g. `widget-<id>` or `settings`. */
  window: string;
  config: Config;
  /** Render widgets unlocked (edit mode). */
  editing?: boolean;
  /** Cached Linear data the widgets read. */
  linear?: LinearSnapshot;
  /** Open the widget editor at startup, on this tab. */
  editor?: string;
}

declare global {
  interface Window {
    __DESKBOARD_VISUAL__?: VisualFixture;
    /** Last config the mocked backend holds, for tests to read back. */
    __DESKBOARD_SAVED__?: Config;
    /** Height the widget last asked to expand to (`null` once folded). */
    __DESKBOARD_EXPANDED__?: number | null;
    /** Edges the last resize started from. */
    __DESKBOARD_RESIZE__?: Edges;
  }
}

export function visualFixture(): VisualFixture | null {
  return typeof window !== 'undefined' ? (window.__DESKBOARD_VISUAL__ ?? null) : null;
}

export function installVisualMocks(fixture: VisualFixture): void {
  let config = structuredClone(fixture.config);
  /** Unlocked widgets, as Rust's `EditMode` keeps them. */
  let unlocked: string[] = fixture.editing ? fixture.config.widgets.map((w) => w.id) : [];
  let editorRequest: { tab: string | null } | null = fixture.editor
    ? { tab: fixture.editor }
    : null;
  mockWindows(fixture.window);
  mockIPC(
    (cmd, args) => {
      const result = answer(cmd, args);
      window.__DESKBOARD_SAVED__ = config;
      return result;
    },
    { shouldMockEvents: true },
  );

  function answer(cmd: string, args: unknown): unknown {
    switch (cmd) {
      case 'save_image':
        return '0b7e4c1a-2f3d-4e5a-9c8b-7a6d5e4f3c2b.png';
      case 'wallpaper_info':
        // Stripes and circles: the refraction shows as bent lines near the widget's edges.
        return {
          url: STRIPES,
          fit: 'fill',
          color: '#1e3a5f',
          monitor: { x: 0, y: 0, width: 1920, height: 1080 },
          desktop: { x: 0, y: 0, width: 1920, height: 1080 },
          window: { x: 200, y: 120, width: 0, height: 0 },
        };
      case 'grid_cell':
        return { width: 96, height: 84 };
      case 'get_config':
        return { config, notice: null };
      case 'save_config':
        config = (args as { config: Config }).config;
        return config;
      case 'update_settings':
        config = { ...config, settings: (args as { settings: Config['settings'] }).settings };
        return config;
      case 'delete_widget': {
        const { id } = args as { id: string };
        config = { ...config, widgets: config.widgets.filter((w) => w.id !== id) };
        return config;
      }
      case 'update_widget': {
        const { widget } = args as { widget: Config['widgets'][number] };
        config = {
          ...config,
          widgets: config.widgets.map((w) =>
            w.id === widget.id
              ? {
                  ...widget,
                  size: w.size,
                  window: { ...widget.window, x: w.window.x, y: w.window.y },
                }
              : w,
          ),
        };
        // Like Rust: every window hears about the saved config.
        const saved = config;
        setTimeout(() => void emit(CONFIG_CHANGED_EVENT, saved));
        return config;
      }
      case 'open_widget_config': {
        editorRequest = { tab: (args as { tab: string | null }).tab };
        setTimeout(() => void emit(OPEN_EDITOR_EVENT));
        return null;
      }
      case 'take_editor_request': {
        const request = editorRequest;
        editorRequest = null;
        return request;
      }
      case 'open_url':
      case 'run_action':
        return null;
      case 'linear_snapshot':
      case 'refresh_linear':
        return fixture.linear ?? { entries: {}, errors: {} };
      case 'list_linear_projects':
        return [
          { id: 'p1', name: 'Deskboard' },
          { id: 'p2', name: 'Side project' },
        ];
      case 'vibrancy_supported':
        return false;
      case 'linear_status':
      case 'delete_linear_key':
        return { configured: false, viewer: null };
      case 'set_linear_key':
        return { configured: true, viewer: 'Hina' };
      case 'mcp_exe_path':
        return 'C:\\Program Files\\Deskboard\\deskboard.exe';
      case 'github_status':
      case 'delete_github_token':
        return { configured: false, viewer: null };
      case 'set_github_token':
        return { configured: true, viewer: 'hina' };
      case 'create_task_ticket': {
        // Like Rust: the ticket's link is saved on its task, and every window hears it.
        const { widgetId, moduleId, taskId } = args as Record<string, string>;
        config = {
          ...config,
          widgets: config.widgets.map((w) =>
            w.id !== widgetId
              ? w
              : {
                  ...w,
                  modules: w.modules.map((m) =>
                    m.id !== moduleId
                      ? m
                      : {
                          ...m,
                          tasks: m.tasks.map((t) =>
                            t.id === taskId
                              ? {
                                  ...t,
                                  ticket: { key: '#12', url: 'https://github.com/o/r/issues/12' },
                                }
                              : t,
                          ),
                        },
                  ),
                },
          ),
        };
        const saved = config;
        setTimeout(() => void emit(CONFIG_CHANGED_EVENT, saved));
        return config;
      }
      case 'get_edit_mode':
        return unlocked;
      case 'set_edit_mode': {
        const { id, editing } = args as { id: string | null; editing: boolean };
        const ids = id === null ? config.widgets.map((w) => w.id) : [id];
        unlocked = editing
          ? [...new Set([...unlocked, ...ids])]
          : unlocked.filter((u) => !ids.includes(u));
        const payload = unlocked;
        setTimeout(() => void emit(EDIT_MODE_EVENT, payload));
        return null;
      }
      case 'start_drag':
        return null;
      case 'start_resize':
        window.__DESKBOARD_RESIZE__ = (args as { edges: Edges }).edges;
        return null;
      case 'set_expanded': {
        const { expanded, height } = args as { expanded: boolean; height: number | null };
        window.__DESKBOARD_EXPANDED__ = expanded ? height : null;
        return null;
      }
      case 'create_widget':
      case 'duplicate_widget':
        return config;
      default:
        return null;
    }
  }
}
