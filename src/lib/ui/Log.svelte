<script lang="ts">
  import { count, shorten, size } from "../format";
  import type { Order, Survey } from "../survey.svelte";
  import LogRow from "./LogRow.svelte";
  import Pan from "./Pan.svelte";

  let { survey }: { survey: Survey } = $props();

  const layered = $derived(survey.rows.filter((r) => r.type === "find"));

  const now = Date.now();

  const ORDERS: [Order, string][] = [
    ["size", "size"],
    ["age", "age"],
  ];

  function onkeydown(event: KeyboardEvent) {
    const move: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 };
    if (event.key in move) {
      survey.move(move[event.key]!);
    } else if (event.key === " " && survey.current) survey.toggle(survey.current);
    else if (event.key === "Enter") void survey.startReview();
    else return;
    event.preventDefault();
  }
</script>

<div class="log">
  <main>
    <div class="top" aria-live="polite">
      {#if survey.busy && survey.step === "log"}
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
            bind:value={survey.filter}
          />
        {/if}
      </div>
    </div>
    <div class="middle">
      {#if survey.rows.length}
        <div class="bar" aria-hidden="true">
          {#each layered as r (r.key)}
            <i
              style:flex-grow={r.find.size}
              style:background={r.find.level === "safe" ? "var(--safe)" : "var(--check)"}
            ></i>
          {/each}
        </div>
        <div
          class="list"
          {onkeydown}
          tabindex="0"
          role="listbox"
          aria-label="What can go"
          aria-multiselectable="true"
          aria-activedescendant={survey.cursor ? `row-${survey.cursor}` : undefined}
        >
          {#each survey.rows as item (item.key)}
            <div class="row" role="presentation" style:height="{item.height}px">
              <LogRow row={item} {survey} {now} />
            </div>
          {/each}
        </div>
      {:else if !survey.busy}
        <div class="none">
          {#if survey.filtered}
            <h2>Nothing is called that</h2>
            <p>There are {count(survey.finds.length)} other things in the list.</p>
            <button
              class="quiet"
              onclick={() => {
                survey.filter = "";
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
    {#if survey.picks.length}<Pan {survey} />{/if}
  </main>
</div>

<style>
  .log {
    display: grid;
    height: 100%;
  }

  main {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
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
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }

  .bar {
    display: flex;
    flex: none;
    height: 26px;
    margin: 0 22px 8px 26px;
    box-shadow: inset 0 0 0 1.5px var(--ink);
  }

  .bar i {
    flex-basis: 0;
    box-shadow: inset 0 0 0 0.75px var(--ink);
  }

  .list {
    flex: 1;
    overflow-y: auto;
    padding: 0 0 20px 12px;
    outline: none;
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
  }

  .none p {
    max-width: 44ch;
    margin: 8px 0 20px;
    color: var(--mid);
  }
</style>
