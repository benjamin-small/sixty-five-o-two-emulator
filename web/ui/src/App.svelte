<script lang="ts">
  import About from "./components/About.svelte";
  import Controls from "./components/Controls.svelte";
  import MemoryRibbon from "./components/MemoryRibbon.svelte";
  import Notices from "./components/Notices.svelte";
  import Picker from "./components/Picker.svelte";
  import Processor from "./components/Processor.svelte";
  import Screen from "./components/Screen.svelte";
  import type { Machine } from "./lib/machine.svelte";

  let { machine }: { machine: Machine } = $props();

  let screen: Screen;
  let picker: Picker;
  let about: About;
  let dropping = $state(false);

  $effect(() => {
    let request = requestAnimationFrame(function refresh(now) {
      machine.refresh(now);
      request = requestAnimationFrame(refresh);
    });
    return () => cancelAnimationFrame(request);
  });

  $effect(() => {
    const lessMotion = matchMedia("(prefers-reduced-motion: reduce)");
    const follow = () => (machine.calm = lessMotion.matches);
    follow();
    lessMotion.addEventListener("change", follow);
    return () => lessMotion.removeEventListener("change", follow);
  });

  $effect(() => screen.focus());

  function dragOver(event: DragEvent) {
    if (!event.dataTransfer?.types.includes("Files")) return;
    event.preventDefault();
    dropping = true;
  }

  async function drop(event: DragEvent) {
    const file = event.dataTransfer?.files[0];
    dropping = false;
    if (!file) return;
    event.preventDefault();
    if (await machine.openFile(file)) {
      picker.close();
      screen.focus();
    }
  }
</script>

<svelte:window
  ondragover={dragOver}
  ondragleave={(event) => {
    if (!event.relatedTarget) dropping = false;
  }}
  ondrop={drop}
/>

<header>
  <h1>6502</h1>
  <button onclick={() => picker.open()} aria-haspopup="dialog">
    <span class="unseen">Choose what runs. Now:</span>
    <span class="title">{machine.title}</span>
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <path d="M3.5 6 8 10.5 12.5 6" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
    </svg>
  </button>
  <button class="about" onclick={() => about.open()} aria-haspopup="dialog">About</button>
</header>

<main>
  <Screen bind:this={screen} {machine} />
  <div class="deck">
    <Processor {machine} />
    <MemoryRibbon {machine} />
    <Controls {machine} />
  </div>
</main>

<Notices {machine} />
<Picker bind:this={picker} {machine} onstart={() => screen.focus()} />
<About bind:this={about} />

{#if dropping}
  <div class="drop">Drop a .prg file to run it</div>
{/if}

<style>
  header {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.75rem 1.25rem;
  }

  h1 {
    font-size: var(--large);
    font-weight: 600;
  }

  .title {
    max-width: 45vw;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .about {
    margin-left: auto;
  }

  main {
    display: grid;
    gap: 1rem;
    justify-items: center;
    padding: 0 1rem 1.5rem;
  }

  .deck {
    width: min(100%, 58rem);
    border: 1px solid var(--line);
    border-radius: var(--panel-radius);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  .deck > :global(* + *) {
    border-top: 1px solid var(--line);
  }

  .drop {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    background: color-mix(in srgb, var(--page) 85%, transparent);
    font-size: var(--large);
    pointer-events: none;
  }
</style>
