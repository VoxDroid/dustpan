<script lang="ts">
  import type { Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();
  const where = $derived(survey.roots.join(", ") || survey.overview?.home);
</script>

<!-- Nothing was found: say so, and what else to try. -->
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
  </div>
</div>

<style>
  .bare {
    display: flex;
    flex-direction: column;
    justify-content: center;
    height: 100%;
    padding: 46px 5vw;
  }

  .words {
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
</style>
