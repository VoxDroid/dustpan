<script module lang="ts">
  import type { Rock } from "../kinds";

  /** One row of the log. Rows with a layer are also part of the column at the left. */
  export interface SectionRow {
    key: string;
    height: number;
    layer?: { size: number; rock: Rock };
  }
</script>

<script lang="ts" generics="Row extends SectionRow">
  import type { Snippet } from "svelte";
  import { stack } from "./layout";

  interface Props {
    rows: Row[];
    row: Snippet<[Row, number]>;
    label: string;
    cursor?: string | null;
    onkeydown?: (event: KeyboardEvent) => void;
  }

  let { rows, row, label, cursor = null, onkeydown }: Props = $props();

  const TOP = 10;
  const BOTTOM = 18;

  let height = $state(0);

  const gutter = 16;
  const column = 128;

  const layered = $derived(rows.filter((r) => r.layer));
  const layers = $derived(
    stack(
      layered.map((r) => r.layer!.size),
      TOP,
      Math.max(TOP, height - BOTTOM),
    ),
  );
  const left = $derived(gutter + column + 18);
</script>

<div class="section" bind:clientHeight={height}>
  <!-- The column repeats what the list says, so it is only for the eyes and the mouse. -->
  <div class="column" aria-hidden="true" style:left="{gutter}px" style:width="{column}px">
    {#each layered as r, i (r.key)}
      <i
        style:top="{layers[i]!.y0}px"
        style:height="{layers[i]!.y1 - layers[i]!.y0}px"
        style:background="var(--{r.layer!.rock})"
      ></i>
    {/each}
  </div>
  <div
    class="list"
    style:left="{left}px"
    {onkeydown}
    tabindex="0"
    role="listbox"
    aria-label={label}
    aria-multiselectable="true"
    aria-activedescendant={cursor ? `row-${cursor}` : undefined}
  >
    <div>
      {#each rows as item, i (item.key)}
        <div class="row" role="presentation" style:height="{item.height}px">
          {@render row(item, i)}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .section {
    position: relative;
    height: 100%;
    overflow: hidden;
  }

  .column {
    position: absolute;
    top: 0;
  }

  .column i {
    position: absolute;
    right: 0;
    left: 0;
    box-shadow: inset 0 0 0 0.75px var(--ink);
  }

  .list {
    position: absolute;
    inset: 0;
    overflow: hidden auto;
    outline: none;
  }
</style>
