<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  interface Find {
    id: number;
    name: string;
    path: string;
    size: number;
  }

  let finds = $state.raw<Find[]>([]);

  onMount(async () => {
    finds = await invoke<Find[]>("scan");
  });
</script>

<ul>
  {#each finds as find (find.id)}
    <li><b>{find.name}</b> {find.path} {(find.size / 1e9).toFixed(1)} GB</li>
  {/each}
</ul>
