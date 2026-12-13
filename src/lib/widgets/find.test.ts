import { describe, expect, it } from 'vitest';
import type { Config } from '$lib/bindings/Config';
import { findWidget, widgetIdFromUrl } from './find';

describe('widgetIdFromUrl', () => {
  it('reads the id query parameter', () => {
    expect(widgetIdFromUrl('?id=abc-123')).toBe('abc-123');
  });

  it('returns null when it is missing or blank', () => {
    expect(widgetIdFromUrl('')).toBeNull();
    expect(widgetIdFromUrl('?id=%20')).toBeNull();
  });
});

describe('findWidget', () => {
  const config = { widgets: [{ id: 'a', name: 'A' }] } as unknown as Config;

  it('finds the widget by id', () => {
    expect(findWidget(config, 'a')?.name).toBe('A');
  });

  it('returns null for an unknown id or a missing config', () => {
    expect(findWidget(config, 'b')).toBeNull();
    expect(findWidget(null, 'a')).toBeNull();
  });
});
