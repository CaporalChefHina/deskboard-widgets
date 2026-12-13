/** Modules with settings of their own, opened by their gear in edit mode. A tasks
 * module's tasks are edited on the module itself; its gear chooses where its tickets go. */
export const SETTINGS = ['progress', 'actions', 'tasks'] as const;

export type SettingsKind = (typeof SETTINGS)[number];

/** Settings that belong to one module (a task category) rather than to the widget. */
const PER_MODULE: readonly SettingsKind[] = ['tasks'];

/**
 * The settings named by an editor request (`open_widget_config`), if any. Requests carry
 * no module, so they never open the settings of one module.
 */
export function settingsFor(requested: string | null | undefined): SettingsKind | null {
  return (SETTINGS as readonly string[]).includes(requested ?? '') &&
    !PER_MODULE.includes(requested as SettingsKind)
    ? (requested as SettingsKind)
    : null;
}
