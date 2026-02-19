/** Draws a column of layers. */
import type { Rock } from "../kinds";

export interface Palette {
  paper: string;
  ink: string;
  mid: string;
  line: string;
  pigment: Record<Rock, string>;
}

const ROCKS: Rock[] = [
  "schist", "brick", "shale", "pebble", "sand", "granite", "slate", "basalt",
  "lamina", "silt", "breccia", "block", "marl", "gneiss", "soil", "plain",
]; // prettier-ignore

export function palette(of: Element): Palette {
  const css = getComputedStyle(of);
  const get = (name: string) => css.getPropertyValue(name).trim();
  return {
    paper: get("--paper"),
    ink: get("--ink"),
    mid: get("--mid"),
    line: get("--line"),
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
  y0: number;
  y1: number;
}

export function drawLayer(c: CanvasRenderingContext2D, p: Palette, x: number, w: number, layer: LayerLook) {
  const h = layer.y1 - layer.y0;
  if (h <= 0) return;
  const shape = new Path2D();
  shape.rect(x, layer.y0, w, h);
  c.fillStyle = p.pigment[layer.rock];
  c.fill(shape);
  c.strokeStyle = p.ink;
  c.lineWidth = h > 4 ? 1 : 0.6;
  c.stroke(shape);
}
