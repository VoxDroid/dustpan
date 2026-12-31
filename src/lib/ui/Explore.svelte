<script lang="ts">
  import type { Folder, Ground, Part } from "../contract";
  import { count, shorten, size } from "../format";
  import { rockOf, type Rock } from "../kinds";
  import { drawLayer, drawRibbon, palette, prepare } from "../strata/draw";
  import { stack } from "../strata/layout";
  import { keyOf, type Survey } from "../survey.svelte";

  let { survey, theme }: { survey: Survey; theme: string } = $props();

  const BETWEEN = 84;
  const TOP = 62;
  const BOTTOM = 22;

  const NAMES: Record<Ground, string> = {
    video: "video",
    pictures: "pictures",
    sound: "sound",
    programs: "programs",
    archives: "archives",
    disks: "disk images",
    documents: "documents",
    code: "code",
  };

  let canvas = $state<HTMLCanvasElement>();
  let scroller = $state<HTMLDivElement>();
  let height = $state(0);
  let room = $state(0);
  /** Whole columns fill the window, so that scrolling to the end never cuts one off. */
  const fitting = $derived(Math.max(1, Math.ceil((room - 52 + BETWEEN) / (330 + BETWEEN))));
  const wide = $derived(Math.max(150, Math.floor((room - 52 + BETWEEN) / fitting) - BETWEEN));
  /** The layer that the keyboard is on; null until somebody has chosen one. */
  let went = $state<[number, number] | null>(null);

  interface Slot {
    part: Part | null;
    name: string;
    size: number;
    rock: Rock;
    veins: { rock: Rock; share: number }[];
    y0: number;
    y1: number;
    open: boolean;
  }

  const slotsOf = (folder: Folder, next: Folder | undefined): Slot[] => {
    const all = [...folder.parts.map((p) => p.size), ...(folder.rest.size ? [folder.rest.size] : [])];
    const layers = stack([{ ids: all.map((_, i) => i), sizes: all }], TOP, Math.max(TOP, height - BOTTOM));
    return layers.map((layer, i) => {
      const part = folder.parts[i] ?? null;
      return {
        part,
        name: part?.name ?? (folder.rest.count ? `${count(folder.rest.count)} smaller` : "small files"),
        size: all[i]!,
        rock: part?.mostly ?? "soil",
        veins: (part?.veins ?? []).map((vein) => ({
          rock: rockOf(vein.rule),
          share: vein.size / part!.size,
        })),
        y0: layer.y0,
        y1: layer.y1,
        open: !!part && part.path === next?.path,
      };
    });
  };

  const columns = $derived(
    survey.columns.map((folder, i) => ({ folder, slots: slotsOf(folder, survey.columns[i + 1]) })),
  );
  const width = $derived(columns.length ? 52 - BETWEEN + columns.length * (wide + BETWEEN) : 28 + wide);
  const at = $derived.by((): [number, number] => {
    const last = Math.max(0, columns.length - 1);
    if (!went || went[0] > last) return [last, 0];
    return went;
  });
  const chosen = $derived(went ? columns[at[0]]?.slots[at[1]] : undefined);
  const find = $derived(survey.finds.find((f) => f.id === chosen?.part?.find) ?? null);
  const x = (i: number) => 26 + i * (wide + BETWEEN);

  $effect(() => {
    void theme;
    if (!canvas || !height || survey.exploring) return;
    const p = palette(document.documentElement);
    const c = prepare(canvas, width, height);
    columns.forEach(({ slots }, i) => {
      const open = slots.find((s) => s.open);
      if (open && columns[i + 1]) {
        // The wedge says: this column is that layer, seen closer.
        drawRibbon(c, p, {
          rock: open.rock,
          x0: x(i) + wide, x1: x(i + 1), a0: open.y0, a1: open.y1, b0: TOP, b1: height - BOTTOM, taken: 0, strong: 0.8,
        }); // prettier-ignore
      }
      slots.forEach((s, j) => {
        const above = slots[j - 1];
        const below = slots[j + 1];
        drawLayer(c, p, x(i), wide, {
          rock: s.rock, veins: s.veins, key: `${i}${s.name}`, y0: s.y0, y1: s.y1,
          above: above ? above.y1 - above.y0 : 0, below: below ? below.y1 - below.y0 : 0,
          taken: 0, strong: s.open || (!!went && at[0] === i && at[1] === j),
        }); // prettier-ignore
      });
      if (slots.length) {
        c.strokeStyle = p.ink;
        c.lineWidth = 1.6;
        c.strokeRect(x(i), TOP, wide, height - BOTTOM - TOP);
      }
    });
  });

  /** What is used on the drive is known before anybody has read it, so the progress is a true one. */
  const drive = $derived(survey.overview?.drives.find((d) => d.root === survey.exploringRoot));
  const share = $derived(
    drive ? Math.min(1, survey.progress.bytes / Math.max(1, drive.total - drive.free)) : 0,
  );

  $effect(() => {
    void theme;
    if (!canvas || !height || !survey.exploring || !drive) return;
    const p = palette(document.documentElement);
    const c = prepare(canvas, width, height);
    const from = TOP;
    const to = height - BOTTOM;
    const ground = from + (drive.free / drive.total) * (to - from);
    const read = to - share * (to - ground);
    if (to - read > 1) {
      drawLayer(c, p, 26, wide, {
        rock: "soil", key: drive.root, y0: read, y1: to, above: 99, below: 0, taken: 0, strong: false,
      }); // prettier-ignore
    }
    // The part that is still to be read is only outlined.
    c.setLineDash([2, 5]);
    c.strokeStyle = p.mid;
    c.lineWidth = 1;
    c.beginPath();
    c.moveTo(26, ground);
    c.lineTo(26 + wide, ground);
    c.stroke();
    c.setLineDash([]);
    c.strokeStyle = p.ink;
    c.lineWidth = 1.6;
    c.strokeRect(26, from, wide, to - from);
  });

  async function choose(level: number, index: number) {
    went = [level, index];
    const part = columns[level]?.slots[index]?.part;
    if (part?.folder) {
      await survey.enter(level, part.path);
      requestAnimationFrame(() => scroller?.scrollTo({ left: 1e6, behavior: "smooth" }));
    } else survey.columns = survey.columns.slice(0, level + 1);
  }

  async function onkeydown(event: KeyboardEvent) {
    const [level, index] = at;
    const last = (columns[level]?.slots.length ?? 1) - 1;
    if (event.key === "ArrowDown") went = [level, Math.min(last, index + 1)];
    else if (event.key === "ArrowUp") went = [level, Math.max(0, index - 1)];
    else if (event.key === "ArrowRight" || event.key === "Enter") {
      if (!chosen?.part?.folder) return;
      await choose(level, index);
      went = [level + 1, 0];
    } else if (event.key === "ArrowLeft" && level > 0) {
      const back = columns[level - 1]!.slots.findIndex((s) => s.open);
      survey.columns = survey.columns.slice(0, level + 1);
      went = [level - 1, Math.max(0, back)];
    } else return;
    event.preventDefault();
  }
