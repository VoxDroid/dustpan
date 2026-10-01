import { describe, expect, it } from "vitest";
import { Rows, ruler, stack } from "./layout";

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

  it("sinks when something has gone", () => {
    const [a, b] = stack([{ ids: [1, 2], sizes: [0, 100] }], 0, 400, 12, 300);
    expect(a).toEqual({ id: 1, y0: 300, y1: 300 });
    expect(b).toEqual({ id: 2, y0: 300, y1: 400 });
  });

  it("survives emptiness", () => {
    expect(stack([], 0, 400)).toEqual([]);
    expect(stack([{ ids: [1], sizes: [0] }], 0, 400)).toEqual([{ id: 1, y0: 0, y1: 0 }]);
  });
});

describe("the ruler", () => {
  it("has round steps", () => {
    const GB = 1024 ** 3;
    expect(ruler(141 * GB, 640).map((at) => at / GB)).toEqual([0, 20, 40, 60, 80, 100, 120, 140]);
    expect(ruler(0, 640)).toEqual([]);
  });
});

describe("the rows", () => {
  const rows = new Rows([74, 54, 54, 54, 74, 48]);

  it("knows what is in view", () => {
    expect(rows.height).toBe(358);
    expect(rows.within(0, 100)).toEqual([0, 2]);
    expect(rows.within(130, 60)).toEqual([2, 4]);
    expect(rows.within(350, 100)).toEqual([5, 6]);
    expect(new Rows([]).within(0, 100)).toEqual([0, 0]);
  });

  it("finds a row among very many at once", () => {
    const many = new Rows(Array.from({ length: 100_000 }, () => 54));
    expect(many.at(54 * 77_777 + 3)).toBe(77_777);
  });
});
