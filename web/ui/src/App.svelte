<script lang="ts">
  import { onMount } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import About from "./components/About.svelte";
  import Breakpoints from "./components/Breakpoints.svelte";
  import Bus from "./components/Bus.svelte";
  import Calls from "./components/Calls.svelte";
  import Bytes from "./components/Bytes.svelte";
  import Cartridge from "./components/Cartridge.svelte";
  import Chips from "./components/Chips.svelte";
  import Code from "./components/Code.svelte";
  import Console from "./components/Console.svelte";
  import Controls from "./components/Controls.svelte";
  import Explain from "./components/Explain.svelte";
  import Here from "./components/Here.svelte";
  import Keys from "./components/Keys.svelte";
  import Line from "./components/Line.svelte";
  import MemoryMap from "./components/MemoryMap.svelte";
  import MemoryRibbon from "./components/MemoryRibbon.svelte";
  import Next from "./components/Next.svelte";
  import Notices from "./components/Notices.svelte";
  import Picker from "./components/Picker.svelte";
  import Processor from "./components/Processor.svelte";
  import Ran from "./components/Ran.svelte";
  import Registers from "./components/Registers.svelte";
  import Routines from "./components/Routines.svelte";
  import Screen from "./components/Screen.svelte";
  import SoundChip from "./components/SoundChip.svelte";
  import Source from "./components/Source.svelte";
  import Sprites from "./components/Sprites.svelte";
  import Stack from "./components/Stack.svelte";
  import Status from "./components/Status.svelte";
  import Strip from "./components/Strip.svelte";
  import Tabs from "./components/Tabs.svelte";
  import Tiles from "./components/Tiles.svelte";
  import Uses from "./components/Uses.svelte";
  import Variables from "./components/Variables.svelte";
  import type { Machine } from "./lib/machine.svelte";
  import type { Page } from "./lib/page.svelte";
  import { act, commandFor } from "./lib/shortcuts";
  import { cardsOf, isGroup, stacked, VIEWS, type Card, type PanelName, type Part, type ViewId } from "./lib/views";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  let screen: Screen = $state()!;
  const view = $derived(page.layout);
  /** Whether there is room for panes side by side. Otherwise everything stacks. */
  const roomy = new MediaQuery("(min-width: 64rem)");
  const wide = $derived(roomy.current && view.isWindow);
  /** Whether the code and its source fit beside each other. */
  const roomForSource = new MediaQuery("(min-width: 80rem)");
  $effect.pre(() => {
    page.isWide = roomForSource.current;
  });
  /** Whether everything at the top of the window fits in one row. */
  const oneRow = new MediaQuery("(min-width: 92rem)");
  /** Whether the controls fit above the screen, with the screen still in view. */
  const barFits = new MediaQuery("(min-width: 40rem) and (min-height: 30rem)");
  let picker: Picker;
  let about: About;
  let keys: Keys;
  let consoleButton: HTMLButtonElement;
  let consoleOpen = $state(false);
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

  onMount(() => screen.focus());

  function closeConsole() {
    consoleOpen = false;
    consoleButton.focus();
  }

  // The screen and the notices make room for the console.
  $effect(() => {
    document.documentElement.classList.toggle("console-open", consoleOpen);
  });

  // Keep the address in step, so that it can be shared or reloaded.
  $effect(() => {
    if (location.hash !== page.address) history.replaceState(null, "", page.address);
  });

  // Before the machine's screen or the console sees it.
  function keyDown(event: KeyboardEvent) {
    const command = commandFor(event);
    if (!command || document.querySelector("dialog[open]")) return;
    event.preventDefault();
    event.stopPropagation();
    act(machine, command, event.repeat);
  }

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
  onpagehide={() => machine.keepMemory()}
  onhashchange={() => page.open(location.hash)}
  onkeydowncapture={keyDown}
  ondragover={dragOver}
  ondragleave={(event) => {
    if (!event.relatedTarget) dropping = false;
  }}
  ondrop={drop}
