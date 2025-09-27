<script lang="ts">
  import { size } from "../format";
  import type { Find } from "../contract";

  let { find }: { find: Find } = $props();
</script>

<div class="find" aria-label="{find.name}, {find.title}, {size(find.size)}">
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
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr) 92px;
    column-gap: 14px;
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
