<script lang="ts">
  import { size } from "../format";
  import type { Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();

  const drives = $derived(survey.overview?.drives ?? []);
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
  <div class="drives">
    {#each drives as drive (drive.root)}
      <button
        onclick={() => survey.explore(drive.root)}
        aria-label="See what fills {drive.root} {drive.label}, {size(drive.free)} free of {size(drive.total)}"
      >
        <span class="drive">{drive.root.slice(0, 2)} <em>{drive.label}</em></span>
        <span class="bar"><i style:width="{(1 - drive.free / drive.total) * 100}%"></i></span>
        <span class="free">{size(drive.free)} free of {size(drive.total)}</span>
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
    display: flex;
    flex-direction: column;
    align-self: center;
    gap: 22px;
    width: min(330px, 30vw);
  }

  .drives button {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 2px 0;
    cursor: pointer;
  }

  .bar {
    height: 22px;
    box-shadow: inset 0 0 0 1.5px var(--ink);
  }

  .bar i {
    display: block;
    height: 100%;
    background: var(--soil);
    box-shadow: inset 0 0 0 1.5px var(--ink);
  }

  .drives button:hover .bar i {
    background: var(--faint);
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
