<script lang="ts">
  import type { Checked, Find } from "../contract";
  import { count, size, sizeParts, things } from "../format";
  import { rockOf } from "../kinds";
  import Section, { type SectionRow } from "../strata/Section.svelte";
  import { keyOf, type Outcome, type Survey } from "../survey.svelte";

  let { survey, theme }: { survey: Survey; theme: string } = $props();

  type Row = SectionRow & { find: Find; checked: Checked | null; outcome: Outcome | null };

  const reviewing = $derived(survey.step === "review");
  let typed = $state("");

  const checks = $derived(new Map(survey.checked?.map((c) => [c.id, c])));
  const rows = $derived.by((): Row[] => {
    const list = reviewing
      ? survey.reviewed.map((find) => ({ find, outcome: null as Outcome | null }))
      : survey.outcomes.map((outcome) => ({ find: outcome.find, outcome }));
    return list.map(({ find, outcome }) => ({
      key: keyOf(find),
      height: 60,
      layer: { size: find.size, rock: rockOf(find.rule), band: 0 },
      find,
      checked: reviewing ? (checks.get(find.id) ?? null) : null,
      outcome,
    }));
  });

  const drive = $derived(
    survey.driveOf((reviewing ? survey.reviewed[0]?.path : undefined) ?? survey.outcomes[0]?.find.path ?? ""),
  );
  const forGood = $derived(
    survey.goes.filter((g) => g.goes === "delete").reduce((sum, g) => sum + g.count, 0),
  );
  const parts = $derived(survey.goes.reduce((sum, g) => sum + g.count, 0));
  const stays = $derived(survey.checked ? survey.reviewed.reduce((sum, f) => sum + f.parts, 0) - parts : 0);
  const looks = $derived(survey.goes.some((g) => g.find.level === "check"));
  const gone = $derived(survey.outcomes.reduce((sum, o) => sum + o.size, 0));
  const kept = $derived(survey.outcomes.filter((o) => o.state === "stayed" || o.state === "part"));
  const moved = $derived(survey.outcomes.filter((o) => o.moved));
  const working = $derived(survey.outcomes.find((o) => o.state === "working"));
  /** What went to the bin still takes its place on the drive. */
  const recycled = $derived(
    survey.outcomes.filter((o) => o.gone && (!survey.permanent || o.find.level === "check")),
  );
  // The bar is about one drive, so only what was on that one counts for it.
  const here = (find: Find) => survey.driveOf(find.path)?.root === drive?.root;
  const binned = $derived(recycled.reduce((sum, o) => sum + (here(o.find) ? o.size : 0), 0));
  const going = $derived(survey.goes.reduce((sum, g) => sum + (here(g.find) ? g.size : 0), 0));
  const ready = $derived(
    survey.goes.length > 0 && (!survey.permanent || typed.trim().toLowerCase() === "delete"),
  );

  const word = (row: Row) => {
    if (row.outcome) {
      const { state, text, gone: n } = row.outcome;
      if (state === "waiting") return "";
      if (state === "working") return "Going";
      if (state === "gone")
        return survey.permanent && row.find.level === "safe" ? "Deleted" : "In the Recycle Bin";
      if (row.outcome.moved) return `Have a look: ${text}`;
      if (state === "part") return `${things(n)} gone. ${text}`;
      return `Stays: ${text}`;
    }
    if (!row.checked) return survey.checked ? "Stays: it is not in the list any more" : "Looking again";
    const { why, count: goes, goes: way } = row.checked;
    if (!goes) return `Stays: ${why}`;
    const rest = row.find.parts - goes;
    if (rest) return `${count(goes)} go, ${count(rest)} stay: ${why}`;
    if (!survey.permanent) return "As you saw it";
    return way === "delete" ? "Goes for good" : "Goes to the bin";
  };
</script>

