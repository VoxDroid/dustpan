<script lang="ts">
  import type { Survey } from "../survey.svelte";
  import Mark from "./Mark.svelte";

  interface Props {
    survey: Survey;
    theme: "light" | "dark";
    ontheme: () => void;
    onkeys: () => void;
  }

  let { survey, theme, ontheme, onkeys }: Props = $props();

  const native = "__TAURI_INTERNALS__" in window;
  const frame = async () => (await import("@tauri-apps/api/window")).getCurrentWindow();
  let maximized = $state(false);

  $effect(() => {
    if (!native) return;
    let off: (() => void) | undefined;
    void frame().then(async (w) => {
      maximized = await w.isMaximized();
      off = await w.onResized(async () => (maximized = await w.isMaximized()));
    });
    return () => off?.();
  });

  const home = $derived(survey.overview?.drives[0]?.root ?? "C:\\");
</script>

<header data-tauri-drag-region>
  <div class="name" data-tauri-drag-region><Mark /> Dustpan</div>
  <nav aria-label="Views">
    <button aria-current={survey.view === "log" ? "page" : undefined} onclick={() => (survey.view = "log")}>
      What can go
    </button>
    <button
      aria-current={survey.view === "drive" ? "page" : undefined}
      disabled={survey.busy && survey.view !== "drive"}
      onclick={() => (survey.columns.length ? (survey.view = "drive") : survey.explore(home))}
    >
      What fills the drive
    </button>
  </nav>
  {#if survey.overview?.demo}<div class="demo">Made-up computer, nothing here is real</div>{/if}
  <div class="tools">
    <button onclick={onkeys}>Keys</button>
    <button onclick={ontheme} aria-label="Switch to {theme === 'dark' ? 'light' : 'dark'}">
      {theme === "dark" ? "Light" : "Dark"}
    </button>
  </div>
  {#if native}
    <div class="frame">
      <button tabindex="-1" aria-label="Minimize" onclick={async () => (await frame()).minimize()}>
        <svg viewBox="0 0 12 12"><path d="M1.5 6.5h9" /></svg>
      </button>
      <button
        tabindex="-1"
        aria-label={maximized ? "Restore" : "Maximize"}
        onclick={async () => (await frame()).toggleMaximize()}
      >
        <svg viewBox="0 0 12 12">
          {#if maximized}<path d="M1.5 3.5h7v7h-7zM3.5 3.5v-2h7v7h-2" />{:else}<path
              d="M1.5 1.5h9v9h-9z"
            />{/if}
        </svg>
      </button>
      <button tabindex="-1" class="close" aria-label="Close" onclick={async () => (await frame()).close()}>
        <svg viewBox="0 0 12 12"><path d="M1.5 1.5l9 9M10.5 1.5l-9 9" /></svg>
      </button>
    </div>
  {/if}
</header>

<style>
  header {
    display: flex;
    align-items: stretch;
    height: 46px;
    padding-left: 20px;
    border-bottom: 1px solid var(--line);
  }

  .name {
    display: flex;
    align-items: center;
    gap: 9px;
    margin-right: 30px;
    font-size: 18px;
    font-weight: 600;
    font-stretch: var(--condensed);
  }

  nav {
    display: flex;
    gap: 24px;
  }

  nav button,
  .tools button {
    color: var(--mid);
    font-stretch: 86%;
  }

  nav button {
    position: relative;
    padding-top: 1px;
  }

  nav button:hover:not(:disabled),
  .tools button:hover,
  nav button[aria-current] {
    color: var(--ink);
  }

  nav button[aria-current]::after {
    content: "";
    position: absolute;
    inset: auto 0 -1px;
    height: 3px;
    background: var(--ink);
  }

  nav button:disabled {
    opacity: 0.5;
  }

  .demo {
    align-self: center;
    margin-left: 30px;
    color: var(--tape-text);
    font-size: 13.5px;
    font-stretch: 84%;
  }

  .tools {
    display: flex;
    gap: 18px;
    margin-left: auto;
    padding-right: 20px;
  }

  .frame {
    display: flex;
  }

  .frame button {
    display: grid;
    place-items: center;
    width: 46px;
  }

  .frame button:hover {
    background: var(--faint);
  }

  .frame .close:hover {
    background: #c42b1c;
    color: #fff;
  }

  svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1;
  }
</style>
