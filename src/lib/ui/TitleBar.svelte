<script lang="ts">
  import type { Survey } from "../survey.svelte";
  import Mark from "./Mark.svelte";

  interface Props {
    survey: Survey;
    theme: "light" | "dark";
    ontheme: () => void;
  }

  let { survey, theme, ontheme }: Props = $props();

  const home = $derived(survey.overview?.drives[0]?.root ?? "C:\\");
</script>

<header>
  <div class="name"><Mark /> Dustpan</div>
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
  <div class="tools">
    <button onclick={ontheme} aria-label="Switch to {theme === 'dark' ? 'light' : 'dark'}">
      {theme === "dark" ? "Light" : "Dark"}
    </button>
  </div>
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

  .tools {
    display: flex;
    gap: 18px;
    margin-left: auto;
    padding-right: 20px;
  }
</style>
