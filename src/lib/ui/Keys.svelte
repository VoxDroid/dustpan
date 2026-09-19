<script lang="ts">
  let { onclose }: { onclose: () => void } = $props();
  let box: HTMLDialogElement;

  const KEYS: [string, string][] = [
    ["↑ ↓", "Move through the list"],
    ["Space", "Pick it, or let go of it"],
    ["Enter", "Review what is in the pan"],
    ["Ctrl F", "Find by name or path"],
    ["Ctrl 1, Ctrl 2", "What can go, what fills the drive"],
    ["← →", "Go in and out of folders on the drive"],
    ["F5", "Look again"],
    ["Esc", "Back, or stop"],
  ];

  $effect(() => box.showModal());
</script>

<dialog bind:this={box} {onclose} onclick={(event) => event.target === box && box.close()}>
  <h2>Keys</h2>
  <dl>
    {#each KEYS as [key, text] (key)}
      <dt>{key}</dt>
      <dd>{text}</dd>
    {/each}
  </dl>
  <button class="quiet" onclick={() => box.close()}>Close</button>
</dialog>

<style>
  dialog {
    margin: auto;
    padding: 28px 32px;
    border: 1.5px solid var(--ink);
    background: var(--sheet);
    color: var(--ink);
  }

  dialog::backdrop {
    background: color-mix(in oklab, var(--paper) 72%, transparent);
  }

  h2 {
    font-size: 28px;
    font-weight: 400;
    font-stretch: 76%;
  }

  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 9px 26px;
    margin: 16px 0 24px;
  }

  dt {
    font-weight: 500;
  }

  dd {
    margin: 0;
    color: var(--mid);
  }
</style>
