<script lang="ts">
  import type { Folder, Part } from "../contract";
  import { count, shorten, size } from "../format";
  import { rockOf, type Rock } from "../kinds";
  import { drawLayer, palette, prepare } from "../strata/draw";
  import { stack } from "../strata/layout";
  import { type Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();

  const TOP = 14;
  const BOTTOM = 22;
  const wide = 240;

  let canvas = $state<HTMLCanvasElement>();
  let height = $state(0);

  interface Slot {
    part: Part | null;
    name: string;
    size: number;
    rock: Rock;
    y0: number;
    y1: number;
  }

  const slotsOf = (folder: Folder): Slot[] => {
    const all = [...folder.parts.map((p) => p.size), ...(folder.rest.size ? [folder.rest.size] : [])];
    const layers = stack([{ ids: all.map((_, i) => i), sizes: all }], TOP, Math.max(TOP, height - BOTTOM));
    return layers.map((layer, i) => {
      const part = folder.parts[i] ?? null;
      return {
        part,
        name: part?.name ?? (folder.rest.count ? `${count(folder.rest.count)} smaller` : "small files"),
        size: all[i]!,
        rock: rockOf(survey.finds.find((f) => f.id === part?.find)?.rule ?? null),
        y0: layer.y0,
        y1: layer.y1,
      };
    });
  };

  const level = $derived(survey.columns.length - 1);
  const folder = $derived(survey.columns[level]);
  const slots = $derived(folder ? slotsOf(folder) : []);

  $effect(() => {
    if (!canvas || !height || survey.exploring) return;
    const p = palette(document.documentElement);
    const c = prepare(canvas, wide, height);
    for (const s of slots) {
      drawLayer(c, p, 0, wide, { rock: s.rock, key: s.name, y0: s.y0, y1: s.y1, taken: 0, strong: false });
    }
    if (slots.length) {
      c.strokeStyle = p.ink;
      c.lineWidth = 1.6;
      c.strokeRect(0, TOP, wide, height - BOTTOM - TOP);
    }
  });
</script>

<div class="explore">
  <div class="top">
    {#if survey.exploring}
      <h1>Reading <span>{survey.exploringRoot}</span></h1>
      <p>
        {count(survey.progress.files)} files in {count(survey.progress.folders)} folders
        <em>{shorten(survey.progress.where, 60)}</em>
      </p>
    {:else if folder}
      <h1>{size(folder.size)} <span>in {folder.path}</span></h1>
      {#if level > 0}
        <p>
          <button class="link" onclick={() => (survey.columns = survey.columns.slice(0, level))}>
            Back up
          </button>
        </p>
      {:else}
        <p>Click a folder to see what is in it.</p>
      {/if}
    {/if}
    <div class="controls">
      {#if survey.exploring}
        <button class="quiet" onclick={() => survey.stop()}>Stop</button>
      {:else}
        {#each survey.overview?.drives ?? [] as drive (drive.root)}
          <button
            class="drive"
            aria-pressed={survey.columns[0]?.path === drive.root}
            onclick={() => survey.explore(drive.root)}
          >
            {drive.root.slice(0, 2)}
          </button>
        {/each}
      {/if}
    </div>
  </div>
  {#if survey.error}<p class="error" role="alert">{survey.error}</p>{/if}
  <div class="core" style:width="{wide}px" bind:clientHeight={height}>
    <canvas bind:this={canvas} style:width="{wide}px" style:height="{height}px" aria-hidden="true"></canvas>
    {#each slots as slot (slot.name)}
      {@const h = slot.y1 - slot.y0}
      <button
        class="slot"
        disabled={!slot.part?.folder}
        aria-label="{slot.name}, {size(slot.size)}"
        style:top="{slot.y0}px"
        style:width="{wide}px"
        style:height="{h}px"
        onclick={() => survey.enter(level, slot.part!.path)}
      >
        {#if h > 17}
          <span class={["tag", { big: h > 46 }]}><b>{slot.name}</b> {size(slot.size)}</span>
        {/if}
      </button>
    {/each}
  </div>
</div>

<style>
  .explore {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .top {
    position: relative;
    flex: none;
    height: 86px;
    padding: 20px 26px 0;
  }

  h1 {
    font-size: 40px;
    font-weight: 400;
    line-height: 1;
  }

  h1 span,
  .top p {
    color: var(--mid);
  }

  .top p {
    margin-top: 6px;
    font-size: 14px;
  }

  em {
    margin-left: 14px;
    font-style: normal;
    opacity: 0.75;
  }

  .controls {
    position: absolute;
    top: 22px;
    right: 26px;
    display: flex;
    gap: 6px;
  }

  .drive {
    padding: 7px 13px 6px;
    font-size: 17px;
    box-shadow: inset 0 0 0 1px var(--line);
  }

  .drive[aria-pressed="true"] {
    background: var(--ink);
    color: var(--paper);
  }

  .core {
    position: relative;
    flex: 1;
    min-height: 0;
    margin: 0 26px;
  }

  canvas {
    position: absolute;
    inset: 0 auto auto 0;
  }

  .slot {
    position: absolute;
    left: 0;
    display: flex;
    align-items: center;
    padding: 0 9px;
  }

  /* Names lie on a slip of paper, so that they stay readable on any rock. */
  .tag {
    max-width: 100%;
    padding: 0 6px;
    background: var(--paper);
    overflow: hidden;
    font-size: 13px;
    line-height: 17px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tag b {
    margin-right: 5px;
    font-weight: 500;
  }

  .big {
    padding: 3px 8px;
    font-size: 15px;
    line-height: 20px;
  }

  .error {
    padding: 0 26px;
    color: var(--tape-text);
  }
</style>
