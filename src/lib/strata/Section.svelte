<script module lang="ts">
  import type { Rock } from "../kinds";

  /** One row of the log. Rows with a layer are also part of the column at the left. */
  export interface SectionRow {
    key: string;
    height: number;
    layer?: { size: number; rock: Rock; band: number };
  }
</script>

<script lang="ts" generics="Row extends SectionRow">
  import { onMount, type Snippet } from "svelte";
  import { drawLayer, palette, prepare, type Palette } from "./draw";
  import { stack } from "./layout";

  interface Props {
    rows: Row[];
    row: Snippet<[Row, number]>;
    label: string;
    cursor?: string | null;
    onkeydown?: (event: KeyboardEvent) => void;
  }

  let { rows, row, label, cursor = null, onkeydown }: Props = $props();

  const TOP = 10;
  const BOTTOM = 18;

  let width = $state(0);
  let height = $state(0);

  const gutter = 16;
  const column = 128;

  let canvas: HTMLCanvasElement;
  let colours: Palette | undefined;

  const layered = $derived(rows.filter((r) => r.layer));
  const bands = $derived.by(() => {
    const out: { ids: number[]; sizes: number[] }[] = [];
    layered.forEach((r, i) => {
      const band = (out[r.layer!.band] ??= { ids: [], sizes: [] });
      band.ids.push(i);
      band.sizes.push(r.layer!.size);
    });
    return Array.from(out, (band) => band ?? { ids: [], sizes: [] });
  });
  const layers = $derived(stack(bands, TOP, Math.max(TOP, height - BOTTOM)));
  const left = $derived(gutter + column + 18);

  const top = (i: number) => layers[i]!.y0;
  const bottom = (i: number) => layers[i]!.y1;

  $effect(() => {
    void [width, height];
    void layers;
    colours = palette(document.documentElement);
    draw();
  });

  function draw() {
    if (!canvas || !width || !height || !colours) return;
    const c = prepare(canvas, left, height);
    drawStone(c, colours);
  }

  function drawStone(c: CanvasRenderingContext2D, p: Palette) {
    layered.forEach((r, i) => {
      drawLayer(c, p, gutter, column, {
        rock: r.layer!.rock,
        key: r.key,
        y0: top(i),
        y1: bottom(i),
      });
    });

    // The frame of each band.
    c.strokeStyle = p.ink;
    c.lineWidth = 1.6;
    for (const band of bands) {
      if (!band.ids.length) continue;
      const y0 = top(band.ids[0]!);
      const y1 = bottom(band.ids[band.ids.length - 1]!);
      c.strokeRect(gutter, y0, column, Math.max(1, y1 - y0));
    }
  }

  onMount(() => {
    void document.fonts.ready.then(draw);
  });
</script>

<div class="section" bind:clientHeight={height} bind:clientWidth={width}>
  <!-- The column repeats what the list says, so it is only for the eyes and the mouse. -->
  <canvas bind:this={canvas} aria-hidden="true" style:width="{left}px" style:height="{height}px"></canvas>
  <div
    class="list"
    style:left="{left}px"
    {onkeydown}
    tabindex="0"
    role="listbox"
    aria-label={label}
    aria-multiselectable="true"
    aria-activedescendant={cursor ? `row-${cursor}` : undefined}
  >
    <div>
      {#each rows as item, i (item.key)}
        <div class="row" role="presentation" style:height="{item.height}px">
          {@render row(item, i)}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .section {
    position: relative;
    height: 100%;
    overflow: hidden;
  }

  canvas {
    position: absolute;
    inset: 0 auto auto 0;
  }

  .list {
    position: absolute;
    inset: 0;
    overflow: hidden auto;
    outline: none;
  }
</style>
