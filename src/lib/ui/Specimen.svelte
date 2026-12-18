<script lang="ts">
  import type { Find } from "../contract";
  import { ago, count, size, sizeParts } from "../format";
  import { rockOf } from "../kinds";
  import Swatch from "../strata/Swatch.svelte";
  import { keyOf, type Survey } from "../survey.svelte";

  let { find, survey, theme, now }: { find: Find; survey: Survey; theme: string; now: number } = $props();

  interface Line {
    name: string;
    note?: string;
    level: number;
    last: boolean;
    proof?: boolean;
    folder?: boolean;
  }

  const beside = $derived(find.evidence.filter((e) => e.file && e.text.endsWith("next to it")));
  const inside = $derived(find.evidence.filter((e) => e.file && !e.text.endsWith("next to it")));
  const checks = $derived(
    find.evidence.filter((e) => !e.file && !/next to it$|in it$|around it$/.test(e.text)),
  );
  const own = $derived(find.path.split("\\").at(-1) ?? "");
  const around = $derived(find.place.includes("\\") ? find.place.slice(0, find.place.lastIndexOf("\\")) : "");

  /** The folder as it lies on the disk, with the files that give it away. */
  const lines = $derived.by((): Line[] => {
    if (find.parts > 1 || (!beside.length && !inside.length)) return [];
    const out: Line[] = [{ name: `${around}\\`, level: 0, last: false, folder: true }];
    for (const e of beside)
      out.push({ name: e.file!, note: NOTES[e.file!] ?? "next to it", level: 1, last: false, proof: true });
    out.push({ name: `${own}\\`, note: size(find.size), level: 1, last: true, folder: true });
    inside.forEach((e, i) =>
      out.push({
        name: e.file!,
        note: NOTES[e.file!] ?? "in it",
        level: 2,
        last: i === inside.length - 1,
        proof: true,
      }),
    );
    return out;
  });

  const NOTES: Record<string, string> = {
    "Cargo.toml": "a Rust project",
    ".rustc_info.json": "written by cargo",
    "CACHEDIR.TAG": "says that this is a cache",
    "package.json": "a Node project",
    "pnpm-lock.yaml": "pins the versions",
    "package-lock.json": "pins the versions",
    "yarn.lock": "pins the versions",
    ".modules.yaml": "written by pnpm",
    ".package-lock.json": "written by npm",
    ".yarn-integrity": "written by Yarn",
    "pyvenv.cfg": "written by Python's venv",
    "requirements.txt": "lists what to install",
    "pyproject.toml": "lists what to install",
    "build-manifest.json": "written by Next.js",
    "project.assets.json": "written by dotnet restore",
    "CMakeCache.txt": "written by CMake",
    ArtifactDB: "written by Unity",
  };

  /** The one command that fits this project, where the rule names several. */
  const rebuild = $derived.by(() => {
    if (find.rule !== "node-modules") return find.rebuild;
    const lock = find.evidence.find(
      (e) => e.file && /lock|shrinkwrap/.test(e.file) && !e.file.startsWith("."),
    )?.file;
    if (lock === "pnpm-lock.yaml") return "pnpm install";
    return lock === "yarn.lock" ? "yarn install --frozen-lockfile" : "npm ci";
  });

  /** Sentences start with a capital, commands do not. */
  const sentence = $derived(
    /^(python|cmake) /.test(rebuild) ? rebuild : rebuild.charAt(0).toUpperCase() + rebuild.slice(1),
  );

  let named = $state.raw<{ find: Find; names: Find["biggest"] } | null>(null);
  const all = $derived(named?.find === find ? named.names : null);

  const picked = $derived(survey.picked.has(keyOf(find)));
  const [number, unit] = $derived(sizeParts(find.size));
  let full = $state(340);
  const room = $derived(full - 48);
  let copied = $state(false);
  async function copy() {
    await navigator.clipboard.writeText(rebuild);
    copied = true;
    setTimeout(() => (copied = false), 1600);
  }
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

  {#if lines.length}
    <h3>How dustpan knows</h3>
    <ul class="tree">
      {#each lines as line (line.level + line.name)}
        <li class={[`l${line.level}`, { last: line.last, proof: line.proof }]}>
          <span class="select">{line.name}</span>
          {#if line.note}<em>{line.note}</em>{/if}
        </li>
      {/each}
    </ul>
  {:else if find.biggest.length}
    <h3>{all ? `All ${count(find.parts)}` : `The biggest of ${count(find.parts)}`}</h3>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <ul class={["biggest", { all }]} tabindex={all ? 0 : undefined}>
      {#each all ?? find.biggest as part (part.name)}
        <li><span title={part.name}>{part.name.split("\\").slice(-2).join("\\")}</span>{size(part.size)}</li>
      {/each}
    </ul>
    {#if !all && find.parts > find.biggest.length}
      <button class="link more" onclick={async () => (named = { find, names: await survey.names(find) })}>
        Show all {count(find.parts)}
      </button>
    {/if}
  {:else}
    <h3>Where it is</h3>
    <p class="path select">{find.path}</p>
  {/if}

  <h3>Checked just now</h3>
  <ul class="checks">
    {#each checks as check (check.text)}
      <li>
        <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2 6.5l2.7 2.7L10 3" /></svg>{check.text
          .charAt(0)
          .toUpperCase() + check.text.slice(1)}
      </li>
    {/each}
  </ul>

  <h3>To get it back</h3>
  {#if command}
    <button class="command" onclick={copy} title="Copy">{copied ? "Copied" : rebuild}</button>
  {:else}
    <p class="back">{sentence}</p>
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

  .tree li {
    position: relative;
    padding: 2.5px 0;
    line-height: 1.35;
  }

  .tree .l1 {
    padding-left: 20px;
  }

  .tree .l2 {
    padding-left: 44px;
  }

  /* The lines of the tree: a stem from above and a branch to the name. */
  .tree .l1::before,
  .tree .l2::before {
    content: "";
    position: absolute;
    top: 0;
    left: 5px;
    width: 10px;
    height: 100%;
    border-left: 1.5px solid var(--line);
    background: linear-gradient(var(--line), var(--line)) 0 50% / 10px 1.5px no-repeat;
  }

  .tree .l2::before {
    left: 29px;
  }

  .tree .last::before {
    height: 50%;
    border-bottom: 1.5px solid var(--line);
    background: none;
  }

  .tree em {
    margin-left: 7px;
    color: var(--mid);
    font-size: 13px;
    font-style: normal;
    font-stretch: 82%;
  }

  .proof span {
    color: var(--tape-text);
    font-weight: 500;
  }

  .biggest li {
    display: flex;
    justify-content: space-between;
    gap: 16px;
    padding: 3px 0;
  }

  .biggest.all {
    max-height: 300px;
    overflow-y: auto;
  }

  .biggest.all li {
    content-visibility: auto;
    contain-intrinsic-height: auto 25px;
  }

  .more {
    margin-top: 6px;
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
