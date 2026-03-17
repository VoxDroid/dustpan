<script lang="ts">
  import { size, things } from "../format";
  import type { Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();

  const reviewing = $derived(survey.step === "review");
  const checks = $derived(new Map(survey.checked?.map((c) => [c.id, c])));
  const parts = $derived(survey.goes.reduce((sum, f) => sum + f.parts, 0));
  const gone = $derived(survey.outcomes.reduce((sum, o) => sum + o.size, 0));
</script>

<div class="review">
  <div class="top">
    {#if reviewing}
      <h1>Before it goes</h1>
      <p>Each one has just been looked at again. Nothing has been moved yet.</p>
    {:else}
      <h1>{size(gone)} <span>gone</span></h1>
    {/if}
  </div>
  <ul>
    {#if reviewing}
      {#each survey.picks as find (find.id)}
        <li>
          <span>{find.name}<small>{find.place}</small></span>
          <em>{checks.get(find.id)?.why ?? ""}</em>
          <b>{size(find.size)}</b>
        </li>
      {/each}
    {:else}
      {#each survey.outcomes as outcome (outcome.find.id)}
        <li>
          <span>{outcome.find.name}<small>{outcome.find.place}</small></span>
          <em>{outcome.state === "gone" ? "In the Recycle Bin" : outcome.text}</em>
          <b>{size(outcome.find.size)}</b>
        </li>
      {/each}
    {/if}
  </ul>
  {#if reviewing}
    {#if survey.error}<p class="error" role="alert">{survey.error}</p>{/if}
    <footer>
      <p>{survey.checked ? `${things(parts)}, ${size(survey.goesSize)}` : "Looking again"}</p>
      <button class="quiet" onclick={() => survey.back()}>Back to the list</button>
      <button class="act" disabled={!survey.goes.length} onclick={() => survey.clean()}>
        Move to the bin
      </button>
    </footer>
  {:else}
    <footer>
      <button class="quiet" disabled={survey.busy} onclick={() => (survey.step = "log")}>
        Back to the list
      </button>
    </footer>
  {/if}
</div>

<style>
  .review {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .top {
    flex: none;
    height: 110px;
    padding: 20px 26px 0;
  }

  h1 {
    font-size: 40px;
    font-weight: 400;
    line-height: 1;
  }

  h1 span,
  .top p,
  small {
    color: var(--mid);
  }

  .top p {
    margin-top: 6px;
    font-size: 14.5px;
  }

  ul {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    margin: 0;
    padding: 0 22px 0 26px;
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

  small {
    font-size: 13.5px;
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
    padding: 14px 22px 18px 26px;
    border-top: 1px solid var(--line);
  }

  footer p {
    margin-right: auto;
  }

  .error {
    padding: 0 26px 10px;
    color: var(--tape-text);
  }
</style>
