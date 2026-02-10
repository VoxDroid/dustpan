<script lang="ts">
  import { size } from "../format";
  import type { Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();

  const folder = $derived(survey.columns.at(-1));
</script>

<div class="explore">
  <div class="top">
    {#if survey.exploring}
      <h1>Reading <span>{survey.exploringRoot}</span></h1>
    {:else if folder}
      <h1>{size(folder.size)} <span>in {folder.path}</span></h1>
    {/if}
  </div>
  {#if survey.error}<p class="error" role="alert">{survey.error}</p>{/if}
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

  h1 span {
    color: var(--mid);
  }

  .error {
    padding: 0 26px;
    color: var(--tape-text);
  }
</style>
