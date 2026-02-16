/** Where the layers of a column and the rows of its log are. Plain numbers, no drawing. */

export interface Layer {
  id: number;
  y0: number;
  y1: number;
}

/** Stacks layers between `top` and `bottom`, true to size. */
export function stack(sizes: number[], top: number, bottom: number): Layer[] {
  const total = sizes.reduce((a, b) => a + b, 0);
  const room = Math.max(0, bottom - top);
  let y = top;
  return sizes.map((size, id) => {
    const layer = { id, y0: y, y1: y + (total ? (size / total) * room : 0) };
    y = layer.y1;
    return layer;
  });
}
