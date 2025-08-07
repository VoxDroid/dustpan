<script lang="ts">
  import type { Engine, Find } from "./lib/contract";
  import Log from "./lib/ui/Log.svelte";
  import Start from "./lib/ui/Start.svelte";
  import TitleBar from "./lib/ui/TitleBar.svelte";

  let { engine }: { engine: Engine } = $props();

  let finds = $state.raw<Find[]>([]);
  let looked = $state(false);
  let error = $state("");
  const shown = $derived([...finds].sort((a, b) => b.size - a.size));

  async function scan() {
    error = "";
    looked = true;
    finds = [];
    try {
      finds = await engine.scan();
    } catch (reason) {
      error = String(reason);
      looked = false;
    }
  }
</script>

<div class="window">
  <TitleBar />
  <div class="body">
    {#if looked}
      <Log finds={shown} />
    {:else}
      <Start {error} onscan={scan} />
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
