<script lang="ts">
  import { count, size } from "../format";
  import { rockOf } from "../kinds";
  import Swatch from "../strata/Swatch.svelte";
  import type { Survey } from "../survey.svelte";

  let { survey, theme }: { survey: Survey; theme: string } = $props();
</script>

<section>
  <h2>Legend</h2>
  <p>Every kind has its own rock.</p>
  <ul>
    {#each survey.legend as kind (kind.title)}
      <li>
        <div class="kind">
          <Swatch
            pieces={[{ key: kind.title, rock: rockOf(kind.rule), size: 1 }]}
            width={54}
            height={30}
            {theme}
          />
          <span>{kind.title}<small>{count(kind.count)}</small></span>
          <b>{size(kind.size)}</b>
        </div>
      </li>
    {/each}
  </ul>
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

  .kind {
    display: grid;
    grid-template-columns: 54px 1fr auto;
    gap: 13px;
    align-items: center;
    padding: 5px 8px;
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
</style>
