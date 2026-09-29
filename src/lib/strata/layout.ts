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
 * Bands (what is safe, what needs a look) are kept apart by a gap. What is `missing`
 * leaves air at the top: when something goes, everything above it sinks.
 */
export function stack(bands: Band[], top: number, bottom: number, gap = 12, missing = 0): Layer[] {
  const filled = bands.filter((band) => band.ids.length > 0);
  const total = missing + filled.reduce((sum, band) => sum + band.sizes.reduce((a, b) => a + b, 0), 0);
  const room = Math.max(0, bottom - top - gap * Math.max(0, filled.length - 1));
  const out: Layer[] = [];
  let y = top + (total ? (missing / total) * room : 0);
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

/** Round steps for the ruler: about one mark every `apart` pixels. */
export function ruler(total: number, pixels: number, apart = 64): number[] {
  if (total <= 0 || pixels <= 0) return [];
  const wanted = (total / pixels) * apart;
  const unit = 1024 ** Math.max(0, Math.floor(Math.log(wanted) / Math.log(1024)));
  const step = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1024].find((n) => n * unit >= wanted)! * unit;
  const out: number[] = [];
  for (let at = 0; at < total; at += step) out.push(at);
  return out;
}

/** Offsets of rows with different heights, and which of them are in view. */
export class Rows {
  readonly offsets: Float64Array;

  constructor(heights: readonly number[]) {
    this.offsets = new Float64Array(heights.length + 1);
    heights.forEach((height, i) => (this.offsets[i + 1] = this.offsets[i]! + height));
  }

  get length() {
    return this.offsets.length - 1;
  }

  get height() {
    return this.offsets[this.length]!;
  }

  /** The row at a height, found by halving. */
  at(y: number): number {
    let low = 0;
    let high = this.length - 1;
    while (low < high) {
      const middle = (low + high + 1) >> 1;
      if (this.offsets[middle]! <= y) low = middle;
      else high = middle - 1;
    }
    return Math.max(0, low);
  }

  /** First and one past the last row that touch the view. */
  within(top: number, height: number): [number, number] {
    if (!this.length) return [0, 0];
    return [this.at(top), Math.min(this.length, this.at(top + height) + 1)];
  }
}
