import { describe, expect, it } from "vitest";
import { stack } from "./layout";

describe("the column", () => {
  it("is true to size", () => {
    const layers = stack([{ ids: [7, 8], sizes: [300, 100] }], 0, 400);
    expect(layers).toEqual([
      { id: 7, y0: 0, y1: 300 },
      { id: 8, y0: 300, y1: 400 },
    ]);
  });

  it("keeps bands apart without cheating on their sizes", () => {
    const bands = [
      { ids: [1], sizes: [50] },
      { ids: [2], sizes: [150] },
    ];
    const [a, b] = stack(bands, 10, 222, 12);
    expect(b!.y0 - a!.y1).toBe(12);
    expect((b!.y1 - b!.y0) / (a!.y1 - a!.y0)).toBeCloseTo(3);
    expect(b!.y1).toBeCloseTo(222);
  });

  it("survives emptiness", () => {
    expect(stack([], 0, 400)).toEqual([]);
    expect(stack([{ ids: [1], sizes: [0] }], 0, 400)).toEqual([{ id: 1, y0: 0, y1: 0 }]);
  });
});
