<script lang="ts">
  import type { Find } from "../contract";

  let { finds }: { finds: Find[] } = $props();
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
