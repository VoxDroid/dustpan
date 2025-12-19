<script lang="ts">
  import { onMount } from "svelte";
  import type { Engine } from "./lib/contract";
  import { Survey } from "./lib/survey.svelte";
  import Log from "./lib/ui/Log.svelte";
  import Review from "./lib/ui/Review.svelte";
  import Start from "./lib/ui/Start.svelte";
  import TitleBar from "./lib/ui/TitleBar.svelte";

  let { engine }: { engine: Engine } = $props();

  // svelte-ignore state_referenced_locally
  const survey = new Survey(engine);

  onMount(() => {
    void survey.open();
    if (import.meta.env.DEV) Object.assign(window, { survey });
  });

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      if (survey.step === "review") survey.back();
      else survey.cursor = null;
    } else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

<div class="window">
  <TitleBar />
  <div class="body">
    {#if survey.step === "start"}
      <Start {survey} />
    {:else}
      <Log {survey} />
      {#if survey.step !== "log"}<Review {survey} />{/if}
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
