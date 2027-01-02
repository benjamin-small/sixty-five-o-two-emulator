<!-- The map of a computer with too much memory for a dot a byte: what each part of it is for. -->
<script lang="ts">
  import type { Page } from "../lib/page.svelte";
  import type { PcMachine } from "../lib/pc.svelte";

  let { machine, page }: { machine: PcMachine; page: Page } = $props();

  const areas = $derived.by(() => {
    machine.steady;
    return machine.panels.map(page.selected);
  });
</script>

<section class="panel" aria-label="Memory map">
  <div class="heading">
    <h2 data-explain="debugger/map">All memory</h2>
    <p>Click a part to see its first bytes</p>
  </div>
  <ol class="scrolls">
    {#each areas as { name, start, from, size, share, isHere, isChosen } (start)}
      <li>
        <button aria-current={isChosen || undefined} onclick={() => page.showByte(start)}>
          <span class="from">{from}</span>
          <span class="name">{name}{#if isHere}<span class="here">running here</span>{/if}</span>
          <span class="size">{size}</span>
          <span class="bar">{#if share > 0}<span style:width="{share * 100}%"></span>{/if}</span>
        </button>
      </li>
    {/each}
  </ol>
</section>

<style>
  .panel {
    container-type: inline-size;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    display: grid;
    grid-template-columns: 10ch minmax(0, 1fr) 8ch minmax(2.5rem, 20%);
    justify-items: start;
    gap: 0.75rem;
    width: 100%;
    min-height: 0;
    height: var(--row);
    padding: 0;
    border: 0;
    border-radius: 5px;
    background: none;
    font-size: var(--small);
    text-align: left;
    white-space: nowrap;
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  button[aria-current] .name {
    font-weight: 600;
  }

  .from,
  .size {
    color: var(--muted);
  }

  .from {
    font-family: var(--mono);
  }

  .name {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .here {
    margin-left: 0.5rem;
    color: var(--accent);
    font-weight: 600;
  }

  .size {
    justify-self: end;
    font-variant-numeric: tabular-nums;
  }

  .bar {
    width: 100%;
    height: 0.5rem;
    border-radius: 2px;
    background: var(--sunken);
  }

  /* However small, there is something to see. */
  .bar > span {
    display: block;
    min-width: 2px;
    height: 100%;
    border-radius: 2px;
    background: var(--read);
  }

  @container (max-width: 26rem) {
    button {
      grid-template-columns: 10ch minmax(0, 1fr) 8ch;
    }

    .bar {
      display: none;
    }
  }

  @media (any-pointer: coarse) {
    button {
      height: 2rem;
    }
  }
</style>
