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

const line = (p: Path2D, x0: number, y0: number, x1: number, y1: number) => {
  p.moveTo(x0, y0);
  p.lineTo(x1, y1);
};

/** Calls `at` for every cell of a grid that is a little out of line. */
function scatter(b: Box, dx: number, dy: number, next: () => number, at: (x: number, y: number) => void) {
  for (let row = 0, y = dy / 2; y < b.h + dy; row++, y += dy) {
    for (let x = row % 2 ? 0 : dx / 2; x < b.w + dx; x += dx) {
      at(b.x + x + (next() - 0.5) * dx * 0.6, b.y + y + (next() - 0.5) * dy * 0.6);
    }
  }
}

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
  // Courses of blocks with uneven joints.
  brick(p, _d, b, next) {
    const course = 8;
    for (let y = 0; y < b.h + course; y += course) {
      line(p, b.x, b.y + y, b.x + b.w, b.y + y);
      for (let x = next() * 16; x < b.w; x += 13 + next() * 9)
        line(p, b.x + x, b.y + y, b.x + x, b.y + y + course);
    }
  },
  // Short flat dashes.
  shale(p, _d, b, next) {
    scatter(b, 17, 5.5, next, (x, y) => line(p, x - 4 - next() * 2, y, x + 3 + next() * 3, y));
  },
  // Rounded stones of many sizes.
  pebble(p, _d, b, next) {
    scatter(b, 13, 11, next, (x, y) => {
      const r = 1.6 + next() * 3.2;
      p.moveTo(x + r, y);
      p.ellipse(x, y, r, r * (0.65 + next() * 0.3), next() * 0.6 - 0.3, 0, Math.PI * 2);
    });
  },
  sand(_p, d, b, next) {
    scatter(b, 5.4, 5, next, (x, y) => d.rect(x, y, 0.9 + next() * 0.7, 0.9 + next() * 0.7));
  },
  granite(p, d, b, next) {
    scatter(b, 15, 13, next, (x, y) => {
      if (next() < 0.3) return d.rect(x, y, 1.3, 1.3);
      const r = 2 + next() * 1.2;
      line(p, x - r, y, x + r, y);
      line(p, x, y - r, x, y + r);
    });
  },
  // Broken lines that all dip the same way.
  slate(p, _d, b, next) {
    for (let x = -b.h; x < b.w + 8; x += 5.5) {
      let t = next() * 10;
      while (t < b.h + 8) {
        const run = 9 + next() * 22;
        line(
          p,
          b.x + x + t,
          b.y + b.h - t,
          b.x + x + Math.min(t + run, b.h + 8),
          b.y + b.h - Math.min(t + run, b.h + 8),
        );
        t += run + 3;
      }
    }
  },
  // Columns.
  basalt(p, _d, b, next) {
    for (let x = 3; x < b.w; x += 6 + next() * 2) {
      for (let y = -next() * 20; y < b.h; ) {
        const run = 14 + next() * 24;
        line(p, b.x + x, b.y + Math.max(0, y), b.x + x, b.y + Math.min(b.h, y + run));
        y += run + 2.5;
      }
    }
  },
  // Thin beds of changing thickness.
  lamina(p, _d, b, next) {
    for (let y = 2; y < b.h; y += 1.8 + next() * 4.2) line(p, b.x, b.y + y, b.x + b.w, b.y + y);
  },
  silt(_p, d, b, next) {
    scatter(b, 9, 6, next, (x, y) => {
      d.rect(x, y, 1, 1);
      d.rect(x + 2.6, y, 1, 1);
    });
  },
  // Sharp fragments.
  breccia(p, _d, b, next) {
    scatter(b, 14, 11, next, (x, y) => {
      const turn = next() * 6;
      const r = 2.4 + next() * 2.6;
      for (let i = 0; i <= 3; i++) {
        const a = turn + (i % 3) * 2.1;
        if (i) p.lineTo(x + Math.cos(a) * r, y + Math.sin(a) * r * 0.8);
        else p.moveTo(x + Math.cos(a) * r, y + Math.sin(a) * r * 0.8);
      }
    });
  },
  block(p, _d, b, next) {
    scatter(b, 17, 11, next, (x, y) => {
      const w = 5 + next() * 6;
      const h = 3 + next() * 3;
      p.roundRect(x - w / 2, y - h / 2, w, h, 1.2);
    });
  },
  marl(p, _d, b, next) {
    scatter(b, 13, 10, next, (x, y) => {
      line(p, x - 2, y - 2, x + 2, y + 2);
      line(p, x + 2, y - 2, x - 2, y + 2);
    });
  },
  gneiss(p, d, b, next) {
    const phase = next() * 6;
    for (let y = 3; y < b.h + 4; y += 7) {
      p.moveTo(b.x, b.y + y + Math.sin(phase + y) * 1.5);
      for (let x = 6; x <= b.w + 6; x += 6)
        p.lineTo(b.x + x, b.y + y + Math.sin(x * 0.09 + phase + y * 0.2) * 1.7);
    }
    scatter(b, 20, 14, next, (x, y) => d.rect(x, y, 2.4, 1.1));
  },
  // Everything that is not a find: ground, with a few roots and stones.
  soil(p, d, b, next) {
    scatter(b, 8, 7, next, (x, y) => {
      const what = next();
      if (what < 0.5) d.rect(x, y, 1, 1);
      else if (what > 0.965) {
        const r = 1.5 + next() * 2;
        p.moveTo(x + r, y);
        p.ellipse(x, y, r, r * 0.7, 0, 0, Math.PI * 2);
      }
    });
  },
  plain() {},
  // Ordinary ground by what most of it is: quieter than the rocks, so that those stand out.
  video(p, _d, b, next) {
    // Strips of frames.
    for (let y = 5; y < b.h; y += 13) {
      const shift = next() * 12;
      for (let x = -shift; x < b.w; x += 12) p.rect(b.x + x, b.y + y, 8, 5.5);
    }
  },
  pictures(p, _d, b, next) {
    scatter(b, 20, 15, next, (x, y) => {
      p.rect(x - 4, y - 3, 8, 6);
      line(p, x - 4, y + 3, x + 0.5, y - 0.5);
      line(p, x + 0.5, y - 0.5, x + 4, y + 3);
    });
  },
  sound(p, _d, b, next) {
    for (let y = 8; y < b.h + 4; y += 14) {
      for (let x = 3; x < b.w; x += 4.5) {
        const h = 1 + next() ** 2 * 5;
        line(p, b.x + x, b.y + y - h, b.x + x, b.y + y + h);
      }
    }
  },
  programs(p, d, b, next) {
    scatter(b, 15, 13, next, (x, y) => {
      p.moveTo(x + 2.6, y);
      p.arc(x, y, 2.6, 0, Math.PI * 2);
      d.rect(x - 0.5, y - 0.5, 1, 1);
    });
  },
  archives(p, _d, b, next) {
    scatter(b, 16, 10, next, (x, y) => {
      line(p, x - 4, y - 1.4, x + 4, y - 1.4);
      line(p, x - 4, y + 1.4, x + 4, y + 1.4);
    });
  },
  disks(p, _d, b, next) {
    scatter(b, 22, 16, next, (x, y) => {
      p.moveTo(x + 5.5, y);
      p.ellipse(x, y, 5.5, 2.2, 0, 0, Math.PI * 2);
      line(p, x - 5.5, y, x - 5.5, y + 4);
      p.ellipse(x, y + 4, 5.5, 2.2, 0, Math.PI, 0, true);
      p.lineTo(x + 5.5, y);
    });
  },
  documents(p, _d, b, next) {
    for (let y = 4; y < b.h; y += 5) {
      for (let x = 4 + next() * 10; x < b.w - 6; ) {
        const run = 5 + next() * 18;
        line(p, b.x + x, b.y + y, b.x + Math.min(b.w - 4, x + run), b.y + y);
        x += run + 4;
      }
    }
  },
  code(p, _d, b, next) {
    for (let y = 4; y < b.h; y += 5) {
      const from = 5 + Math.floor(next() * 5) * 9;
      line(p, b.x + from, b.y + y, b.x + Math.min(b.w - 4, from + 12 + next() * 70), b.y + y);
    }
  },
};

/** The marks of one layer, to be stroked and filled inside its outline. */
export function marks(rock: Rock, box: Box, seed: number): { lines: Path2D; dots: Path2D } {
  const lines = new Path2D();
  const dots = new Path2D();
  MARKS[rock](lines, dots, box, random(seed));
  return { lines, dots };
}
