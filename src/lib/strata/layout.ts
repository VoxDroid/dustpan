/** Where the layers of a column and the rows of its log are. Plain numbers, no drawing. */

export interface Layer {
  id: number;
  y0: number;
  y1: number;
}

export interface Band {
  ids: number[];
  sizes: number[];
}

/**
 * Stacks the layers of each band between `top` and `bottom`, true to size.
 * Bands (what is safe, what needs a look) are kept apart by a gap.
 */
export function stack(bands: Band[], top: number, bottom: number, gap = 12): Layer[] {
  const filled = bands.filter((band) => band.ids.length > 0);
  const total = filled.reduce((sum, band) => sum + band.sizes.reduce((a, b) => a + b, 0), 0);
  const room = Math.max(0, bottom - top - gap * Math.max(0, filled.length - 1));
  const out: Layer[] = [];
  let y = top;
  for (const band of filled) {
    band.ids.forEach((id, i) => {
      const next = y + (total ? (band.sizes[i]! / total) * room : 0);
      out.push({ id, y0: y, y1: next });
      y = next;
    });
    y += gap;
  }
  return out;
}
