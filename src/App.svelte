<script lang="ts">
  import { onMount } from "svelte";
  import type { Engine, Find } from "./lib/contract";
  import Log from "./lib/ui/Log.svelte";
  import TitleBar from "./lib/ui/TitleBar.svelte";

  let { engine }: { engine: Engine } = $props();

  let finds = $state.raw<Find[]>([]);

  onMount(async () => {
    finds = await engine.scan();
  });
</script>

<div class="window">
  <TitleBar />
  <div class="body">
    <Log {finds} />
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
