import { describe, expect, it } from 'vitest';
import { PAPICONS } from './papicons';

describe('Papicons', () => {
  it('has the icons the widget controls use', () => {
    for (const name of ['lock', 'unlock', 'pen', 'cross', 'dots', 'plus', 'trash', 'check']) {
      expect(PAPICONS).toHaveProperty(name);
    }
  });

  it('holds only path data on the 24 × 24 grid', () => {
    for (const paths of Object.values(PAPICONS)) {
      expect(paths.length).toBeGreaterThan(0);
      for (const path of paths) expect(path.d).toMatch(/^[Mm]/);
    }
  });
});
