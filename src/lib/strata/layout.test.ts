import { describe, expect, it } from "vitest";
import { stack } from "./layout";

describe("the column", () => {
  it("is true to size", () => {
    expect(stack([300, 100], 0, 400)).toEqual([
      { id: 0, y0: 0, y1: 300 },
      { id: 1, y0: 300, y1: 400 },
    ]);
  });

  it("survives emptiness", () => {
    expect(stack([], 0, 400)).toEqual([]);
    expect(stack([0], 0, 400)).toEqual([{ id: 0, y0: 0, y1: 0 }]);
  });
});
