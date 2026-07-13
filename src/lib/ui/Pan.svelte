<script lang="ts">
  import { size, things } from "../format";
  import { type Survey } from "../survey.svelte";

  let { survey }: { survey: Survey } = $props();
  const parts = $derived(survey.picks.reduce((sum, f) => sum + f.parts, 0));
</script>

<div class="pan">
  <p aria-live="polite"><b>{size(survey.pickedSize)}</b> {things(parts)} in the pan</p>
  <button class="link" onclick={() => survey.picked.clear()}>Empty the pan</button>
  <button class="act" onclick={() => survey.startReview()}>Review before it goes</button>
</div>

<style>
  .pan {
    display: flex;
    align-items: center;
    gap: 18px;
    height: 68px;
    padding: 0 22px 0 26px;
    background: var(--ink);
    color: var(--paper);
  }

  b {
    margin-right: 8px;
    font-size: 24px;
    font-weight: 400;
    font-stretch: 77%;
  }

  p,
  button {
    font-stretch: 85%;
    white-space: nowrap;
  }

  .link {
    text-decoration-color: color-mix(in oklab, var(--paper) 40%, transparent);
  }

  .act {
    margin-left: auto;
  }

  .pan :focus-visible {
    outline-color: var(--paper);
  }
</style>
