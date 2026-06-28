<script lang="ts">
  import type { Rock } from "../kinds";
  import { palette, prepare } from "./draw";
  import { marks, seedOf } from "./pattern";

  interface Props {
    /** Pieces from left to right, each as wide as its share. */
    pieces: { key: string; rock: Rock; size: number }[];
    width: number;
    height: number;
    theme: string;
    framed?: boolean;
  }

  let { pieces, width, height, theme, framed = true }: Props = $props();
  let canvas: HTMLCanvasElement;

  $effect(() => {
    void theme;
    const p = palette(document.documentElement);
    const c = prepare(canvas, width, height);
    const total = pieces.reduce((sum, piece) => sum + piece.size, 0) || 1;
    let x = 0;
    for (const piece of pieces) {
      const w = (piece.size / total) * width;
      c.save();
      c.beginPath();
      c.rect(x, 0, w, height);
      c.clip();
      c.fillStyle = p.pigment[piece.rock];
      c.fillRect(x, 0, w, height);
      if (w > 3) {
        const { lines, dots } = marks(piece.rock, { x, y: 0, w, h: height }, seedOf(piece.key));
        c.strokeStyle = c.fillStyle = p.mark;
        c.lineWidth = 0.85;
        c.stroke(lines);
        c.fill(dots);
      }
      c.restore();
      if (x > 0 && w > 1.5) {
        c.fillStyle = p.ink;
        c.fillRect(x - 0.5, 0, 1, height);
      }
      x += w;
    }
    if (framed) {
      c.strokeStyle = p.ink;
      c.lineWidth = 1.2;
      c.strokeRect(0.6, 0.6, width - 1.2, height - 1.2);
    }
  });
</script>

<canvas bind:this={canvas} style:width="{width}px" style:height="{height}px" aria-hidden="true"></canvas>

<style>
  canvas {
    display: block;
  }
</style>
