<script lang="ts">
  import { onMount } from "svelte";
  import type { Engine, Find } from "./lib/contract";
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
    <ul>
      {#each finds as find (find.id)}
        <li><b>{find.name}</b> {find.path} {(find.size / 1e9).toFixed(1)} GB</li>
      {/each}
    </ul>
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
    overflow-y: auto;
  }

  ul {
    padding: 12px 20px;
    list-style: none;
  }
</style>
