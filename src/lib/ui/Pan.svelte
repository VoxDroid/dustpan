<script lang="ts">
  import { size, things } from "../format";
  import { rockOf } from "../kinds";
  import Swatch from "../strata/Swatch.svelte";
  import { keyOf, type Survey } from "../survey.svelte";

  let { survey, theme }: { survey: Survey; theme: string } = $props();
  let room = $state(900);
  const wide = $derived(Math.max(90, Math.min(272, room - 610)));
  const pieces = $derived(survey.picks.map((f) => ({ key: keyOf(f), rock: rockOf(f.rule), size: f.size })));
  const parts = $derived(survey.picks.reduce((sum, f) => sum + f.parts, 0));
</script>

<div class="pan" bind:clientWidth={room}>
  <!-- The pan itself: what is picked has already slid into it. -->
  <div class="scoop"><Swatch {pieces} width={wide} height={40} {theme} framed={false} /></div>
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

  .scoop {
    padding: 0 2px 2px;
    background: var(--paper);
    clip-path: polygon(0 0, 100% 0, calc(100% - 13px) 100%, 13px 100%);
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
