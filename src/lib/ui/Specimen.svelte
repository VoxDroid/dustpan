<script lang="ts">
  import type { Find } from "../contract";
  import { ago, count, size, sizeParts } from "../format";
  import { rockOf } from "../kinds";
  import Swatch from "../strata/Swatch.svelte";
  import { keyOf, type Survey } from "../survey.svelte";

  let { find, survey, theme, now }: { find: Find; survey: Survey; theme: string; now: number } = $props();

  const rebuild = $derived(find.rebuild);

  const picked = $derived(survey.picked.has(keyOf(find)));
  const [number, unit] = $derived(sizeParts(find.size));
  let full = $state(340);
  const room = $derived(full - 48);
  const command = $derived(/^(cargo|npm|pnpm|yarn|dotnet|mvn|next) /.test(rebuild));
</script>

<article bind:clientWidth={full}>
  <Swatch
    pieces={[{ key: keyOf(find), rock: rockOf(find.rule), size: 1 }]}
    width={room}
    height={30}
    {theme}
  />
  <h2 class="select">{find.name}</h2>
  <p class="sub">
    {find.title.charAt(0).toUpperCase() + find.title.slice(1)}, last changed {ago(now - find.changed)}
  </p>
  <p class="size">{number}<small>{unit}</small><span>{count(find.files)} files</span></p>

  {#if find.biggest.length}
    <h3>The biggest of {count(find.parts)}</h3>
    <ul class="biggest">
      {#each find.biggest as part (part.name)}
        <li><span>{part.name.split("\\").slice(-2).join("\\")}</span>{size(part.size)}</li>
      {/each}
    </ul>
  {:else}
    <h3>Where it is</h3>
    <p class="path select">{find.path}</p>
  {/if}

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

  <h3>To get it back</h3>
  {#if command}
    <button class="command" onclick={() => navigator.clipboard.writeText(rebuild)} title="Copy">
      {rebuild}
    </button>
  {:else}
    <p class="back">{rebuild}</p>
  {/if}

  <footer>
    <button class="link" onclick={() => survey.reveal(find)}>Show in Explorer</button>
    <button class="link" onclick={() => survey.openSource(find.source)}>What the rule rests on</button>
  </footer>
  <button class={picked ? "quiet" : "act"} disabled={survey.busy} onclick={() => survey.toggle(find)}>
    {picked ? "Let go of it" : "Pick it"}
  </button>
</article>

<style>
  article {
    display: flex;
    flex-direction: column;
    min-height: 100%;
    padding: 24px;
  }

  h2 {
    margin-top: 18px;
    overflow-wrap: anywhere;
    font-size: 32px;
    font-weight: 500;
    font-stretch: 75%;
    line-height: 1.02;
  }

  .sub {
    margin-top: 5px;
    color: var(--mid);
    font-stretch: 85%;
  }

  .size {
    margin-top: 10px;
    font-size: 30px;
    font-stretch: 78%;
    line-height: 1;
  }

  .size small {
    margin-left: 5px;
    font-size: 17px;
  }

  .size span {
    margin-left: 12px;
    color: var(--mid);
    font-size: 14px;
    font-stretch: 85%;
  }

  h3 {
    margin: 24px 0 7px;
    color: var(--mid);
    font-size: 13.5px;
    font-weight: 500;
    font-stretch: 85%;
  }

  ul {
    padding: 0;
    list-style: none;
  }

  .biggest li {
    display: flex;
    justify-content: space-between;
    gap: 16px;
    padding: 3px 0;
  }

  .biggest span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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

  .command {
    font-size: 19px;
    font-stretch: 84%;
  }

  .command:hover {
    text-decoration: underline;
    text-decoration-thickness: 1px;
    text-underline-offset: 4px;
  }

  footer {
    display: flex;
    gap: 18px;
    margin-top: auto;
    padding: 26px 0 16px;
    font-size: 14px;
  }

  article > :last-child {
    text-align: center;
  }
</style>
