<script lang="ts">
  import { size } from "../format";
  import type { Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();
  let box: HTMLDialogElement;

  $effect(() => box.showModal());
</script>

<dialog
  bind:this={box}
  oncancel={(event) => {
    event.preventDefault();
    if (!survey.busy) survey.back();
  }}
>
  <h2>Before it goes</h2>
  <ul>
    {#each survey.picks as find (find.id)}
      <li>{find.name}, {size(find.size)}</li>
    {/each}
  </ul>
  {#if survey.error}<p class="error" role="alert">{survey.error}</p>{/if}
  <footer>
    <button class="quiet" disabled={survey.busy} onclick={() => survey.back()}>Back to the list</button>
    <button class="act" disabled={survey.busy} onclick={() => survey.clean()}> Move to the bin </button>
  </footer>
</dialog>

<style>
  dialog {
    width: min(640px, calc(100vw - 80px));
    margin: auto;
    padding: 26px 30px;
    border: 1.5px solid var(--ink);
    background: var(--sheet);
    color: var(--ink);
  }

  dialog::backdrop {
    background: color-mix(in oklab, var(--paper) 72%, transparent);
  }

  h2 {
    font-size: 28px;
    font-weight: 500;
  }

  ul {
    max-height: 50vh;
    overflow-y: auto;
    margin: 16px 0;
  }

  footer {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
  }

  .error {
    margin-bottom: 12px;
    color: var(--tape-text);
  }
</style>
