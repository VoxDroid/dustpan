import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { rockOf, type Rock } from "../kinds";
import { pass, stubDom } from "../../test/dom";
import { drawLayer, drawRibbon, palette, prepare, type LayerLook } from "./draw";
import { Glide } from "./motion";
import { marks } from "./pattern";

let dom: ReturnType<typeof stubDom>;

beforeEach(() => {
  vi.useFakeTimers();
  dom = stubDom();
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const ROCKS: Rock[] = [
  "schist", "brick", "shale", "pebble", "sand", "granite", "slate", "basalt", "lamina", "silt", "breccia",
  "block", "marl", "gneiss", "soil", "plain", "video", "pictures", "sound", "programs", "archives", "disks",
  "documents", "code",
]; // prettier-ignore

const context = () => prepare(document.createElement("canvas"), 100, 100);
const layer = (more: Partial<LayerLook> = {}): LayerLook => ({
  rock: "brick",
  key: "k",
  y0: 0,
  y1: 40,
  above: 20,
  below: 20,
  taken: 0,
  strong: false,
  ...more,
});
const made = (name: string) => dom.calls.filter((c) => c.name === name).length;

describe("rocks", () => {
  it("has marks for every kind, and ground for what has none", () => {
    for (const rock of ROCKS)
      expect(() => marks(rock, { x: 0, y: 0, w: 120, h: 80 }, 7), rock).not.toThrow();
    expect(rockOf(null)).toBe("soil");
    expect(rockOf("no-such-rule")).toBe("soil");
  });
});

describe("drawing", () => {
  it("sizes a canvas for the screen, once", () => {
    const canvas = document.createElement("canvas");
    vi.stubGlobal("devicePixelRatio", 0);
    prepare(canvas, 100, 50);
    expect([canvas.width, canvas.height]).toEqual([100, 50]);
    vi.stubGlobal("devicePixelRatio", 2);
    prepare(canvas, 100, 50);
    expect([canvas.width, canvas.height]).toEqual([200, 100]);
    prepare(canvas, 100, 50);
    expect(canvas.width).toBe(200);
  });

  it("draws nothing of a layer without height, and only colour for a sliver", () => {
    const p = palette(document.documentElement);
    const c = context();
    dom.calls.length = 0;
    drawLayer(c, p, 0, 50, layer({ y1: 0 }));
    expect(dom.calls).toHaveLength(0);
    drawLayer(c, p, 0, 50, layer({ y1: 1 }));
    drawLayer(c, p, 0, 50, layer({ y1: 1, taken: 1 }));
    expect(dom.calls.map((c) => c.name)).toEqual(["fillRect", "fillRect"]);
  });

  it("runs veins through a layer, and ties off what is taken", () => {
    const p = palette(document.documentElement);
    const c = context();
    dom.calls.length = 0;
    drawLayer(
      c,
      p,
      0,
      100,
      layer({
        strong: true,
        veins: [
          { rock: "sand", share: 0.001 },
          { rock: "schist", share: 0.3 },
          { rock: "shale", share: 0.69 },
        ],
      }),
    );
    expect(made("clip")).toBe(2);
    dom.calls.length = 0;
    drawLayer(c, p, 0, 100, layer({ y1: 2.5, taken: 0.5, veins: [{ rock: "sand", share: 0.4 }] }));
    expect(made("fill")).toBe(0);
    expect(made("lineTo")).toBeGreaterThan(0);
    drawLayer(c, p, 0, 100, layer({ taken: 1 }));
  });

  it("draws a ribbon, taken or not", () => {
    const p = palette(document.documentElement);
    const c = context();
    const ribbon = { rock: "soil" as const, x0: 0, x1: 100, a0: 0, a1: 9, b0: 0, b1: 9, strong: 0 };
    dom.calls.length = 0;
    drawRibbon(c, p, { ...ribbon, taken: 0 });
    expect(made("fill")).toBe(1);
    drawRibbon(c, p, { ...ribbon, taken: 1 });
    expect(made("fill")).toBe(3);
  });
});

describe("gliding", () => {
  it("gets there over some frames, and then rests", async () => {
    const draw = vi.fn();
    const glide = new Glide(draw);
    glide.to("a", 100, 0);
    expect(glide.has("a")).toBe(true);
    await pass(16);
    expect(glide.get("a")).toBeGreaterThan(0);
    expect(glide.get("a")).toBeLessThan(100);
    glide.to("a", 100);
    await pass(5000);
    expect(glide.get("a")).toBe(100);
    const drawn = draw.mock.calls.length;
    await pass(500);
    expect(draw.mock.calls.length).toBe(drawn);
    glide.keep(new Set());
    expect(glide.has("a")).toBe(false);
    expect(glide.get("a", 3)).toBe(3);
  });

  it("jumps when motion is not wanted", () => {
    dom.media.matches = true;
    const glide = new Glide(() => {});
    glide.to("a", 100, 0);
    expect(glide.get("a")).toBe(100);
    glide.stop();
  });

  it("works where there is nothing to ask about motion", () => {
    vi.stubGlobal("matchMedia", undefined);
    const glide = new Glide(
      () => {},
      0.1,
      () => false,
    );
    glide.to("a", 1, 0);
    expect(glide.get("a")).toBe(0);
    glide.stop();
  });
});
