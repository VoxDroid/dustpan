<script lang="ts">
  let { onscan }: { onscan: () => void } = $props();
</script>

<div class="start">
  <div class="words">
    <div class="acts">
      <button class="act" onclick={onscan}> Look through my folder </button>
    </div>
  </div>
</div>

<style>
  .start {
    display: grid;
    justify-content: center;
    height: 100%;
    padding: 0 6vw 0 5vw;
  }

  .words {
    align-self: center;
    max-width: 600px;
    padding-bottom: 5vh;
  }

  .acts {
    display: flex;
    gap: 10px;
    margin-top: 30px;
  }
</style>
