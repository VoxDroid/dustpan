<script lang="ts">
  import { age, count, shorten, size } from "../format";
  import { ruler } from "../strata/layout";
  import Section, { type RulerMark } from "../strata/Section.svelte";
  import type { LogRow as Row, Order, Survey } from "../survey.svelte";
  import Legend from "./Legend.svelte";
  import LogRow from "./LogRow.svelte";
  import Pan from "./Pan.svelte";
  import Specimen from "./Specimen.svelte";

  let { survey, theme }: { survey: Survey; theme: string } = $props();

  let section = $state<Section<Row>>();
  let filter = $state<HTMLInputElement>();
  let tall = $state(0);
  let now = $state(Date.now());

  $effect(() => {
    void survey.scannedAt;
    now = Date.now();
  });

  const ORDERS: [Order, string][] = [
    ["size", "size"],
    ["age", "age"],
    ["kind", "kind"],
  ];

  const layered = $derived(survey.rows.filter((r) => r.type === "find"));
  const shownSize = $derived(layered.reduce((sum, r) => sum + r.find.size, 0));

  /** Sizes at the side, or ages when the oldest lies deepest. */
  const marks = $derived.by((): RulerMark[] => {
    if (survey.order !== "age") {
      return ruler(shownSize, tall).map((at) => ({ at, text: at ? size(at).replace(/\.0 /, " ") : "0" }));
    }
    const out: RulerMark[] = [];
    let at = 0;
    let before = "";
    for (const row of layered) {
      const text = age(now - row.find.changed);
      if (text !== before) out.push({ at, text });
      before = text;
      at += row.find.size;
    }
    return out;
  });

  export function findText() {
    filter?.focus();
    filter?.select();
  }

  export function focusList() {
    section?.focus();
  }

  const PAGE = 8;
  function onkeydown(event: KeyboardEvent) {
    const move: Record<string, number> = {
      ArrowDown: 1, ArrowUp: -1, PageDown: PAGE, PageUp: -PAGE, End: 1e6, Home: -1e6,
    }; // prettier-ignore
    if (event.key in move) {
      survey.move(move[event.key]!);
      if (survey.cursor) section?.reveal(survey.cursor);
    } else if (event.key === " " && survey.current) survey.toggle(survey.current);
    else if (event.key === "Enter") void survey.startReview();
    else return;
    event.preventDefault();
  }
</script>

