<script lang="ts">
  import { onMount } from "svelte";
  import type { Engine } from "./lib/contract";
  import { Survey } from "./lib/survey.svelte";
  import Explore from "./lib/ui/Explore.svelte";
  import Log from "./lib/ui/Log.svelte";
  import Review from "./lib/ui/Review.svelte";
  import Start from "./lib/ui/Start.svelte";
  import TitleBar from "./lib/ui/TitleBar.svelte";

  let { engine }: { engine: Engine } = $props();

  // svelte-ignore state_referenced_locally
  const survey = new Survey(engine);
  let log = $state<Log>();

  onMount(() => {
    void survey.open();
    if (import.meta.env.DEV) Object.assign(window, { survey });
  });

  function onkeydown(event: KeyboardEvent) {
    const home = survey.overview?.drives[0]?.root ?? "C:\\";
    if (event.ctrlKey && event.key === "f") log?.findText();
    else if (event.ctrlKey && event.key === "1") survey.view = "log";
    else if (event.ctrlKey && event.key === "2") {
      if (survey.columns.length) survey.view = "drive";
      else void survey.explore(home);
    } else if (event.key === "F5") {
      if (survey.view === "drive") void survey.explore(survey.columns[0]?.path ?? home);
      else if (survey.step === "log" || survey.step === "start") void survey.scan();
    } else if (event.key === "Escape") {
      if (survey.busy && survey.view === "log") survey.stop();
      else if (survey.step === "review") survey.back();
      else if (survey.step === "result") survey.step = "log";
      else survey.cursor = null;
    } else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

<div class="window">
  <TitleBar {survey} />
  <div class="body">
    {#if survey.view === "drive"}
      <Explore {survey} />
    {:else if survey.step === "start"}
      <Start {survey} />
    {:else if survey.step === "log"}
      <Log bind:this={log} {survey} />
    {:else}
      <Review {survey} />
    {/if}
  </div>
</div>

<style>
  .window {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .body {
    flex: 1;
    min-height: 0;
  }
</style>
