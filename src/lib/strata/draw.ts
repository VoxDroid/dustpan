/** Draws a column of layers and the ribbons that lead from them to their rows. */
import type { Rock } from "../kinds";
import { type Box, marks, seedOf } from "./pattern";

export interface Palette {
  paper: string;
  ink: string;
  mid: string;
  line: string;
  tape: string;
  mark: string;
  faintMark: string;
  ribbon: number;
  pigment: Record<Rock, string>;
}

const ROCKS: Rock[] = [
  "schist", "brick", "shale", "pebble", "sand", "granite", "slate", "basalt",
  "lamina", "silt", "breccia", "block", "marl", "gneiss", "soil", "plain",
  "video", "pictures", "sound", "programs", "archives", "disks", "documents", "code",
]; // prettier-ignore

const GROUND = new Set<Rock>([
  "soil",
  "plain",
  "video",
  "pictures",
  "sound",
  "programs",
  "archives",
  "disks",
  "documents",
  "code",
]);

export function palette(of: Element): Palette {
  const css = getComputedStyle(of);
  const get = (name: string) => css.getPropertyValue(name).trim();
  return {
    paper: get("--paper"),
    ink: get("--ink"),
    mid: get("--mid"),
    line: get("--line"),
    tape: get("--tape"),
    mark: get("--mark"),
    faintMark: get("--faint-mark"),
    ribbon: Number(get("--ribbon")),
    pigment: Object.fromEntries(ROCKS.map((rock) => [rock, get(`--${rock}`)])) as Record<Rock, string>,
  };
}

/** Sizes a canvas for the screen and returns a context in CSS pixels. */
export function prepare(canvas: HTMLCanvasElement, width: number, height: number): CanvasRenderingContext2D {
  const scale = window.devicePixelRatio || 1;
  const w = Math.round(width * scale);
  const h = Math.round(height * scale);
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
  const c = canvas.getContext("2d")!;
  c.setTransform(scale, 0, 0, scale, 0, 0);
  c.clearRect(0, 0, width, height);
  return c;
}

/** How far the contact between two layers strays from a straight line. */
function contact(seed: number, x: number, strength: number): number {
  return (Math.sin(x * 0.062 + (seed % 97)) * 1.25 + Math.sin(x * 0.171 + (seed % 31)) * 0.65) * strength;
}

export interface LayerLook {
  rock: Rock;
  key: string;
  y0: number;
  y1: number;
  /** Heights of the neighbours; 0 at the edge of a band, where the contact is straight. */
  above: number;
  below: number;
  /** 0 is solid rock, 1 is taken out. */
  taken: number;
  strong: boolean;
  /** Other rock that runs through it, by its share of the width, from the right. */
  veins?: { rock: Rock; share: number }[];
}

const wavy = (a: number, b: number) => Math.max(0, Math.min(1, (Math.min(a, b) - 5) / 9));

function outline(x: number, w: number, layer: LayerLook): Path2D {
  const h = layer.y1 - layer.y0;
  const top = wavy(h, layer.above);
  const bottom = wavy(h, layer.below);
  const path = new Path2D();
  const steps = 18;
  // The seed of a contact comes from its height, so both layers draw the same line.
  const topSeed = Math.round(layer.y0 * 7);
  const bottomSeed = Math.round(layer.y1 * 7);
  path.moveTo(x, layer.y0 + contact(topSeed, 0, top));
  for (let i = 1; i <= steps; i++)
    path.lineTo(x + (w * i) / steps, layer.y0 + contact(topSeed, (w * i) / steps, top));
  for (let i = steps; i >= 0; i--)
    path.lineTo(x + (w * i) / steps, layer.y1 + contact(bottomSeed, (w * i) / steps, bottom));
  path.closePath();
  return path;
}

/** Fills a box with a rock: its colour, and its marks in ink. */
function paint(
  c: CanvasRenderingContext2D,
  p: Palette,
  rock: Rock,
  box: Box,
  key: string,
  marked: boolean,
  strong: boolean,
) {
  c.fillStyle = p.pigment[rock];
  c.fillRect(box.x, box.y, box.w, box.h);
  if (!marked) return;
  const { lines, dots } = marks(rock, box, seedOf(key));
  c.strokeStyle = c.fillStyle = GROUND.has(rock) ? p.faintMark : p.mark;
  c.lineWidth = strong ? 1.1 : 0.85;
  c.stroke(lines);
  c.fill(dots);
}

