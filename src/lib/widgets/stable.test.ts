import { describe, expect, it } from 'vitest';
import { stableValue } from './stable';

describe('stableValue', () => {
  it('returns the previous object while the content is unchanged', () => {
    const keep = stableValue<{ name: string } | null>();
    const first = keep({ name: 'Deskboard' });
    expect(keep({ name: 'Deskboard' })).toBe(first);
  });

  it('returns the new object once the content changes', () => {
    const keep = stableValue<{ name: string }>();
    keep({ name: 'Deskboard' });
    const renamed = { name: 'Widget' };
    expect(keep(renamed)).toBe(renamed);
  });

  it('handles null', () => {
    const keep = stableValue<{ name: string } | null>();
    expect(keep(null)).toBeNull();
    expect(keep({ name: 'a' })).toEqual({ name: 'a' });
  });
});
