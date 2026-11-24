<script module lang="ts">
  import type { Rock } from "../kinds";

  /** One row of the log. Rows with a layer are also part of the column at the left. */
  export interface SectionRow {
    key: string;
    height: number;
    layer?: { size: number; rock: Rock; band: number };
  }

  export interface RulerMark {
    /** How much lies above the mark. */
    at: number;
    text: string;
  }
</script>

<script lang="ts" generics="Row extends SectionRow">
  import { onMount, type Snippet } from "svelte";
  import { drawLayer, drawRibbon, palette, prepare, type Palette } from "./draw";
  import { Rows, stack } from "./layout";
  import { Glide } from "./motion";

  interface Props {
    rows: Row[];
    row: Snippet<[Row, number]>;
    label: string;
    /** Rows that are drawn as taken out of the column. */
    taken?: (key: string) => boolean;
    /** Rows that have really gone: their layers crumble, and the level sinks. */
    gone?: (key: string) => boolean;
    cursor?: string | null;
    marks?: RulerMark[];
    theme: string;
    /** Somebody pointed at a layer or a row and wants it. */
    onchoose?: (key: string) => void;
    onkeydown?: (event: KeyboardEvent) => void;
  }

  let {
    rows,
    row,
    label,
    taken = () => false,
    gone = () => false,
    cursor = null,
    marks = [],
    theme,
    onchoose,
    onkeydown,
  }: Props = $props();

  const TOP = 10;
  const BOTTOM = 18;

  let width = $state(0);
  let height = $state(0);
  let scroll = $state(0);

  // The names matter more than the drawing, so that gives way first when there is little room.
  const tight = $derived(width > 0 && width < 720);
  const gutter = $derived(tight ? 62 : 78);
  const column = $derived(tight ? 92 : 128);
  const ribbons = $derived(tight ? 74 : 148);

  let hover = $state<string | null>(null);
  let list: HTMLDivElement;
  /** The ribbons are drawn on every step of scrolling, the stone only when it changes. */
  let flow: HTMLCanvasElement;
  let stone: HTMLCanvasElement;
  let colours: Palette | undefined;

  const spots = $derived(new Rows(rows.map((r) => r.height)));
  const view = $derived(spots.within(scroll, height));
  const layered = $derived(rows.filter((r) => r.layer));
  const bands = $derived.by(() => {
    const out: { ids: number[]; sizes: number[] }[] = [];
    layered.forEach((r, i) => {
      const band = (out[r.layer!.band] ??= { ids: [], sizes: [] });
      band.ids.push(i);
      band.sizes.push(gone(r.key) ? 0 : r.layer!.size);
    });
    return Array.from(out, (band) => band ?? { ids: [], sizes: [] });
  });
  const missing = $derived(layered.reduce((sum, r) => sum + (gone(r.key) ? r.layer!.size : 0), 0));
  const layers = $derived(stack(bands, TOP, Math.max(TOP, height - BOTTOM), 12, missing));
  const left = $derived(gutter + column + ribbons);

  /** For every row the number of its layer, or -1. */
  const layerOf = $derived.by(() => {
    let next = 0;
    return Int32Array.from(rows, (r) => (r.layer ? next++ : -1));
  });
  /** Only layers that can be seen move; thousands of thinner ones just lie where they belong. */
  const thick = $derived(layers.map((layer) => layer.y1 - layer.y0 >= 1));

  const top = (i: number) => (thick[i] ? glide.get(`0${layered[i]!.key}`, layers[i]!.y0) : layers[i]!.y0);
  const bottom = (i: number) => (thick[i] ? glide.get(`1${layered[i]!.key}`, layers[i]!.y1) : layers[i]!.y1);
  const out = (i: number) => (thick[i] ? glide.get(`t${layered[i]!.key}`) : taken(layered[i]!.key) ? 1 : 0);
  const strong = (i: number) => {
    const key = layered[i]!.key;
    return thick[i] ? glide.get(`s${key}`) : key === cursor ? 1 : key === hover ? 0.55 : 0;
  };

  const glide = new Glide(
    () => draw(),
    1e-5,
    () => grains.length > 0,
  );

  interface Grain {
    x: number;
    y: number;
    dx: number;
    dy: number;
    colour: string;
  }
  let grains: Grain[] = [];
  const crumbled = new Set<string>();

  /** Turns a layer into falling grains, about one for every few square pixels. */
  function crumble(i: number) {
    const key = layered[i]!.key;
    if (crumbled.has(key) || !colours) return;
    crumbled.add(key);
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const y0 = glide.get(`0${key}`);
    const y1 = glide.get(`1${key}`);
    const many = Math.min(900, Math.max(40, ((y1 - y0) * column) / 26));
    for (let n = 0; n < many; n++) {
      grains.push({
        x: gutter + Math.random() * column,
        y: y0 + Math.random() * (y1 - y0),
        dx: (Math.random() - 0.5) * 26,
        dy: Math.random() * -30,
        colour: colours.pigment[layered[i]!.layer!.rock],
      });
    }
  }

  let before = 0;
  function fall(c: CanvasRenderingContext2D) {
    const time = performance.now();
    const past = Math.min(0.05, (time - before) / 1000);
    before = time;
    if (!grains.length) return;
    c.save();
    c.beginPath();
    c.rect(gutter, TOP, column, height - BOTTOM - TOP);
    c.clip();
    for (const grain of grains) {
      grain.dy += 900 * past;
      grain.x += grain.dx * past;
      grain.y += grain.dy * past;
      c.fillStyle = grain.colour;
      c.fillRect(grain.x, grain.y, 2.4, 2.4);
    }
    c.restore();
    grains = grains.filter((grain) => grain.y < height);
  }

  $effect(() => {
    const keys = new Set<string>();
    let above = TOP;
    layers.forEach((layer, i) => {
      const key = layered[i]!.key;
      const fading = !thick[i] && glide.has(`0${key}`) && gone(key);
      if (gone(key)) crumble(i);
      if (!thick[i] && !fading) return;
      glide.to(`0${key}`, layer.y0, above);
      glide.to(`1${key}`, layer.y1, above);
      glide.to(`t${key}`, taken(key) ? 1 : 0);
      glide.to(`s${key}`, key === cursor ? 1 : key === hover ? 0.55 : 0);
      for (const c of "01ts") keys.add(c + key);
      above = glide.get(`1${key}`);
    });
    glide.keep(keys);
    glide.wake();
  });

  $effect(() => {
    // At once, together with the rows, or the ribbons would trail behind.
    void scroll;
    drawFlow();
  });

  $effect(() => {
    void [width, height, marks, theme];
    colours = palette(document.documentElement);
    draw();
  });

  function draw() {
    drawFlow();
    drawStone();
  }

  function drawFlow() {
    if (!flow || !width || !height || !colours) return;
    const c = prepare(flow, left, height);
    const [first, last] = view;
    for (let i = Math.max(0, first - 1); i < Math.min(rows.length, last + 1); i++) {
      const layer = layerOf[i]!;
      if (layer < 0 || gone(rows[i]!.key)) continue;
      const y = spots.offsets[i]! - scroll;
      drawRibbon(c, colours, {
        rock: rows[i]!.layer!.rock,
        x0: gutter + column,
        x1: left,
        a0: top(layer),
        a1: bottom(layer),
        b0: y,
        b1: y + rows[i]!.height,
        taken: out(layer),
        strong: strong(layer),
      });
    }
  }

  function drawStone() {
    if (!stone || !width || !height || !colours) return;
    const c = prepare(stone, gutter + column + 2, height);
    const p = colours;
    fall(c);
    let drawn = -1;
    layered.forEach((r, i) => {
      if (!thick[i]) {
        // Many layers can share a pixel. The first one there stands for the others.
        const half = Math.floor(layers[i]!.y1 * 2);
        if (half === drawn) return;
        drawn = half;
      }
      const next = (j: number) =>
        thick[j] && layered[j]!.layer!.band === r.layer!.band ? bottom(j) - top(j) : 0;
      drawLayer(c, p, gutter, column, {
        rock: r.layer!.rock,
        key: r.key,
        y0: top(i),
        y1: bottom(i),
        above: next(i - 1),
        below: next(i + 1),
        taken: out(i),
        strong: strong(i) > 0.3,
      });
    });

    // The frame of each band.
    c.strokeStyle = p.ink;
    c.lineWidth = 1.6;
    for (const band of bands) {
      if (!band.ids.length) continue;
      const y0 = missing ? TOP : top(band.ids[0]!);
      const y1 = missing ? height - BOTTOM : bottom(band.ids[band.ids.length - 1]!);
      c.strokeRect(gutter, y0, column, Math.max(1, y1 - y0));
    }
    ruler(c, p, gutter);
  }

  function ruler(c: CanvasRenderingContext2D, p: Palette, x: number) {
    const total = layered.reduce((sum, r) => sum + r.layer!.size, 0);
    if (!total) return;
    c.font = "500 12.5px Bahnschrift";
    c.textAlign = "right";
    c.textBaseline = "middle";
    c.fillStyle = p.mid;
    let sum = 0;
    let i = 0;
    let free = -20;
    for (const mark of marks) {
      while (i < layered.length - 1 && sum + layered[i]!.layer!.size <= mark.at)
        sum += layered[i++]!.layer!.size;
      const y0 = top(i);
      const y1 = bottom(i);
      const y = y0 + ((mark.at - sum) / layered[i]!.layer!.size) * (y1 - y0);
      if (y < free) continue;
      free = y + 17;
      c.fillRect(x - 8, Math.round(y), 7, 1);
      c.fillText(mark.text, x - 13, Math.min(height - 8, Math.max(8, y + 0.5)));
    }
  }

  function layerAt(event: MouseEvent): string | null {
    const box = stone.getBoundingClientRect();
    const x = event.clientX - box.left;
    const y = event.clientY - box.top;
    if (x < gutter - 6 || x > gutter + column + 6) return null;
    let best: string | null = null;
    let near = 5;
    layers.forEach((layer, i) => {
      const off = y < layer.y0 ? layer.y0 - y : y > layer.y1 ? y - layer.y1 : 0;
      if (off < near) {
        near = off;
        best = layered[i]!.key;
      }
    });
    return best;
  }

  /** Scrolls so that a row is in view, with a little room around it. */
  export function reveal(key: string, middle = false) {
    const i = rows.findIndex((r) => r.key === key);
    if (i < 0) return;
    const from = spots.offsets[i]!;
    const to = spots.offsets[i + 1]!;
    if (middle) list.scrollTo({ top: from - (height - rows[i]!.height) / 2, behavior: "smooth" });
    else if (from < scroll + 8) list.scrollTop = i <= 1 ? 0 : from - 8;
    else if (to > scroll + height - 8) list.scrollTop = to - height + 8;
  }

  export function focus() {
    list.focus();
  }

  onMount(() => {
    void document.fonts.ready.then(draw);
    return () => glide.stop();
  });
