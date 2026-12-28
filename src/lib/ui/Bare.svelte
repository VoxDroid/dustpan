<script lang="ts">
  import { count } from "../format";
  import Swatch from "../strata/Swatch.svelte";
  import type { Survey } from "../survey.svelte";

  let { survey, theme }: { survey: Survey; theme: string } = $props();
  let height = $state(0);
  const where = $derived(survey.roots.join(", ") || survey.overview?.home);
</script>

<!-- Nothing was found: solid ground, and what looked like a find but is none. -->
<div class="bare">
  <div class="words">
    <h1>Bare rock</h1>
    <p>
      {#if survey.stopped}
        You stopped before anything was found in {where}.
      {:else}
        Nothing in {where} that a tool would make again, and nothing old and forgotten.
      {/if}
    </p>
    <div class="acts">
      <button class="act" onclick={() => survey.chooseFolder()}>Choose another folder</button>
      <button class="quiet" onclick={() => survey.scan()}>Look again</button>
    </div>
    {#if survey.left.length}
      <h2>
        {survey.left.length === 1 ? "One folder looks" : `${count(survey.left.length)} folders look`} like it, and
        stay{survey.left.length === 1 ? "s" : ""}
      </h2>
      <ul>
        {#each survey.left.slice(0, 5) as left (left.path)}
          <li><b>{left.place}</b>{left.why}</li>
        {/each}
      </ul>
    {/if}
  </div>
  <div class="core" bind:clientHeight={height}>
    {#if height}<Swatch
        pieces={[{ key: "ground", rock: "soil", size: 1 }]}
        width={132}
        {height}
        {theme}
      />{/if}
  </div>
</div>

<style>
  .bare {
    display: grid;
    grid-template-columns: minmax(380px, 1fr) 132px;
    gap: 8vw;
    height: 100%;
    padding: 46px 14vw 46px 5vw;
  }

  .words {
    align-self: center;
    max-width: 560px;
    padding-bottom: 4vh;
  }

  h1 {
    font-size: clamp(44px, 5.2vw, 68px);
    font-weight: 400;
    font-stretch: 75%;
    line-height: 0.98;
  }

  p {
    max-width: 44ch;
    margin-top: 20px;
    font-size: 17px;
    line-height: 1.45;
  }

  .acts {
    display: flex;
    gap: 10px;
    margin-top: 28px;
  }

  h2 {
    margin-top: 44px;
    font-size: 19px;
    font-weight: 500;
    font-stretch: 80%;
  }

  ul {
    margin: 8px 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    justify-content: space-between;
    gap: 24px;
    padding: 9px 0 8px;
    border-top: 1px solid var(--line);
    color: var(--mid);
    font-stretch: 85%;
  }

  li b {
    overflow: hidden;
    color: var(--ink);
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .core {
    min-height: 0;
  }
</style>
