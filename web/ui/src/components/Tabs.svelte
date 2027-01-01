<script lang="ts">
  import type { Snippet } from "svelte";
  import { ABOUT, TABS, type PanelName } from "../lib/views";

  interface Props {
    panels: PanelName[];
    /** Draws a panel. */
    panel: Snippet<[PanelName]>;
    open: PanelName;
    onopen: (panel: PanelName) => void;
    /** What the panel says may change at any time. */
    running: boolean;
  }

  let { panels, panel, open, onopen, running }: Props = $props();

  const id = $props.id();
  const buttons: Partial<Record<PanelName, HTMLButtonElement>> = $state({});
  let body: HTMLDivElement;
  /** The most height the open panel has needed, in pixels. */
  let tallest = $state(0);

  // Where the page scrolls, a panel that gives back height can move everything on
  // the screen, and a finger misses. So it keeps the most it had while the program runs.
  $effect(() => {
    void open;
    tallest = 0;
    if (!running) return;
    let width = body.clientWidth;
    const observer = new ResizeObserver(() => {
      if (body.clientWidth === width) tallest = Math.max(tallest, body.offsetHeight);
      else [width, tallest] = [body.clientWidth, 0];
    });
    observer.observe(body);
    return () => observer.disconnect();
  });

  /** The arrow keys go from tab to tab, and Tab goes on to the panel. */
  function keyDown(event: KeyboardEvent) {
    const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1 };
    if (!(event.key in steps)) return;
    event.preventDefault();
    const next = panels.at((panels.indexOf(open) + steps[event.key]) % panels.length)!;
    onopen(next);
    buttons[next]?.focus();
  }
</script>

<div class="tabs" role="tablist" tabindex="-1" onkeydown={keyDown}>
  {#each panels as name (name)}
    <button
      bind:this={buttons[name]}
      id="{id}-{name}"
      data-tab={name}
      data-explain={ABOUT[name]}
      role="tab"
      aria-selected={name === open}
      aria-controls="{id}-panel"
      tabindex={name === open ? 0 : -1}
      onclick={() => onopen(name)}>{TABS[name]}</button>
  {/each}
</div>
<div class="open" bind:this={body} style:--tallest="{tallest}px" id="{id}-panel" role="tabpanel" aria-labelledby="{id}-{open}">
  {@render panel(open)}
</div>

<style>
  .tabs {
    display: flex;
    flex-wrap: wrap;
    padding: 0.5rem 0.5rem 0;
  }

  button {
    min-height: 1.875rem;
    padding: 0 0.4375rem;
    border-color: transparent;
    border-radius: 7px;
    background: none;
    color: var(--muted);
    font-size: var(--small);
    white-space: nowrap;
  }

  button[aria-selected="true"] {
    background: var(--sunken);
    color: var(--text);
    font-weight: 600;
  }

  :global(.window) .tabs {
    flex: none;
    gap: 0;
    /* Its button for arranging is at the end. */
    padding: 0.1875rem calc(0.375rem + var(--corner, 0px)) 0.1875rem 0.375rem;
    border-bottom: 1px solid var(--line);
    background: var(--bar);
    touch-action: none;
    user-select: none;
  }

  :global(.window) button {
    min-height: 1.5rem;
  }

  /* Eight of them fit on one line in most windows. */
  @media (max-width: 88rem) {
    :global(.window) button {
      padding: 0 0.25rem;
    }
  }

  .open {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    /* The box draws a line above everything but its first part. */
    border-top: 0 !important;
  }

  :global(main:not(.wide)) .open {
    min-height: var(--tallest);
  }

  /* The tab already says what the panel is. */
  .open :global(.heading h2) {
    display: none;
  }
</style>