/>

<!-- A hidden page isn't refreshed, so nothing else would stop the sound. -->
<svelte:document onvisibilitychange={() => document.hidden && machine.sound.hush()} />

{#snippet panel(name: PanelName)}
  {#if name === "screen"}<Screen bind:this={screen} {machine} {page} fit={wide} />
  {:else if name === "processor"}<Processor {machine} />
  {:else if name === "ribbon"}<MemoryRibbon {machine} />
  {:else if name === "controls"}<Controls {machine} routines={view.isWindow} inBar={wide} onkeys={() => keys.open()} />
  {:else if name === "code"}<Code {machine} {page} />
  {:else if name === "source"}<Source {machine} {page} />
  {:else if name === "here"}<Here {machine} {page} />
  {:else if name === "uses"}<Uses {machine} {page} />
  {:else if name === "breakpoints"}<Breakpoints {machine} {page} />
  {:else if name === "routines"}<Routines {machine} {page} />
  {:else if name === "map"}<MemoryMap {machine} {page} />
  {:else if name === "bytes"}<Bytes {machine} {page} />
  {:else if name === "bus"}<Bus {machine} />
  {:else if name === "stack"}<Stack {machine} {page} />
  {:else if name === "calls"}<Calls {machine} {page} />
  {:else if name === "ran"}<Ran {machine} {page} />
  {:else if name === "strip"}<Strip {machine} {page} />
  {:else if name === "next"}<Next {machine} />
  {:else if name === "registers"}<Registers {machine} />
  {:else if name === "status"}<Status {machine} />
  {:else if name === "variables"}<Variables {machine} {page} />
  {:else if name === "chips"}<Chips {machine} />
  {:else if name === "cartridge" && machine.nes}<Cartridge {machine} {page} />
  {:else if name === "tiles" && machine.nes}<Tiles {machine} {page} />
  {:else if name === "sprites" && machine.is("c64")}<Sprites {machine} {page} />
  {:else if name === "line" && machine.is("c64")}<Line {machine} />
  {:else if name === "sound"}<SoundChip {machine} {page} />
  {/if}
{/snippet}

{#snippet box(card: Card)}
  <div class={["box", { deck: !card.panels.includes("screen"), grows: card.grow }]} style:--grow={card.grow}>
    {#if card.tabs}
      <Tabs panels={card.panels} {panel} open={page.tab(card)} onopen={(name) => page.openTab(card, name)} running={machine.running} />
    {:else}
      {#each card.panels as name (name)}{@render panel(name)}{/each}
    {/if}
  </div>
{/snippet}

<div class={["shell", { window: wide }]}>
<header>
  <h1>6502</h1>
  <button onclick={() => picker.open()} aria-haspopup="dialog">
    <span class="unseen">Choose what runs. Now:</span>
    <span class="title">{machine.title}</span>
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <path d="M3.5 6 8 10.5 12.5 6" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
    </svg>
  </button>
  {#if wide && oneRow.current}{@render bar()}{/if}
  <div class="views" role="group" aria-label="View">
    {#each Object.entries(VIEWS) as [id, { name }] (id)}
      <button aria-pressed={page.view === id} onclick={() => (page.view = id as ViewId)}>{name}</button>
    {/each}
  </div>
  <button
    class="toggle"
    bind:this={consoleButton}
    aria-expanded={consoleOpen}
    onclick={() => (consoleOpen = !consoleOpen)}>Console</button>
  <button class="about" onclick={() => about.open()} aria-haspopup="dialog">About</button>
  {#if wide && !oneRow.current}
    <span class="break"></span>
    {@render bar()}
  {/if}
</header>

{#snippet bar()}
  {#each view.bar.flatMap(({ panels }) => panels) as name (name)}{@render panel(name)}{/each}
{/snippet}

{#snippet area(part: Part)}
  {#if isGroup(part)}
    <div class={["group", part.way]} style:--grow={part.grow}>
      {#each part.parts as inner (cardsOf(inner)[0].panels.join())}{@render area(inner)}{/each}
    </div>
  {:else}
    {@render box(part)}
  {/if}
{/snippet}

<main class={{ wide }}>
  {#if wide}
    {#each view.top as card (card.panels.join())}{@render box(card)}{/each}
    {@render area(view.body)}
    {#each view.foot as card (card.panels.join())}{@render box(card)}{/each}
  {:else}
    {#each stacked(view, barFits.current) as card (card.panels.join())}{@render box(card)}{/each}
  {/if}
</main>
</div>

<Console {machine} open={consoleOpen} onclose={closeConsole} />
<Notices {machine} />
<Explain {machine} />
<Picker bind:this={picker} {machine} onstart={() => screen.focus()} />
<About bind:this={about} />
<Keys bind:this={keys} />

{#if dropping}
  <div class="drop">Drop a .prg or .nes file to run it</div>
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

  .views {
    display: flex;
    gap: 2px;
    margin-left: auto;
    padding: 2px;
    border-radius: calc(var(--button-radius) + 2px);
    background: var(--sunken);
  }

  .views button {
    min-height: 2.25rem;
    border-color: transparent;
    background: none;
  }

  .views button:hover {
    border-color: var(--line);
  }

  .toggle[aria-expanded="true"] {
    background: var(--sunken);
  }

  .views button[aria-pressed="true"] {
    border-color: var(--line);
    background: var(--surface);
    font-weight: 600;
  }

  @media (max-width: 40rem) {
    header {
      flex-wrap: wrap;
      gap: 0.625rem 0.75rem;
      padding: 0.75rem 1rem;
    }

    .about {
      margin-left: auto;
    }

    /* A second line for these two. */
    .views {
      order: 1;
      flex: 1 1 60%;
      margin: 0;
    }

    .toggle {
      order: 2;
    }

    .views button {
      flex: 1;
    }
  }

  main {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 1rem;
    justify-items: center;
    padding: 0 1rem 1.5rem;
  }

  .box {
    width: min(100%, 65rem);
  }

  .deck {
    border: 1px solid var(--line);
    border-radius: var(--panel-radius);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  /* Panes edge to edge in one frame, which fills what the console leaves of the browser's window. */
  .window {
    display: flex;
    flex-direction: column;
    height: calc(100dvh - var(--console) - 1rem);
    min-height: 40rem;
    margin: 0.5rem;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: var(--panel-radius);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  .window header {
    flex-wrap: wrap;
    gap: 0.375rem 0.625rem;
    padding: 0.375rem 0.75rem;
    border-bottom: 1px solid var(--line);
    background: var(--bar);
  }

  .break {
    flex-basis: 100%;
  }

  .window h1 {
    font-size: 1rem;
  }

  .window .title {
    max-width: 14rem;
  }

  .wide {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 0;
    min-height: 0;
    padding: 0;
  }

  .group {
    display: flex;
    flex: var(--grow, 1) 1 0;
    min-width: 0;
    min-height: 0;
  }

  .down {
    flex-direction: column;
  }

  .wide .box {
    display: flex;
    flex: none;
    flex-direction: column;
    width: auto;
    min-width: 0;
    min-height: 0;
    position: relative;
    overflow: hidden;
    border: 0;
    border-radius: 0;
    background: none;
    box-shadow: none;
  }

  /* The picture can shrink, but what is under it can't. */
  .wide .box:has(> :global(.fit)) {
    min-height: min-content;
  }

  .wide .grows {
    flex: var(--grow) 1 0;
  }

  .wide > :global(* + *),
  .wide .down > :global(* + *) {
    border-top: 1px solid var(--line);
  }

  .wide .across > :global(* + *) {
    border-left: 1px solid var(--line);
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
