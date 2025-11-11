<script lang="ts">
  import { size, things } from "../format";
  import type { Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();
  let box: HTMLDialogElement;

  const checks = $derived(new Map(survey.checked?.map((c) => [c.id, c])));
  const parts = $derived(survey.goes.reduce((sum, f) => sum + f.parts, 0));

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
      <li>
        <span>{find.name}<small>{find.place}</small></span>
        <em>{checks.get(find.id)?.why ?? ""}</em>
        <b>{size(find.size)}</b>
      </li>
    {/each}
  </ul>
  {#if survey.error}<p class="error" role="alert">{survey.error}</p>{/if}
  <footer>
    <p>{survey.checked ? `${things(parts)}, ${size(survey.goesSize)}` : "Looking again"}</p>
    <button class="quiet" disabled={survey.busy} onclick={() => survey.back()}>Back to the list</button>
    <button class="act" disabled={!survey.goes.length || survey.busy} onclick={() => survey.clean()}>
      Move to the bin
    </button>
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

  small {
    color: var(--mid);
    font-size: 13.5px;
  }

  ul {
    max-height: 50vh;
    overflow-y: auto;
    margin: 16px 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr) 84px;
    gap: 14px;
    align-items: center;
    padding: 7px 0;
    border-top: 1px solid var(--line);
  }

  li span,
  small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  em {
    color: var(--tape-text);
    font-size: 13.5px;
    font-style: normal;
  }

  li b {
    font-weight: 500;
    text-align: right;
  }

  footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 10px;
  }

  footer p {
    margin-right: auto;
  }

  .error {
    margin-bottom: 12px;
    color: var(--tape-text);
  }
</style>
