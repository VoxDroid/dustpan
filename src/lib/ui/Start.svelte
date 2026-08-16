<script lang="ts">
  import { size } from "../format";
  import { palette, prepare, drawLayer } from "../strata/draw";
  import type { Survey } from "../survey.svelte";

  let { survey, theme }: { survey: Survey; theme: string } = $props();

  const WIDE = 92;
  const APART = 150;
  let canvas = $state<HTMLCanvasElement>();
  let height = $state(0);
  let hover = $state(-1);
  const drives = $derived(survey.overview?.drives ?? []);
  const most = $derived(Math.max(1, ...drives.map((d) => d.total)));
  /** Drives are as tall as they are big, but never too small to see. */
  const tall = $derived(drives.map((d) => Math.max(90, (d.total / most) * (height - 74))));

  $effect(() => {
    void theme;
    if (!canvas || !height) return;
    const p = palette(document.documentElement);
    const c = prepare(canvas, drives.length * APART, height);
    drives.forEach((drive, i) => {
      const x = i * APART + 2;
      const bottom = height - 62;
      const top = bottom - tall[i]!;
      const ground = top + (drive.free / drive.total) * tall[i]!;
      // Air above, ground below: that is all there is to say before anybody has looked.
      drawLayer(c, p, x, WIDE, {
        rock: "soil",
        key: drive.root,
        y0: ground,
        y1: bottom,
        above: 99,
        below: 0,
        taken: 0,
        strong: hover === i,
      });
      c.strokeStyle = p.ink;
      c.lineWidth = hover === i ? 2.4 : 1.6;
      c.strokeRect(x, top, WIDE, bottom - top);
    });
  });
</script>

<div class="start">
  <div class="words">
    <h1>See what has settled<br />on your drive</h1>
    <p>
      Builds, packages, caches and old temp files pile up in layers. Dustpan shows how thick each one is, says
      why it can go, and removes only what you pick.
    </p>
    {#if survey.error}<p class="error" role="alert">{survey.error}</p>{/if}
    <div class="acts">
      <!-- svelte-ignore a11y_autofocus -->
      <button class="act" autofocus onclick={() => survey.scan([])}>
        Look through {survey.overview?.home ?? "my folder"}
      </button>
      <button class="quiet" onclick={() => survey.chooseFolder()}>Choose a folder</button>
    </div>
    <p class="calm">
      Looking changes nothing. It reads names and sizes, and a few small files that prove what a folder is.
    </p>
  </div>
  <div class="drives" bind:clientHeight={height}>
    <canvas
      bind:this={canvas}
      style:width="{drives.length * APART}px"
      style:height="{height}px"
      aria-hidden="true"
    ></canvas>
    {#each drives as drive, i (drive.root)}
      <button
        style:left="{i * APART}px"
        style:height="{(tall[i] ?? 0) + 62}px"
        onmouseenter={() => (hover = i)}
        onmouseleave={() => (hover = -1)}
        onfocus={() => (hover = i)}
        onblur={() => (hover = -1)}
        onclick={() => survey.explore(drive.root)}
        aria-label="See what fills {drive.root} {drive.label}, {size(drive.free)} free of {size(drive.total)}"
      >
        <span class="drive">{drive.root.slice(0, 2)} <em>{drive.label}</em></span>
        <span class="free">{size(drive.free)} free</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .start {
    display: grid;
    grid-template-columns: minmax(380px, 1fr) auto;
    gap: 7vw;
    height: 100%;
    padding: 0 6vw 0 5vw;
  }

  .words {
    align-self: center;
    max-width: 600px;
    padding-bottom: 5vh;
  }

  h1 {
    font-size: clamp(44px, 5.2vw, 68px);
    font-weight: 400;
    font-stretch: 75%;
    line-height: 0.98;
    letter-spacing: -0.005em;
  }

  p {
    max-width: 46ch;
    margin-top: 22px;
    font-size: 17px;
    line-height: 1.45;
  }

  .error {
    padding-left: 0;
    color: var(--tape-text);
  }

  .acts {
    display: flex;
    gap: 10px;
    margin-top: 30px;
  }

  .calm {
    margin-top: 18px;
    color: var(--mid);
    font-size: 14px;
  }

  .drives {
    position: relative;
    height: calc(100% - 46px);
    margin-top: 46px;
  }

  canvas {
    display: block;
  }

  .drives button {
    position: absolute;
    bottom: 0;
    width: 118px;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    height: 100%;
    padding-bottom: 12px;
    cursor: pointer;
  }

  .drive {
    font-size: 17px;
    font-weight: 500;
    font-stretch: 80%;
    line-height: 1.2;
  }

  .drive em {
    color: var(--mid);
    font-style: normal;
    font-weight: 400;
  }

  .free {
    color: var(--mid);
    font-size: 13.5px;
    font-stretch: 84%;
  }
</style>
