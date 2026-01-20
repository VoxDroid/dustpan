<script lang="ts">
  import type { Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();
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
      <button class="act" onclick={() => survey.scan([])}>
        Look through {survey.overview?.home ?? "my folder"}
      </button>
      <button class="quiet" onclick={() => survey.chooseFolder()}>Choose a folder</button>
    </div>
  </div>
</div>

<style>
  .start {
    display: grid;
    justify-content: center;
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
</style>