export function drawLayer(c: CanvasRenderingContext2D, p: Palette, x: number, w: number, layer: LayerLook) {
  const h = layer.y1 - layer.y0;
  if (h <= 0) return;
  if (h < 1.4) {
    // Thinner than a line: only its colour, so that hundreds of them become a fine band.
    c.fillStyle = layer.taken > 0.5 ? p.tape : p.pigment[layer.rock];
    c.fillRect(x, layer.y0, w, Math.max(h, 0.6));
    return;
  }
  const shape = outline(x, w, layer);
  const solid = 1 - layer.taken;
  c.save();
  c.clip(shape);
  if (solid > 0) {
    c.globalAlpha = solid;
    paint(c, p, layer.rock, { x, y: layer.y0 - 3, w, h: h + 6 }, layer.key, h > 3, layer.strong);
    let right = x + w;
    for (const vein of layer.veins ?? []) {
      const width = vein.share * w;
      if (width < 0.5) continue;
      c.save();
      if (right - width > x + 1) {
        const side = new Path2D();
        const wave = (y: number) => right - width + contact(seedOf(layer.key), y, Math.min(1, width / 12));
        side.moveTo(wave(-3), layer.y0 - 3);
        for (let y = 0; y <= h + 6; y += 5) side.lineTo(wave(y), layer.y0 - 3 + y);
        c.lineWidth = 0.9;
        c.strokeStyle = p.ink;
        const shape = new Path2D(side);
        shape.lineTo(right, layer.y1 + 3);
        shape.lineTo(right, layer.y0 - 3);
        shape.closePath();
        c.clip(shape);
        paint(
          c,
          p,
          vein.rock,
          { x: right - width - 3, y: layer.y0 - 3, w: width + 3, h: h + 6 },
          layer.key + vein.rock,
          h > 3,
          layer.strong,
        );
        c.restore();
        if (h > 3) c.stroke(side);
      } else {
        paint(
          c,
          p,
          vein.rock,
          { x, y: layer.y0 - 3, w: right - x, h: h + 6 },
          layer.key + vein.rock,
          h > 3,
          layer.strong,
        );
        c.restore();
      }
      right -= width;
    }
  }
  if (layer.taken > 0) {
    // What is picked is gone from the column already: a hole, tied off with tape.
    c.globalAlpha = layer.taken;
    c.strokeStyle = p.tape;
    c.lineWidth = 1.1;
    c.beginPath();
    for (let i = -h; i < w; i += 9) {
      c.moveTo(x + i, layer.y1 + 3);
      c.lineTo(x + i + h + 6, layer.y0 - 3);
    }
    c.stroke();
  }
  c.restore();
  c.strokeStyle = p.ink;
  c.lineWidth = h > 4 ? (layer.strong ? 1.8 : 1) : 0.6;
  c.stroke(shape);
}

export interface RibbonLook {
  rock: Rock;
  x0: number;
  x1: number;
  a0: number;
  a1: number;
  b0: number;
  b1: number;
  taken: number;
  strong: number;
}

/** The band of colour from a layer (a) to its row (b). */
export function drawRibbon(c: CanvasRenderingContext2D, p: Palette, r: RibbonLook) {
  const reach = (r.x1 - r.x0) * 0.55;
  const path = new Path2D();
  path.moveTo(r.x0, r.a0);
  path.bezierCurveTo(r.x0 + reach, r.a0, r.x1 - reach, r.b0, r.x1, r.b0);
  path.lineTo(r.x1, r.b1);
  path.bezierCurveTo(r.x1 - reach, r.b1, r.x0 + reach, r.a1, r.x0, r.a1);
  path.closePath();
  c.fillStyle = p.pigment[r.rock];
  c.globalAlpha = p.ribbon * (1 - r.taken * 0.75) + r.strong * 0.22;
  c.fill(path);
  if (r.taken > 0) {
    c.fillStyle = p.tape;
    c.globalAlpha = r.taken * (0.2 + r.strong * 0.12);
    c.fill(path);
  }
  c.globalAlpha = 1;
  c.strokeStyle = r.taken > 0.5 ? p.tape : p.line;
  c.lineWidth = r.taken > 0.5 ? 0.9 : 0.6;
  c.stroke(path);
}
