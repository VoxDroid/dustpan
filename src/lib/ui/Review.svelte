<script lang="ts">
  import { size, things } from "../format";
  import type { Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();

  const reviewing = $derived(survey.step === "review");
  const checks = $derived(new Map(survey.checked?.map((c) => [c.id, c])));
  const parts = $derived(survey.goes.reduce((sum, f) => sum + f.parts, 0));
  const stays = $derived(survey.checked?.filter((c) => c.why).length ?? 0);
  const gone = $derived(survey.outcomes.reduce((sum, o) => sum + o.size, 0));
  const kept = $derived(survey.outcomes.filter((o) => o.state === "stayed" || o.state === "part"));
  const ready = $derived(survey.goes.length > 0);
</script>

<div class="review">
  <main>
    <div class="top">
      {#if reviewing}
        <h1>Before it goes</h1>
        <p>Each one has just been looked at again. Nothing has been moved yet.</p>
      {:else if survey.step === "cleaning"}
        <h1>{size(gone)} <span>gone</span></h1>
      {:else}
        <h1>{size(gone)} <span>gone</span></h1>
        <p>
          {kept.length
            ? `${things(kept.length)} stayed, with the reason next to it.`
            : "Everything went as planned."}
        </p>
      {/if}
    </div>
    <div class="middle">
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
    </div>
  </main>

  <aside>
    {#if reviewing}
      <h2>{survey.checked ? size(survey.goesSize) : "…"}</h2>
      <p class="sub">
        {#if survey.checked}{things(parts)}{stays
            ? `, and ${stays} that ${stays === 1 ? "stays" : "stay"}`
            : ""}{:else}Looking again{/if}
      </p>

      {#if survey.error}<p class="error" role="alert">{survey.error}</p>{/if}
      <div class="acts">
        <button class="act" disabled={!ready} onclick={() => survey.clean()}>
          Move {things(parts)} to the bin
        </button>
        <button class="quiet" onclick={() => survey.back()}>Back to the list</button>
      </div>
    {:else}
      <h2>{size(gone)}</h2>
      <div class="acts">
        <button class="quiet" onclick={() => (survey.step = "log")}> Back to the list </button>
      </div>
    {/if}
  </aside>
</div>

<style>
  .review {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 380px;
    height: 100%;
  }

  main {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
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
  .sub,
  small {
    color: var(--mid);
  }

  .top p,
  .sub {
    margin-top: 6px;
    font-size: 14.5px;
  }

  .middle {
    flex: 1;
    min-height: 0;
  }

  ul {
    overflow-y: auto;
    height: 100%;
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

  aside {
    display: flex;
    flex-direction: column;
    overflow: hidden auto;
    padding: 24px 28px 26px;
    border-left: 1px solid var(--line);
    background: var(--sheet);
  }

  h2 {
    font-size: 54px;
    font-weight: 400;
    line-height: 0.95;
  }

  .error {
    margin-top: 18px;
    color: var(--tape-text);
  }

  .acts {
    display: flex;
    flex-direction: column;
    gap: 9px;
    margin-top: auto;
    padding-top: 26px;
  }

  .acts button {
    text-align: center;
  }

  .acts .act {
    padding-block: 14px 13px;
    font-size: 18px;
  }
</style>