</script>

<div class="explore">
  <div class="top">
    {#if survey.exploring}
      <h1>{Math.floor(share * 100)} % <span>of {survey.exploringRoot} read</span></h1>
      <p>
        {count(survey.progress.files)} files in {count(survey.progress.folders)} folders
        <em>{shorten(survey.progress.where, 60)}</em>
      </p>
    {:else if survey.columns[0]}
      <h1>{size(survey.columns[0].size)} <span>on {survey.columns[0].path}</span></h1>
      <p>
        {#if chosen?.part}
          {chosen.part.path}, {size(chosen.size)}{chosen.part.mostly
            ? `, mostly ${NAMES[chosen.part.mostly]}`
            : ""}{#if chosen.part.veins.length}. {size(chosen.part.veins.reduce((sum, v) => sum + v.size, 0))} of
            it can go.{/if}
        {:else}
          Click a layer to see it closer.
        {/if}
      </p>
    {/if}
    <div class="controls">
      {#if survey.exploring}
        <button class="quiet" onclick={() => survey.stop()}>Stop</button>
      {:else}
        {#each survey.overview?.drives ?? [] as drive (drive.root)}
          <button
            class="drive"
            aria-pressed={survey.columns[0]?.path === drive.root}
            onclick={() => ((went = null), survey.explore(drive.root))}
          >
            {drive.root.slice(0, 2)}
          </button>
        {/each}
      {/if}
    </div>
  </div>
  {#if survey.error}<p class="error" role="alert">{survey.error}</p>{/if}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    class="scroller"
    bind:this={scroller}
    bind:clientHeight={height}
    bind:clientWidth={room}
    tabindex="0"
    role="tree"
    aria-label="What fills the drive"
    {onkeydown}
  >
    <div class="sheet" style:width="{width}px" style:height="{height}px">
      <canvas bind:this={canvas} style:width="{width}px" style:height="{height}px" aria-hidden="true"
      ></canvas>
      {#if survey.exploring && drive}
        <div
          class="reading"
          style:left="{26 + wide}px"
          style:top="{TOP + (drive.free / drive.total) * (height - TOP - BOTTOM)}px"
        >
          <b>{size(drive.total - drive.free)} is used</b>
          <p>
            Every folder on {drive.root} is read once, and its files are added up. On a big drive this takes a minute
            or two.
          </p>
        </div>
      {/if}
      {#each columns as { folder, slots }, i (folder.path)}
        <div class="title" style:left="{x(i)}px" style:width="{i < columns.length - 1 ? wide + 60 : wide}px">
          <b>{i ? folder.path.split("\\").at(-1) : folder.path}</b>{size(folder.size)}
        </div>
        {#each slots as slot, j (slot.name)}
          {const h = $derived(slot.y1 - slot.y0)}
          <button
            class={["slot", { here: !!went && at[0] === i && at[1] === j }]}
            tabindex="-1"
            role="treeitem"
            aria-selected={at[0] === i && at[1] === j}
            aria-label="{slot.name}, {size(slot.size)}"
            style:left="{x(i)}px"
            style:top="{slot.y0}px"
            style:width="{wide}px"
            style:height="{h}px"
            onclick={() => choose(i, j)}
          >
            {#if h > 17}
              <span class={["tag", { big: h > 46 }]}><b>{slot.name}</b> {size(slot.size)}</span>
            {/if}
          </button>
        {/each}
      {/each}
    </div>
  </div>
  {#if find}
    <div class="foot">
      <p>
        <b>{find.name}</b>
        {find.title}, {size(find.size)}. {find.level === "safe" ? "It can go." : "Have a look first."}
      </p>
      <button class="link" onclick={() => ((survey.cursor = keyOf(find)), (survey.view = "log"))}>
        See why
      </button>
      <button class="quiet" onclick={() => survey.toggle(find)}>
        {survey.picked.has(keyOf(find)) ? "Let go of it" : "Pick it"}
      </button>
    </div>
  {/if}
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
    font-stretch: 75%;
    line-height: 1;
  }

  h1 span,
  .top p {
    color: var(--mid);
  }

  .top p {
    margin-top: 6px;
    font-size: 14px;
    font-stretch: 85%;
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
    font-stretch: 80%;
    box-shadow: inset 0 0 0 1px var(--line);
  }

  .drive[aria-pressed="true"] {
    background: var(--ink);
    color: var(--paper);
  }

  .scroller {
    flex: 1;
    min-height: 0;
    overflow: auto hidden;
    outline: none;
  }

  .sheet {
    position: relative;
  }

  canvas {
    position: absolute;
    inset: 0 auto auto 0;
  }

  .title {
    position: absolute;
    top: 14px;
    color: var(--mid);
    font-size: 14px;
    font-stretch: 84%;
    line-height: 1.2;
    white-space: nowrap;
  }

  .title b {
    display: block;
    overflow: hidden;
    color: var(--ink);
    font-size: 19px;
    font-weight: 500;
    font-stretch: 78%;
    text-overflow: ellipsis;
  }

  .reading {
    position: absolute;
    width: 330px;
    padding: 0 0 0 16px;
    translate: 0 -0.8em;
  }

  .reading b {
    font-size: 19px;
    font-weight: 500;
    font-stretch: 78%;
  }

  .reading p {
    margin-top: 4px;
    color: var(--mid);
    line-height: 1.45;
  }

  .slot {
    position: absolute;
    display: flex;
    align-items: center;
    padding: 0 9px;
    cursor: pointer;
  }

  .here {
    z-index: 1;
    outline: 2.5px solid var(--ink);
    outline-offset: 0;
  }

  /* Names lie on a slip of paper, so that they stay readable on any rock. */
  .tag {
    max-width: 100%;
    padding: 0 6px;
    overflow: hidden;
    background: var(--paper);
    font-size: 13px;
    font-stretch: 80%;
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

  .foot {
    display: flex;
    align-items: center;
    gap: 20px;
    height: 60px;
    padding: 0 26px;
    border-top: 1px solid var(--line);
    background: var(--sheet);
  }

  .foot b {
    margin-right: 6px;
    font-size: 17px;
    font-weight: 500;
    font-stretch: 84%;
  }

  .foot .link {
    margin-left: auto;
  }

  .foot .quiet {
    padding: 8px 14px 7px;
    font-size: 15px;
  }

  .error {
    padding: 0 26px;
    color: var(--tape-text);
  }
</style>
