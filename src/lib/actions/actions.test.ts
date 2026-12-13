import { describe, expect, it } from 'vitest';
import { ACTION_ICONS, DEFAULT_ACTION_ICON, actionIcon } from './icons';
import { reorder } from './reorder';

describe('reorder', () => {
  it('moves an item forward and backward', () => {
    expect(reorder(['a', 'b', 'c', 'd'], 0, 2)).toEqual(['b', 'c', 'a', 'd']);
    expect(reorder(['a', 'b', 'c', 'd'], 3, 1)).toEqual(['a', 'd', 'b', 'c']);
  });

  it('clamps the target and ignores an unknown source', () => {
    expect(reorder(['a', 'b'], 0, 9)).toEqual(['b', 'a']);
    expect(reorder(['a', 'b'], 5, 0)).toEqual(['a', 'b']);
  });

  it('does not mutate the input', () => {
    const items = ['a', 'b'];
    reorder(items, 0, 1);
    expect(items).toEqual(['a', 'b']);
  });
});

describe('action icons', () => {
  it('has a default icon for every type', () => {
    for (const icon of Object.values(DEFAULT_ACTION_ICON)) {
      expect(Object.hasOwn(ACTION_ICONS, icon)).toBe(true);
    }
  });

  it('falls back to the type icon for an unknown name', () => {
    expect(actionIcon('nope', 'claudeTerminal')).toBe(ACTION_ICONS.terminal);
    expect(actionIcon('rocket', 'openFolder')).toBe(ACTION_ICONS.rocket);
  });
});
