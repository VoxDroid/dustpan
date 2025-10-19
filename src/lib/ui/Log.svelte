<script lang="ts">
  import { size } from "../format";
  import { keyOf, type Survey } from "../survey.svelte";
  import LogRow from "./LogRow.svelte";

  let { survey }: { survey: Survey } = $props();
</script>

<div class="log">
  <main>
    <div class="top" aria-live="polite">
      {#if survey.busy}
        <h1>Looking</h1>
      {:else}
        <h1>{size(survey.total)} <span>can go</span></h1>
      {/if}
    </div>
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

  .top {
    position: relative;
    flex: none;
    height: 96px;
    padding: 20px 22px 0 26px;
  }

  h1 {
    font-size: 24px;
  }

  h1 span {
    color: var(--mid);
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
