<script lang="ts">
  import { size, things } from "../format";
  import { type Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();
  const parts = $derived(survey.picks.reduce((sum, f) => sum + f.parts, 0));
  let sure = $state(false);
</script>

<div class="pan">
  <p aria-live="polite"><b>{size(survey.pickedSize)}</b> {things(parts)} in the pan</p>
  <button class="link" onclick={() => survey.picked.clear()}>Empty the pan</button>
  <button class="act" disabled={survey.busy} onclick={() => (sure ? survey.clean() : (sure = true))}>
    {sure ? "Yes, move them" : "Move to the Recycle Bin"}
  </button>
</div>

<style>
  .pan {
    display: flex;
    align-items: center;
    gap: 18px;
    height: 68px;
    padding: 0 22px 0 26px;
    border-top: 1px solid var(--line);
    background: var(--sheet);
  }

  b {
    margin-right: 8px;
    font-size: 24px;
    font-weight: 400;
  }

  p,
  button {
    white-space: nowrap;
  }

  .act {
    margin-left: auto;
  }
</style>
