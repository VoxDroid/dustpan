<script lang="ts">
  import { keyOf, type Survey } from "../survey.svelte";
  import LogRow from "./LogRow.svelte";

  let { survey }: { survey: Survey } = $props();
</script>

<div class="log">
  <main>
    <div class="middle">
      {#if survey.shown.length}
        <div class="list">
          {#each survey.shown as find (keyOf(find))}
            <div class="row" role="presentation">
              <LogRow {find} />
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </main>
</div>

<style>
  .log {
    display: grid;
    height: 100%;
  }

  main {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  .middle {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }

  .list {
    flex: 1;
    overflow-y: auto;
    padding: 0 0 20px 12px;
    outline: none;
  }
</style>