<div class="log">
  <main>
    <div class="top" aria-live="polite">
      {#if survey.busy}
        <h1>{size(survey.total)} <span>so far</span></h1>
        <p class="busy">
          {count(survey.progress.files)} files seen, {size(survey.progress.bytes)}
          <em>{shorten(survey.progress.where, 58)}</em>
        </p>
      {:else}
        <h1>{size(survey.total)} <span>can go</span></h1>
        <p>
          {survey.roots.length ? survey.roots.join(", ") : survey.overview?.home}, looked through in {survey.seconds.toFixed(
            1,
          )} seconds{survey.stopped ? ". You stopped it, so there may be more." : ""}
        </p>
      {/if}
      <div class="controls">
        {#if survey.busy}
          <button class="quiet" onclick={() => survey.stop()}>Stop</button>
        {:else}
          <div class="order" role="radiogroup" aria-label="Order">
            in order of
            {#each ORDERS as [key, text] (key)}
              <button role="radio" aria-checked={survey.order === key} onclick={() => (survey.order = key)}>
                {text}
              </button>
            {/each}
          </div>
          <input
            type="search"
            placeholder="Find by name or path"
            aria-label="Find by name or path"
            bind:this={filter}
            bind:value={survey.filter}
            onkeydown={(event) => {
              if (event.key === "ArrowDown" || event.key === "Enter") {
                event.preventDefault();
                section?.focus();
                if (!survey.cursor) survey.move(1);
              }
            }}
          />
          <button class="quiet" onclick={() => survey.scan()}>Look again</button>
        {/if}
      </div>
    </div>
    <div class="middle" bind:clientHeight={tall}>
      {#if survey.rows.length}
        <Section
          bind:this={section}
          rows={survey.rows}
          label="What can go"
          taken={(key) => survey.picked.has(key)}
          cursor={survey.cursor}
          {marks}
          {theme}
          {onkeydown}
          onchoose={(key) => (survey.cursor = key)}
        >
          {#snippet row(item)}<LogRow row={item} {survey} {now} />{/snippet}
        </Section>
      {:else if !survey.busy}
        <div class="none">
          {#if survey.filtered}
            <h2>Nothing is called that</h2>
            <p>There are {count(survey.finds.length)} other things in the list.</p>
            <button
              class="quiet"
              onclick={() => {
                survey.filter = "";
                survey.kinds.clear();
              }}
            >
              Show them all
            </button>
          {:else}
            <h2>Nothing to clean here</h2>
            <p>No folder that a tool would make again, and nothing old and forgotten.</p>
          {/if}
        </div>
      {:else}
        <div class="none"><p>The first layers show up as soon as something is found.</p></div>
      {/if}
    </div>
    {#if survey.picks.length && !survey.busy}<Pan {survey} {theme} />{/if}
  </main>
  <aside>
    {#if survey.current}
      {#key survey.cursor}<Specimen find={survey.current} {survey} {theme} {now} />{/key}
    {:else}
      <Legend {survey} {theme} />
    {/if}
  </aside>
</div>

<style>
  .log {
    display: grid;
    grid-template-columns: minmax(0, 1fr) clamp(300px, 26.5vw, 372px);
    height: 100%;
  }

  main {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  aside {
    overflow: hidden auto;
    border-left: 1px solid var(--line);
    background: var(--sheet);
  }

  .top {
    position: relative;
    flex: none;
    height: 96px;
    padding: 20px 22px 0 26px;
  }

  h1 {
    font-size: 40px;
    font-weight: 400;
    font-stretch: 75%;
    line-height: 1;
  }

  h1 span {
    color: var(--mid);
  }

  .top p {
    margin-top: 6px;
    overflow: hidden;
    color: var(--mid);
    font-size: 14px;
    font-stretch: 85%;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .busy em {
    margin-left: 14px;
    font-style: normal;
    opacity: 0.75;
  }

  .controls {
    position: absolute;
    top: 20px;
    right: 22px;
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .order {
    color: var(--mid);
    font-size: 14px;
    font-stretch: 85%;
  }

  .order button {
    margin-left: 7px;
    color: var(--mid);
  }

  .order button[aria-checked="true"] {
    color: var(--ink);
    text-decoration: underline;
    text-decoration-thickness: 2px;
    text-underline-offset: 5px;
  }

  .order button:hover {
    color: var(--ink);
  }

  input {
    width: 190px;
    padding: 8px 11px 7px;
    border: 0;
    border-radius: 0;
    background: var(--sheet);
    box-shadow: inset 0 0 0 1px var(--line);
    font-size: 14px;
    user-select: text;
  }

  input:focus {
    outline: none;
    box-shadow: inset 0 0 0 1.5px var(--ink);
  }

  input::placeholder {
    color: var(--mid);
  }

  .controls .quiet {
    padding: 8px 13px 7px;
    font-size: 14px;
  }

  .middle {
    flex: 1;
    min-height: 0;
  }

  .none {
    display: grid;
    place-content: center;
    justify-items: start;
    height: 100%;
    padding-bottom: 60px;
  }

  .none h2 {
    font-size: 40px;
    font-weight: 400;
    font-stretch: 75%;
  }

  .none p {
    max-width: 44ch;
    margin: 8px 0 20px;
    color: var(--mid);
  }

  @media (max-width: 1060px) {
    .order {
      display: none;
    }
  }
</style>
