<script lang="ts">
  import { onMount } from "svelte";
  import type { Engine, Find } from "./lib/contract";

  let { engine }: { engine: Engine } = $props();

  let finds = $state.raw<Find[]>([]);

  onMount(async () => {
    finds = await engine.scan();
  });
</script>

<ul>
  {#each finds as find (find.id)}
    <li><b>{find.name}</b> {find.path} {(find.size / 1e9).toFixed(1)} GB</li>
  {/each}
</ul>

<style>
  ul {
    height: 100%;
    overflow-y: auto;
    padding: 12px 20px;
    list-style: none;
  }
</style>
