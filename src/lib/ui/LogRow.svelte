<script lang="ts">
  import { age, count, size } from "../format";
  import type { LogRow, Survey } from "../survey.svelte";

  interface Props {
    row: LogRow;
    survey: Survey;
    now: number;
  }

  let { row, survey, now }: Props = $props();

  const HEADS = {
    safe: "Safe to clean",
    check: "Have a look first",
  } as const;
</script>

{#if row.type === "head"}
  <div class="head">
    <h2>{HEADS[row.band]}</h2>
    {#if row.band === "safe" || row.band === "check"}
      {@const band = row.band}
      {@const all = survey.shown
        .filter((f) => f.level === band)
        .every((f) => survey.picked.has(`${f.rule}|${f.path}`))}
      <button class="link" onclick={() => survey.toggleAll(band)}>
        {all ? "Let go of all" : `Pick all ${count(row.count)}`}
      </button>
    {/if}
    {#if row.size}<strong>{size(row.size)}</strong>{/if}
  </div>
{:else if row.type === "find"}
  {@const find = row.find}
  {@const picked = survey.picked.has(row.key)}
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
    <div class="what">
      <b>{find.name}</b>
      <span>
        {#if find.title !== find.name}<i>{find.title}</i>{/if}
        {find.place}
      </span>
    </div>
    <div class="age">{age(now - find.changed)}</div>
    <div class="size">{size(find.size)}</div>
  </div>
{/if}

<style>
  .head {
    display: flex;
    align-items: baseline;
    gap: 14px;
    height: 100%;
    padding: 30px 22px 0 14px;
  }

  h2 {
    font-size: 21px;
    font-weight: 500;
    white-space: nowrap;
  }

  .head .link {
    margin-left: auto;
    font-size: 14px;
    white-space: nowrap;
  }

  .head strong {
    min-width: 84px;
    margin-left: auto;
    font-size: 17px;
    font-weight: 500;
    text-align: right;
    white-space: nowrap;
  }

  .find {
    display: grid;
    align-items: center;
    height: 100%;
    padding: 0 22px 0 14px;
    border-top: 1px solid var(--line);
  }

  .find {
    grid-template-columns: 16px minmax(0, 1fr) 84px 92px;
    column-gap: 14px;
  }

  .current {
    background: var(--sheet);
    box-shadow: inset 0 0 0 1.5px var(--ink);
  }

  .what {
    min-width: 0;
  }

  .what b,
  .what span {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .what b {
    font-size: 17px;
    font-weight: 500;
    line-height: 1.2;
  }

  .what span {
    color: var(--mid);
    font-size: 13px;
  }

  .what i {
    margin-right: 5px;
    color: var(--ink);
    font-style: normal;
  }

  .age {
    overflow: hidden;
    color: var(--mid);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .age {
    text-align: right;
  }

  .size {
    font-size: 21px;
    text-align: right;
    white-space: nowrap;
  }
</style>
