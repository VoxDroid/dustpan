<script lang="ts">
  import { size } from "../format";
  import type { Find } from "../contract";
  import { keyOf, type Survey } from "../survey.svelte";

  let { find, survey }: { find: Find; survey: Survey } = $props();

  const key = $derived(keyOf(find));
  const picked = $derived(survey.picked.has(key));
</script>

<div
  class={["find", { picked, current: survey.cursor === key }]}
  id="row-{key}"
  role="option"
  tabindex="-1"
  aria-selected={picked}
  aria-label="{find.name}, {find.title}, {size(find.size)}"
  onclick={() => (survey.cursor = key)}
  onkeydown={() => {}}
>
  <input
    type="checkbox"
    tabindex="-1"
    checked={picked}
    aria-label={picked ? `Let go of ${find.name}` : `Pick ${find.name}`}
    onclick={(event) => {
      event.stopPropagation();
      survey.cursor = key;
      survey.toggle(find);
    }}
  />
  <b>{find.name}</b>
  <span>{find.place}</span>
  <div class="size">{size(find.size)}</div>
</div>

<style>
  .find {
    display: grid;
    align-items: center;
    height: 40px;
    padding: 0 22px 0 14px;
    border-top: 1px solid var(--line);
  }

  .find {
    grid-template-columns: 16px minmax(0, 1fr) minmax(0, 2fr) 92px;
    column-gap: 14px;
  }

  .current {
    background: var(--sheet);
    box-shadow: inset 0 0 0 1.5px var(--ink);
  }

  b,
  span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  b {
    font-weight: 500;
  }

  span {
    color: var(--mid);
    font-size: 13px;
  }

  .size {
    text-align: right;
    white-space: nowrap;
  }
</style>
