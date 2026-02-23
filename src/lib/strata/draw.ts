/** Draws a column of layers. */
import type { Rock } from "../kinds";
import { type Box, marks, seedOf } from "./pattern";

export interface Palette {
  paper: string;
  ink: string;
  mid: string;
  line: string;
  mark: string;
  faintMark: string;
  pigment: Record<Rock, string>;
}

const ROCKS: Rock[] = [
  "schist", "brick", "shale", "pebble", "sand", "granite", "slate", "basalt",
  "lamina", "silt", "breccia", "block", "marl", "gneiss", "soil", "plain",
]; // prettier-ignore

const GROUND = new Set<Rock>(["soil", "plain"]);

export function palette(of: Element): Palette {
  const css = getComputedStyle(of);
  const get = (name: string) => css.getPropertyValue(name).trim();
  return {
    paper: get("--paper"),
    ink: get("--ink"),
    mid: get("--mid"),
    line: get("--line"),
    mark: get("--mark"),
    faintMark: get("--faint-mark"),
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

export interface LayerLook {
  rock: Rock;
  key: string;
  y0: number;
  y1: number;
}

/** Fills a box with a rock: its colour, and its marks in ink. */
function paint(c: CanvasRenderingContext2D, p: Palette, rock: Rock, box: Box, key: string, marked: boolean) {
  c.fillStyle = p.pigment[rock];
  c.fillRect(box.x, box.y, box.w, box.h);
  if (!marked) return;
  const { lines, dots } = marks(rock, box, seedOf(key));
  c.strokeStyle = c.fillStyle = GROUND.has(rock) ? p.faintMark : p.mark;
  c.lineWidth = 0.85;
  c.stroke(lines);
  c.fill(dots);
}

export function drawLayer(c: CanvasRenderingContext2D, p: Palette, x: number, w: number, layer: LayerLook) {
  const h = layer.y1 - layer.y0;
  if (h <= 0) return;
  const shape = new Path2D();
  shape.rect(x, layer.y0, w, h);
  c.save();
  c.clip(shape);
  paint(c, p, layer.rock, { x, y: layer.y0 - 3, w, h: h + 6 }, layer.key, h > 3);
  c.restore();
  c.strokeStyle = p.ink;
  c.lineWidth = h > 4 ? 1 : 0.6;
  c.stroke(shape);
}
