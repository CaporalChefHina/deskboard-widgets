/**
 * Displacement map of a liquid glass pane (an SVG `feDisplacementMap` input): a rounded
 * rectangle whose bezel bends light like a convex lens. In the bezel each pixel takes its
 * colour from further inside, most at the very edge; the flat middle is left alone.
 *
 * Red encodes the X shift, green the Y shift: 128 is none, 0 and 255 are ±scale/2.
 */
export type GlassShape = { width: number; height: number; radius: number; bezel: number };

/** Signed distance to the rounded rectangle's edge (negative inside) and its outward normal. */
function edge(x: number, y: number, s: GlassShape): { d: number; nx: number; ny: number } {
  const hw = s.width / 2;
  const hh = s.height / 2;
  const r = Math.min(s.radius, hw, hh);
  const px = x - hw;
  const py = y - hh;
  const qx = Math.abs(px) - (hw - r);
  const qy = Math.abs(py) - (hh - r);
  const sx = Math.sign(px) || 1;
  const sy = Math.sign(py) || 1;
  if (qx > 0 && qy > 0) {
    const len = Math.hypot(qx, qy);
    return { d: len - r, nx: (qx / len) * sx, ny: (qy / len) * sy };
  }
  return qx > qy ? { d: qx - r, nx: sx, ny: 0 } : { d: qy - r, nx: 0, ny: sy };
}

/**
 * How far into the bezel a pixel bends light, from 1 at the edge to 0 where the glass
 * turns flat: the slope of a squircle-like convex surface, steep at the rim.
 */
export function bend(depth: number): number {
  const t = Math.min(1, Math.max(0, depth));
  return Math.pow(1 - t, 2.5);
}

/** RGBA pixels of the map for a pane of `shape` (in pixels). */
export function displacementPixels(shape: GlassShape): Uint8ClampedArray {
  const { width, height, bezel } = shape;
  const pixels = new Uint8ClampedArray(width * height * 4);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const { d, nx, ny } = edge(x + 0.5, y + 0.5, shape);
      // Inside: depth into the bezel from 0 (edge) to 1. Outside the pane: no shift.
      const amount = d > 0 ? 0 : bend(-d / bezel);
      const i = (y * width + x) * 4;
      // Sample further inside: against the outward normal.
      pixels[i] = Math.round(128 - nx * amount * 127);
      pixels[i + 1] = Math.round(128 - ny * amount * 127);
      pixels[i + 2] = 128;
      pixels[i + 3] = 255;
    }
  }
  return pixels;
}
