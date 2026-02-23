/**
 * Rock patterns, as on a geologist's log sheet. Every mark is placed by a seed, not repeated as a tile,
 * so that two layers of one kind look alike but never the same.
 */
import type { Rock } from "../kinds";

export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** A small, fast, repeatable random source (mulberry32). */
export function random(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function seedOf(text: string): number {
  let hash = 2166136261;
  for (let i = 0; i < text.length; i++) hash = Math.imul(hash ^ text.charCodeAt(i), 16777619);
  return hash >>> 0;
}

type Marks = (path: Path2D, dots: Path2D, box: Box, next: () => number) => void;

const MARKS: Record<Rock, Marks> = {
  // Folded rock: long lines that buckle together.
  schist(p, _d, b, next) {
    const phase = next() * 6;
    const fold = 11 + next() * 3;
    for (let y = -4; y < b.h + 6; y += 6.5) {
      const lift = Math.sin(y * 0.03 + phase) * 1.6;
      let first = true;
      for (let x = -4; x <= b.w + 4; x += fold / 2) {
        const peak = Math.round((x + 4) / (fold / 2)) % 2 ? -2.4 : 2.4;
        const px = b.x + x + Math.sin(y * 0.05 + phase) * 3;
        const py = b.y + y + peak + lift * Math.sin(x * 0.04 + phase);
        if (first) p.moveTo(px, py);
        else p.lineTo(px, py);
        first = false;
      }
    }
  },
  brick() {},
  shale() {},
  pebble() {},
  sand() {},
  granite() {},
  slate() {},
  basalt() {},
  lamina() {},
  silt() {},
  breccia() {},
  block() {},
  marl() {},
  gneiss() {},
  soil() {},
  plain() {},
};

/** The marks of one layer, to be stroked and filled inside its outline. */
export function marks(rock: Rock, box: Box, seed: number): { lines: Path2D; dots: Path2D } {
  const lines = new Path2D();
  const dots = new Path2D();
  MARKS[rock](lines, dots, box, random(seed));
  return { lines, dots };
}
