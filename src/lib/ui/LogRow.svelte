<script lang="ts">
  import { size } from "../format";
  import type { LogRow, Survey } from "../survey.svelte";

  let { row, survey }: { row: LogRow; survey: Survey } = $props();

  const find = $derived(row.find);
  const picked = $derived(survey.picked.has(row.key));
</script>

<div
  class={["find", { picked, current: survey.cursor === row.key }]}
  id="row-{row.key}"
  role="option"
  tabindex="-1"
  aria-selected={picked}
  aria-label="{find.name}, {find.title}, {size(find.size)}"
  onclick={() => (survey.cursor = row.key)}
  onkeydown={() => {}}
>
  <input
    type="checkbox"
    tabindex="-1"
    checked={picked}
    aria-label={picked ? `Let go of ${find.name}` : `Pick ${find.name}`}
    onclick={(event) => {
      event.stopPropagation();
      survey.cursor = row.key;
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
    height: 100%;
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
