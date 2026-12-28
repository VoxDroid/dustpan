<script lang="ts">
  import { onMount } from "svelte";
  import type { Engine } from "./lib/contract";
  import { Survey } from "./lib/survey.svelte";
  import Bare from "./lib/ui/Bare.svelte";
  import Explore from "./lib/ui/Explore.svelte";
  import Keys from "./lib/ui/Keys.svelte";
  import Log from "./lib/ui/Log.svelte";
  import Review from "./lib/ui/Review.svelte";
  import Start from "./lib/ui/Start.svelte";
  import TitleBar from "./lib/ui/TitleBar.svelte";

  let { engine }: { engine: Engine } = $props();

  // svelte-ignore state_referenced_locally
  const survey = new Survey(engine);
  let theme = $state(
    document.documentElement.dataset.theme === "dark" ? ("dark" as const) : ("light" as const),
  );
  let keys = $state(false);
  let log = $state<Log>();

  function setTheme(next: "light" | "dark") {
    theme = next;
    document.documentElement.dataset.theme = next;
  }

  function switchTheme() {
    const next = theme === "dark" ? "light" : "dark";
    localStorage.setItem("theme", next);
    setTheme(next);
  }

  onMount(() => {
    void survey.open();
    if (import.meta.env.DEV) Object.assign(window, { survey });
    const system = matchMedia("(prefers-color-scheme: dark)");
    const follow = () => {
      if (!localStorage.getItem("theme")) setTheme(system.matches ? "dark" : "light");
    };
    system.addEventListener("change", follow);
    return () => system.removeEventListener("change", follow);
  });

  // The list has the keyboard as soon as there is one.
  $effect(() => {
    if (survey.step === "log" && !survey.busy && survey.view === "log") log?.focusList();
  });

  function onkeydown(event: KeyboardEvent) {
    if (keys) return;
    const home = survey.overview?.drives[0]?.root ?? "C:\\";
    if (event.ctrlKey && event.key === "f") log?.findText();
    else if (event.ctrlKey && event.key === "1") survey.view = "log";
    else if (event.ctrlKey && event.key === "2") {
      if (survey.columns.length) survey.view = "drive";
      else void survey.explore(home);
    } else if (event.key === "F5") {
      if (survey.view === "drive") void survey.explore(survey.columns[0]?.path ?? home);
      else if (survey.step === "log" || survey.step === "start") void survey.scan();
    } else if (event.key === "F1") keys = true;
    else if (event.key === "Escape") {
      if (survey.busy) survey.stop();
      else if (survey.step === "review") survey.back();
      else if (survey.step === "result") survey.step = "log";
      else if (survey.filtered) {
        survey.filter = "";
        survey.kinds.clear();
      } else survey.cursor = null;
    } else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} oncontextmenu={(event) => event.preventDefault()} />

<div class="window">
  <TitleBar {survey} {theme} ontheme={switchTheme} onkeys={() => (keys = true)} />
  <div class="body">
    {#if survey.view === "drive"}
      <Explore {survey} {theme} />
    {:else if survey.step === "start"}
      <Start {survey} {theme} />
    {:else if survey.step === "log" && !survey.busy && !survey.finds.length}
      <Bare {survey} {theme} />
    {:else if survey.step === "log"}
      <Log bind:this={log} {survey} {theme} />
    {:else}
      <Review {survey} {theme} />
    {/if}
  </div>
</div>
{#if keys}<Keys onclose={() => (keys = false)} />{/if}

<style>
  .window {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .body {
    flex: 1;
    min-height: 0;
  }
</style>
