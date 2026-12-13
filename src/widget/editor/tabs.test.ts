import { describe, expect, it } from 'vitest';
import { settingsFor } from './tabs';

describe('settingsFor', () => {
  it('keeps the settings of a module and ignores anything else', () => {
    expect(settingsFor('actions')).toBe('actions');
    expect(settingsFor('progress')).toBe('progress');
    expect(settingsFor('todos')).toBeNull();
    expect(settingsFor('tasks')).toBeNull(); // needs a module, which a request lacks
    expect(settingsFor('general')).toBeNull();
    expect(settingsFor(null)).toBeNull();
  });
});