<div class="review">
  <main>
    <div class="top">
      {#if reviewing}
        <h1>Before it goes</h1>
        <p>Each one has just been looked at again. Nothing has been moved yet.</p>
      {:else if survey.step === "cleaning"}
        <h1>{size(gone)} <span>gone</span></h1>
        <p>
          {working ? `Now ${working.find.name}` : "Starting"}{survey.closing
            ? ". The window closes as soon as this one is done"
            : ""}
        </p>
      {:else}
        <h1>{size(gone)} <span>{gone ? "gone" : moved.length ? "gone" : "gone, everything stayed"}</span></h1>
        <p>
          {survey.stopped ? "You stopped it. " : ""}{moved.length
            ? `${things(moved.length)} did not go and ${moved.length === 1 ? "is" : "are"} not where ${moved.length === 1 ? "it was" : "they were"}. `
            : ""}{kept.length > moved.length
            ? `${things(kept.length - moved.length)} stayed, with the reason next to it.`
            : kept.length
              ? ""
              : survey.error
                ? ""
                : "Everything went as planned."}
        </p>
      {/if}
    </div>
    <div class="middle">
      <Section
        {rows}
        label="What goes"
        taken={(key) => {
          const row = rows.find((r) => r.key === key);
          return !row?.outcome && !!row?.checked?.why;
        }}
        gone={(key) => rows.find((r) => r.key === key)?.outcome?.state === "gone"}
        {theme}
      >
        {#snippet row(item)}
          {const [number, unit] = $derived(sizeParts(item.find.size))}
          {const stay = $derived(
            !!item.checked?.why || item.outcome?.state === "stayed" || item.outcome?.state === "part",
          )}
          <div class={["row", { stay, over: item.outcome?.state === "gone" }]}>
            <div class="what">
              <b>{item.find.name}</b><span>
                {#if item.find.title !== item.find.name}<i>{item.find.title}</i>{/if}
                {item.find.place}
              </span>
            </div>
            <div class="state" aria-live="polite">{word(item)}</div>
            <div class="size">{number}<small>{unit}</small></div>
          </div>
        {/snippet}
      </Section>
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

      <fieldset>
        <legend>Where it goes</legend>
        <label>
          <input
            type="radio"
            name="how"
            checked={!survey.permanent}
            onchange={() => survey.setPermanent(false)}
          />
          <span>
            <b>To the Recycle Bin</b>You can bring it back. The space is free once you empty the bin.
          </span>
        </label>
        <label>
          <input
            type="radio"
            name="how"
            checked={survey.permanent}
            onchange={() => ((typed = ""), survey.setPermanent(true))}
          />
          <span>
            <b>Deleted for good</b>Free at once, and only for what is safe.{looks
              ? ` What needs a look still goes to the bin.`
              : ""}
          </span>
        </label>
      </fieldset>

      {#if drive}
        <h3>Drive {drive.root.slice(0, 2)}</h3>
        <div class="drive" aria-hidden="true">
          <i style:flex={drive.total - drive.free - going}></i>
          <i class="going" style:flex={going}></i>
          <i class="free" style:flex={drive.free}></i>
        </div>
        <p class="sub">{size(drive.free)} free now, {size(drive.free + going)} after</p>
      {/if}

      {#if survey.error}<p class="error" role="alert">{survey.error}</p>{/if}
      <div class="acts">
        {#if survey.overview?.admin}
          <p class="sub">
            Dustpan does not clean with administrator rights. Start it the normal way; nothing it cleans needs
            them.
          </p>
        {:else}
          {#if survey.permanent}
            <label class="type">
              Type <b>delete</b> to unlock the button<input
                bind:value={typed}
                spellcheck="false"
                autocomplete="off"
              />
            </label>
          {/if}
          <button class="act" disabled={!ready} onclick={() => survey.clean()}>
            {forGood === 0
              ? `Move ${things(parts)} to the bin`
              : parts === forGood
                ? `Delete ${things(parts)}`
                : `Delete ${count(forGood)}, recycle ${count(parts - forGood)}`}
          </button>
        {/if}
        <button class="quiet" onclick={() => survey.back()}>Back to the list</button>
      </div>
    {:else if survey.step === "cleaning"}
      <h2>
        {survey.outcomes.filter((o) => o.state !== "waiting" && o.state !== "working").length} of {survey
          .outcomes.length}
      </h2>
      <p class="sub">Each one is checked once more right before it goes.</p>
      <div class="acts"><button class="quiet" onclick={() => survey.stop()}>Stop after this one</button></div>
    {:else}
      <h2>{size((drive?.free ?? 0) + binned)}</h2>
      <p class="sub">
        {binned
          ? `free on ${drive?.root.slice(0, 2)} once you empty the Recycle Bin. Until then it is ${size(drive?.free ?? 0)}.`
          : `free on ${drive?.root.slice(0, 2)}${gone ? " now." : ", as before."}`}
      </p>
      {#if drive}
        <div class="drive" aria-hidden="true">
          <i style:flex={drive.total - drive.free - binned}></i>
          {#if binned}<i class="going" style:flex={binned}></i>{/if}
          <i class="free" style:flex={drive.free}></i>
        </div>
      {/if}
      {#if survey.error}<p class="error" role="alert">{survey.error}</p>{/if}
      {#if moved.length}
        <h3>Not where it was</h3>
        {#each moved as o (keyOf(o.find))}
          <p class="tip select"><b>{o.find.name}</b> {o.text}</p>
        {/each}
        {#if !survey.overview?.demo}
          <p class="tip select">
            Everything dustpan did is written down in %LOCALAPPDATA%\dustpan\history.jsonl.
          </p>
        {/if}
      {/if}
      {#if kept.length > moved.length}
        <h3>What to do about the rest</h3>
        <p class="tip">
          Close the program that uses it and try again. What has changed shows up again the next time you
          look.
        </p>
      {/if}
      <div class="acts">
        {#if recycled.length}<button class="act" onclick={survey.openBin}>Open the Recycle Bin</button>{/if}
        <button class="quiet" onclick={() => ((survey.step = "log"), (survey.error = ""))}>
          Back to the list
        </button>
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
    font-stretch: 75%;
    line-height: 1;
  }

  h1 span,
  .top p,
  .sub {
    color: var(--mid);
  }

  .top p,
  .sub {
    margin-top: 6px;
    font-size: 14.5px;
    font-stretch: 86%;
  }

  .middle {
    flex: 1;
    min-height: 0;
  }

  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 176px) 92px;
    gap: 16px;
    align-items: center;
    height: 100%;
    padding: 0 22px 0 14px;
    border-top: 1px solid var(--line);
    transition: opacity 0.3s;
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
    font-size: 18px;
    font-weight: 500;
    font-stretch: 86%;
    line-height: 1.2;
  }

  .what span {
    color: var(--mid);
    font-size: 13px;
    font-stretch: 82%;
  }

  .what i {
    margin-right: 5px;
    color: var(--ink);
    font-style: normal;
  }

  .state {
    font-size: 14px;
    font-stretch: 85%;
    line-height: 1.25;
  }

  .stay .state {
    color: var(--tape-text);
  }

  .stay .size,
  .over .what,
  .over .size {
    opacity: 0.45;
  }

  .size {
    font-size: 21px;
    font-stretch: 78%;
    text-align: right;
  }

  .size small {
    display: inline-block;
    width: 25px;
    margin-left: 4px;
    font-size: 13px;
    text-align: left;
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
    font-stretch: 75%;
    line-height: 0.95;
  }

  fieldset {
    margin: 28px 0 0;
    padding: 0;
    border: 0;
  }

  legend,
  h3 {
    padding: 0;
    color: var(--mid);
    font-size: 13.5px;
    font-weight: 500;
    font-stretch: 85%;
  }

  h3 {
    margin-top: 28px;
  }

  fieldset label {
    display: grid;
    grid-template-columns: 20px 1fr;
    gap: 11px;
    margin-top: 12px;
    color: var(--mid);
    font-size: 14px;
    line-height: 1.35;
  }

  fieldset b {
    display: block;
    color: var(--ink);
    font-size: 17px;
    font-weight: 500;
    font-stretch: 86%;
  }

  input[type="radio"] {
    appearance: none;
    width: 18px;
    height: 18px;
    margin: 2px 0 0;
    border: 1.5px solid var(--mid);
    border-radius: 50%;
  }

  input[type="radio"]:checked {
    border: 5.5px solid var(--ink);
  }

  .drive {
    display: flex;
    height: 26px;
    margin-top: 9px;
    box-shadow: inset 0 0 0 1.5px var(--ink);
  }

  .sub + .drive {
    margin-top: 22px;
  }

  .drive i {
    background: var(--soil);
    box-shadow: inset 0 0 0 1.5px var(--ink);
  }

  .drive .going {
    margin: 0 -1.5px;
    background: repeating-linear-gradient(-45deg, var(--tape) 0 1.5px, transparent 1.5px 7px);
  }

  .drive .free {
    background: none;
  }

  .tip {
    margin-top: 6px;
    line-height: 1.45;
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

  .type {
    display: block;
    font-size: 14px;
  }

  .type input {
    display: block;
    width: 100%;
    margin-top: 6px;
    padding: 9px 12px 8px;
    border: 0;
    background: var(--paper);
    box-shadow: inset 0 0 0 1px var(--mid);
    font-size: 17px;
    user-select: text;
  }
</style>
