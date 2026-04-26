<script lang="ts">
  import type { Find } from "../contract";
  import { ago } from "../format";

  let { find, now }: { find: Find; now: number } = $props();
</script>

<article>
  <h2 class="select">{find.name}</h2>
  <p class="sub">
    {find.title.charAt(0).toUpperCase() + find.title.slice(1)}, last changed {ago(now - find.changed)}
  </p>

  <h3>Where it is</h3>
  <p class="path select">{find.path}</p>

  <h3>How dustpan knows</h3>
  <ul class="checks">
    {#each find.evidence as check (check.text)}
      <li>
        <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2 6.5l2.7 2.7L10 3" /></svg>{check.text
          .charAt(0)
          .toUpperCase() + check.text.slice(1)}
      </li>
    {/each}
  </ul>
</article>

<style>
  article {
    display: flex;
    flex-direction: column;
    min-height: 100%;
    padding: 24px;
  }

  h2 {
    overflow-wrap: anywhere;
    font-size: 32px;
    font-weight: 500;
    line-height: 1.02;
  }

  .sub {
    margin-top: 5px;
    color: var(--mid);
  }

  h3 {
    margin: 24px 0 7px;
    color: var(--mid);
    font-size: 13.5px;
    font-weight: 500;
  }

  ul {
    padding: 0;
    list-style: none;
  }

  .path {
    overflow-wrap: anywhere;
  }

  .checks li {
    display: flex;
    gap: 9px;
    padding: 2.5px 0;
    line-height: 1.35;
  }

  .checks svg {
    flex: none;
    width: 12px;
    height: 12px;
    margin-top: 4px;
    fill: none;
    stroke: var(--ink);
    stroke-width: 1.6;
  }

  article > :last-child {
    text-align: center;
  }
</style>
