<script lang="ts">
  import { count, shorten, size } from "../format";
  import { rockOf } from "../kinds";
  import type { Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();

  const level = $derived(survey.columns.length - 1);
  const folder = $derived(survey.columns[level]);
  const biggest = $derived(Math.max(1, ...(folder?.parts.map((p) => p.size) ?? [])));
  /** The colour of what can go; soil for everything else. */
  const rock = (id: number | null) => rockOf(survey.finds.find((f) => f.id === id)?.rule ?? null);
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
  {#if folder}
    <ul class="parts">
      {#each folder.parts as part (part.path)}
        <li>
          <button disabled={!part.folder} onclick={() => survey.enter(level, part.path)}>
            <span class="name">{part.name}</span>
            <span class="bar">
              <i style:width="{(part.size / biggest) * 100}%" style:background="var(--{rock(part.find)})"></i>
            </span>
            <b>{size(part.size)}</b>
          </button>
        </li>
      {/each}
      {#if folder.rest.size}
        <li class="rest">
          <span>{folder.rest.count ? `${count(folder.rest.count)} smaller` : "small files"}</span>
          <b>{size(folder.rest.size)}</b>
        </li>
      {/if}
    </ul>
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

  .parts {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 26px 20px;
    list-style: none;
  }

  .parts button,
  .rest {
    display: grid;
    grid-template-columns: minmax(0, 300px) 1fr 92px;
    gap: 18px;
    align-items: center;
    width: 100%;
    height: 40px;
    border-top: 1px solid var(--line);
  }

  .parts button:hover:not(:disabled) {
    background: var(--hover);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .bar {
    height: 14px;
  }

  .bar i {
    display: block;
    height: 100%;
    box-shadow: inset 0 0 0 1px var(--ink);
  }

  .parts b {
    font-weight: 500;
    text-align: right;
  }

  .rest {
    color: var(--mid);
  }

  .rest b {
    grid-column: 3;
  }

  .error {
    padding: 0 26px;
    color: var(--tape-text);
  }
</style>
