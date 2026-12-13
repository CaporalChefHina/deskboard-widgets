import { describe, expect, it } from 'vitest';
import { bend, displacementPixels } from './map';

const shape = { width: 100, height: 60, radius: 12, bezel: 16 };
const at = (pixels: Uint8ClampedArray, x: number, y: number) => {
  const i = (y * shape.width + x) * 4;
  return [pixels[i], pixels[i + 1]];
};

describe('liquid glass displacement map', () => {
  it('bends most at the rim and not at all past the bezel', () => {
    expect(bend(0)).toBe(1);
    expect(bend(1)).toBe(0);
    expect(bend(0.25)).toBeGreaterThan(bend(0.5));
  });

  it('leaves the flat middle alone', () => {
    expect(at(displacementPixels(shape), 50, 30)).toEqual([128, 128]);
  });

  it('samples further inside near each edge', () => {
    const pixels = displacementPixels(shape);
    const [leftR] = at(pixels, 1, 30) as [number, number];
    const [rightR] = at(pixels, 98, 30) as [number, number];
    const [, topG] = at(pixels, 50, 1) as [number, number];
    const [, bottomG] = at(pixels, 50, 58) as [number, number];
    // Left edge looks right (+x), right edge looks left (−x); top looks down, bottom up.
    expect(leftR).toBeGreaterThan(200);
    expect(rightR).toBeLessThan(56);
    expect(topG).toBeGreaterThan(200);
    expect(bottomG).toBeLessThan(56);
  });

  it('bends diagonally in the rounded corners', () => {
    const [r, g] = at(displacementPixels(shape), 5, 5) as [number, number];
    expect(r).toBeGreaterThan(128);
    expect(g).toBeGreaterThan(128);
  });
});
