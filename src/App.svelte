<script lang="ts">
  import type { Engine, Find } from "./lib/contract";
  import Log from "./lib/ui/Log.svelte";
  import Start from "./lib/ui/Start.svelte";
  import TitleBar from "./lib/ui/TitleBar.svelte";

  let { engine }: { engine: Engine } = $props();

  let finds = $state.raw<Find[]>([]);
  let looked = $state(false);
  async function scan() {
    looked = true;
    finds = await engine.scan();
  }
</script>

<div class="window">
  <TitleBar />
  <div class="body">
    {#if looked}
      <Log {finds} />
    {:else}
      <Start onscan={scan} />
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