</script>

<div class="section" bind:clientHeight={height} bind:clientWidth={width}>
  <!-- The column repeats what the list says, so it is only for the eyes and the mouse. -->
  <canvas bind:this={flow} aria-hidden="true" style:width="{left}px" style:height="{height}px"></canvas>
  <canvas
    bind:this={stone}
    aria-hidden="true"
    style:width="{gutter + column + 2}px"
    style:height="{height}px"
    onmousemove={(event) => (hover = layerAt(event))}
    onmouseleave={() => (hover = null)}
    onclick={(event) => {
      const key = layerAt(event);
      if (!key) return;
      onchoose?.(key);
      reveal(key, true);
      list.focus();
    }}
    onwheel={(event) => list.scrollBy({ top: event.deltaY })}
    class={{ pointer: hover !== null }}
  ></canvas>
  <div
    class={["list", { lost: !cursor }]}
    bind:this={list}
    style:left="{left}px"
    onscroll={(event) => (scroll = event.currentTarget.scrollTop)}
    {onkeydown}
    tabindex="0"
    role="listbox"
    aria-label={label}
    aria-multiselectable="true"
    aria-activedescendant={cursor ? `row-${cursor}` : undefined}
  >
    <div style:height="{spots.height + 28}px">
      <div class="view" style:height="{height}px">
        {#each rows.slice(view[0], view[1]) as item, i (item.key)}
          <div
            class="row"
            role="presentation"
            style:height="{item.height}px"
            style:translate="0 {spots.offsets[view[0] + i]! - scroll}px"
            onmouseenter={() => (hover = item.layer ? item.key : null)}
            onmouseleave={() => (hover = null)}
          >
            {@render row(item, view[0] + i)}
          </div>
        {/each}
      </div>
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

  .pointer {
    cursor: pointer;
  }

  .list {
    position: absolute;
    inset: 0;
    overflow: hidden auto;
    outline: none;
    container-type: inline-size;
  }

  /* With a current row it is plain where the keyboard is; without one the list has to say so. */
  .lost:focus-visible {
    box-shadow: inset 2px 0 0 var(--ink);
  }

  .view {
    position: sticky;
    top: 0;
    overflow: hidden;
  }

  .row {
    position: absolute;
    inset: 0 0 auto;
    will-change: translate;
  }
</style>
