import { describe, expect, it } from 'vitest';
import { hexToHsv, hsvToHex, normalizeHex } from './color';

describe('colours', () => {
  it('normalises hex colours and refuses the rest', () => {
    expect(normalizeHex('#4EA7FC')).toBe('#4ea7fc');
    expect(normalizeHex('f0a')).toBe('#ff00aa');
    expect(normalizeHex('#12345')).toBeNull();
    expect(normalizeHex('red')).toBeNull();
  });

  it('goes from hex to hsv and back', () => {
    expect(hexToHsv('#ff0000')).toEqual({ h: 0, s: 1, v: 1 });
    expect(hexToHsv('#ffffff')).toEqual({ h: 0, s: 0, v: 1 });
    for (const hex of ['#4ea7fc', '#4cb782', '#f2c94c', '#eb5757', '#000000', '#7c5cff']) {
      expect(hsvToHex(hexToHsv(hex))).toBe(hex);
    }
  });

  it('keeps values in range', () => {
    expect(hsvToHex({ h: 480, s: 2, v: -1 })).toBe('#000000');
    expect(hsvToHex({ h: -120, s: 1, v: 1 })).toBe('#0000ff');
  });
});
