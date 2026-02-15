<script module lang="ts">
  /** One row of the log. */
  export interface SectionRow {
    key: string;
    height: number;
  }
</script>

<script lang="ts" generics="Row extends SectionRow">
  import type { Snippet } from "svelte";

  interface Props {
    rows: Row[];
    row: Snippet<[Row, number]>;
    label: string;
    cursor?: string | null;
    onkeydown?: (event: KeyboardEvent) => void;
  }

  let { rows, row, label, cursor = null, onkeydown }: Props = $props();
</script>

<div
  class="list"
  {onkeydown}
  tabindex="0"
  role="listbox"
  aria-label={label}
  aria-multiselectable="true"
  aria-activedescendant={cursor ? `row-${cursor}` : undefined}
>
  {#each rows as item, i (item.key)}
    <div class="row" role="presentation" style:height="{item.height}px">
      {@render row(item, i)}
    </div>
  {/each}
</div>

<style>
  .list {
    flex: 1;
    overflow-y: auto;
    padding: 0 0 20px 12px;
    outline: none;
  }
</style>
