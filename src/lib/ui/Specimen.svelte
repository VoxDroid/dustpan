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

  .path {
    overflow-wrap: anywhere;
  }

  article > :last-child {
    text-align: center;
  }
</style>
