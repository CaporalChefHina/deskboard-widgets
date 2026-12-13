import { call } from './invoke';

/**
 * Expands the widget window to `height` logical pixels (its whole content) and at least
 * `width` if given, or folds it back onto its grid slot. Resolves when the window has
 * finished moving.
 */
export function setExpanded(
  id: string,
  expanded: boolean,
  height?: number,
  width?: number,
): Promise<void> {
  return call<void>('set_expanded', { id, expanded, height: height ?? null, width: width ?? null });
}
