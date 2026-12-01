<script lang="ts">
  import { age, count, size, sizeParts } from "../format";
  import type { LogRow, Survey } from "../survey.svelte";

  interface Props {
    row: LogRow;
    survey: Survey;
    now: number;
  }

  let { row, survey, now }: Props = $props();

  const HEADS = {
    safe: ["Safe to clean", "The tool that made it makes it again."],
    check: ["Have a look first", "Only you know if you still need it."],
    left: ["Stays", "It looks like something to clean, and is not."],
    caches: ["Better left to its own tool", "The command empties it."],
  } as const;

  let copied = $state(false);
  async function copy(text: string) {
    await navigator.clipboard.writeText(text);
    copied = true;
    setTimeout(() => (copied = false), 1600);
  }
</script>

{#if row.type === "head"}
  <div class="head">
    <h2>{HEADS[row.band][0]}</h2>
    <p>{HEADS[row.band][1]}</p>
    {#if row.band === "safe" || row.band === "check"}
      {const band = $derived(row.band)}
      {const all = $derived(
        survey.shown.filter((f) => f.level === band).every((f) => survey.picked.has(`${f.rule}|${f.path}`)),
      )}
      {#if !survey.busy}
        <button class="link" onclick={() => survey.toggleAll(band)}>
          {all ? "Let go of all" : `Pick all ${count(row.count)}`}
        </button>
      {/if}
    {/if}
    {#if row.size}<strong>{size(row.size)}</strong>{/if}
  </div>
{:else if row.type === "find"}
  {const find = $derived(row.find)}
  {const picked = $derived(survey.picked.has(row.key))}
  {const [number, unit] = $derived(sizeParts(find.size))}
  <div
    class={["find", { picked, current: survey.cursor === row.key }]}
    id="row-{row.key}"
    role="option"
    tabindex="-1"
    aria-selected={picked}
    aria-label="{find.name}, {find.title}, {size(find.size)}"
    onclick={() => (survey.cursor = row.key)}
    ondblclick={() => survey.toggle(find)}
    onkeydown={() => {}}
  >
    <button
      class="pick"
      tabindex="-1"
      disabled={survey.busy}
      aria-label={picked ? `Let go of ${find.name}` : `Pick ${find.name}`}
      onclick={(event) => {
        event.stopPropagation();
        survey.cursor = row.key;
        survey.toggle(find);
      }}
    >
      <svg viewBox="0 0 20 20" aria-hidden="true">
        <rect x="1" y="1" width="18" height="18" />
        {#if picked}<path d="M4.5 10.5l3.8 3.8L15.5 6" />{/if}
      </svg>
    </button>
    <div class="what">
      <b>{find.name}</b>
      <span>
        {#if find.title !== find.name}<i>{find.title}</i>{/if}
        {find.place}
      </span>
    </div>
    <div class="proof">
      {find.evidence
        .flatMap((e) => e.file ?? [])
        .slice(0, 2)
        .join(", ")}
    </div>
    <div class="age">{age(now - find.changed)}</div>
    <div class="size">{number}<small>{unit}</small></div>
  </div>
{:else if row.type === "left"}
  <div class="aside">
    <div class="what"><b>{row.left.name}</b><span>{row.left.place}</span></div>
    <div class="why">{row.left.why}</div>
  </div>
{:else}
  <div class="aside">
    <div class="what">
      <b>{row.cache.title}</b><button class="command" onclick={() => copy(row.cache.command)}>
        {copied ? "Copied" : row.cache.command}
      </button>
    </div>
    <div class="size">{sizeParts(row.cache.size)[0]}<small>{sizeParts(row.cache.size)[1]}</small></div>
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
    font-stretch: var(--condensed);
    white-space: nowrap;
  }

  .head p {
    overflow: hidden;
    color: var(--mid);
    font-size: 14px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .head .link {
    margin-left: auto;
    font-size: 14px;
    white-space: nowrap;
  }

  .head strong {
    min-width: 84px;
    font-size: 17px;
    font-weight: 500;
    font-stretch: var(--condensed);
    text-align: right;
    white-space: nowrap;
  }

  .head p + strong {
    margin-left: auto;
  }

  .find,
  .aside {
    display: grid;
    align-items: center;
    height: 100%;
    padding: 0 22px 0 14px;
    border-top: 1px solid var(--line);
  }

  .find {
    grid-template-columns: 22px minmax(0, 1fr) 84px 92px;
    column-gap: 14px;
  }

  .aside {
    grid-template-columns: minmax(0, 1fr) auto;
    padding-left: 50px;
  }

  .find:hover {
    background: var(--hover);
  }

  .current,
  .current:hover {
    background: var(--sheet);
    box-shadow: inset 0 0 0 1.5px var(--ink);
  }

  .pick {
    width: 34px;
    height: 34px;
    margin-left: -6px;
    padding: 7px;
  }

  .pick svg {
    display: block;
    width: 20px;
    height: 20px;
    fill: none;
    stroke: var(--mid);
    stroke-width: 1.5;
  }

  .pick:hover svg {
    stroke: var(--ink);
  }

  .picked .pick svg {
    stroke: var(--tape-ink);
    stroke-width: 2.2;
  }

  .picked .pick rect {
    fill: var(--tape);
    stroke: var(--tape);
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
    font-stretch: 86%;
    line-height: 1.2;
  }

  .what span,
  .command {
    color: var(--mid);
    font-size: 13px;
    font-stretch: 82%;
  }

  .what i {
    margin-right: 5px;
    color: var(--ink);
    font-style: normal;
  }

  .proof,
  .age,
  .why {
    overflow: hidden;
    color: var(--mid);
    font-size: 13px;
    font-stretch: 82%;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .age {
    text-align: right;
  }

  .why {
    color: var(--ink);
    font-size: 14px;
  }

  .size {
    font-size: 21px;
    font-stretch: 78%;
    text-align: right;
    white-space: nowrap;
  }

  .size small {
    display: inline-block;
    width: 25px;
    margin-left: 4px;
    color: var(--mid);
    font-size: 13px;
    text-align: left;
  }

  .command:hover {
    color: var(--ink);
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .proof {
    display: none;
  }

  @container (max-width: 560px) {
    .head p {
      display: none;
    }
  }

  @container (max-width: 430px) {
    .find {
      grid-template-columns: 22px minmax(0, 1fr) 84px;
      column-gap: 10px;
      padding: 0 12px;
    }

    .age {
      display: none;
    }
  }

  /* The proof is in the panel at the right; with enough room it is in the row as well. */
  @container (min-width: 760px) {
    .find {
      grid-template-columns: 22px minmax(0, 1.4fr) minmax(0, 1fr) 84px 92px;
    }

    .proof {
      display: block;
    }
  }
</style>
