<script lang="ts">
  import type { Find } from "../contract";

  let { find }: { find: Find } = $props();
</script>

<div class="find">
  <b>{find.name}</b>
  <span>{find.path}</span>
  <div class="size">{(find.size / 1e9).toFixed(1)} GB</div>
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
