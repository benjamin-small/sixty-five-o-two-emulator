<script lang="ts">
  import type { Machine } from "../lib/machine.svelte";
  import { describeFilter, outlineFilter, PITCHES } from "../lib/sid";
  import Named from "./Named.svelte";

  let { machine }: { machine: Machine } = $props();

  const WIDTH = 120;
  const HEIGHT = 28;

  const now = $derived.by(() => {
    machine.steady;
    const { c64 } = machine;
    return { ...describeFilter(c64), path: outlineFilter(c64, WIDTH, HEIGHT) };
  });
  const pitch = (hertz: number) => `${hertz.toLocaleString("en-US")} Hz`;
</script>

<div class={["filter", { unused: !now.isUsed }]} role="group" aria-label="Filter">
  <h3><Named name="Filter" about={{ id: "c64/filter" }} /></h3>
  <svg viewBox="0 0 {WIDTH} {HEIGHT}" preserveAspectRatio="none" role="img" aria-label="How much of each pitch gets through, from {pitch(PITCHES[0])} to {pitch(PITCHES[1])}">
    <path class="under" d="{now.path}V{HEIGHT}H0Z" />
    <path d={now.path} />
  </svg>
  <p class="ends"><span>{pitch(PITCHES[0])}</span> <span>{pitch(PITCHES[1])}</span></p>
  <p class="words">{now.words}</p>
</div>

<style>
  .filter {
    display: grid;
    grid-template: "name ends" "curve curve" "words words" / auto 1fr;
    align-items: center;
    gap: 0.125rem 0.625rem;
    margin-bottom: 0.625rem;
  }

  h3 {
    grid-area: name;
    margin: 0;
    font-size: inherit;
    font-weight: 600;
  }

  svg {
    grid-area: curve;
    width: 100%;
    height: 1.75rem;
    border-radius: 4px;
    background: var(--sunken);
  }

  path {
    fill: none;
    stroke: var(--read);
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }

  .under {
    fill: var(--read);
    fill-opacity: 0.15;
    stroke: none;
  }

  .unused path {
    stroke: var(--muted);
    stroke-dasharray: 3 3;
  }

  .unused .under {
    fill: none;
    stroke: none;
  }

  .ends {
    display: flex;
    grid-area: ends;
    justify-content: flex-end;
    color: var(--muted);
    font-size: 0.8125rem;
  }

  .ends span:first-child::after {
    content: " to\00a0";
  }

  .words {
    grid-area: words;
    /* Room for as many lines as it nearly always needs, so that what is below stays put. */
    min-height: calc(3 * 1.35em);
    line-height: 1.35;
  }

  .unused .words {
    color: var(--muted);
  }

  @container (max-width: 32.99rem) {
    .words {
      min-height: calc(4 * 1.35em);
    }

    :global(.wide .brief) .filter {
      grid-template: "name curve ends" / 3.75rem 1fr auto;
      margin-bottom: 0.25rem;
    }

    :global(.wide .brief) .filter .words {
      display: none;
    }
  }

  @container (min-width: 33rem) {
    .filter {
      grid-template: "name curve ends" ". words words" / 4.5rem 1fr auto;
      margin-bottom: 0.25rem;
    }

    svg {
      height: 1.5rem;
    }
  }
</style>
