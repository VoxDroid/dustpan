<script lang="ts">
  import { count, size } from "../format";
  import { rockOf } from "../kinds";
  import Swatch from "../strata/Swatch.svelte";
  import type { Survey } from "../survey.svelte";

  let { survey, theme }: { survey: Survey; theme: string } = $props();
</script>

<section>
  <h2>Legend</h2>
  <p>Every kind has its own rock. Click one to see only that.</p>
  <ul>
    {#each survey.legend as kind (kind.title)}
      {const on = $derived(survey.kinds.has(kind.title))}
      <li>
        <button
          aria-pressed={on}
          class={{ off: survey.kinds.size > 0 && !on }}
          onclick={() => (on ? survey.kinds.delete(kind.title) : survey.kinds.add(kind.title))}
        >
          <Swatch
            pieces={[{ key: kind.title, rock: rockOf(kind.rule), size: 1 }]}
            width={54}
            height={30}
            {theme}
          />
          <span>{kind.title}<small>{count(kind.count)}</small></span>
          <b>{size(kind.size)}</b>
        </button>
      </li>
    {/each}
  </ul>
  {#if survey.kinds.size}<button class="link all" onclick={() => survey.kinds.clear()}>
      Show every kind
    </button>{/if}
</section>

<style>
  section {
    padding: 24px;
  }

  h2 {
    font-size: 24px;
    font-weight: 500;
    font-stretch: 76%;
    line-height: 1.1;
  }

  p {
    margin: 4px 0 16px;
    color: var(--mid);
    font-size: 14px;
    font-stretch: 85%;
  }

  ul {
    margin: 0 -8px;
    padding: 0;
    list-style: none;
  }

  li button {
    display: grid;
    grid-template-columns: 54px 1fr auto;
    gap: 13px;
    align-items: center;
    width: 100%;
    padding: 5px 8px;
    transition: opacity 0.12s;
  }

  li button:hover {
    background: var(--hover);
  }

  .off {
    opacity: 0.42;
  }

  small {
    margin-left: 7px;
    color: var(--mid);
    font-size: 13px;
  }

  b {
    font-size: 16px;
    font-weight: 400;
    font-stretch: 80%;
  }

  .all {
    margin-top: 12px;
    font-size: 14px;
  }
</style>
