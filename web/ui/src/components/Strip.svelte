<script lang="ts">
  import { hex4 } from "../lib/hex";
  import type { Layout } from "../lib/listing";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { describeStretches, EXPLAINED, HOLDS, PART, PARTS, Screens, stretches, TITLES, whatIsWhere } from "../lib/strip";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const id = $props.id();
  let bar: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let pointed: number | null = $state(null);
  /** Where the arrow keys have got to. */
  let chosen = $state(0);

  /** What the colors can stand for. */
  const KEY = HOLDS.filter((holds) => holds !== "nothing");
  let key: HTMLDivElement;
  /** Which of them the Tab key goes to. */
  let keyAt = $state(0);

  function alongKey(event: KeyboardEvent) {
    const last = KEY.length - 1;
    const to: Record<string, number> = { ArrowLeft: Math.max(keyAt - 1, 0), ArrowRight: Math.min(keyAt + 1, last), Home: 0, End: last };
    if (event.ctrlKey || event.metaKey || event.altKey || !(event.key in to)) return;
    event.preventDefault();
    key.querySelectorAll("button")[to[event.key]].focus();
  }

  // New ones for each program.
  const screens = $derived.by(() => {
    machine.names;
    return new Screens();
  });
  const parts = $derived.by(() => {
    machine.steady;
    return whatIsWhere(machine, page.listing as Layout, screens.see(machine.computer));
  });
  /** Where the processor is. */
  const at = $derived.by(() => {
    machine.steady;
    return machine.computer.currentInstruction();
  });
  const list = $derived(stretches(parts));
  const breakpoints = $derived(machine.breakpoints.filter(({ enabled }) => enabled));

  // Again when the system turns light or dark, as the colors come from the page's.
  let theme = $state(0);
  $effect(() => {
    const dark = matchMedia("(prefers-color-scheme: dark)");
    const changed = () => theme++;
    dark.addEventListener("change", changed);
    return () => dark.removeEventListener("change", changed);
  });

  $effect(() => {
    theme;
    const context = canvas.getContext("2d")!;
    const style = getComputedStyle(canvas);
    for (const { holds, start, end } of list) {
      context.fillStyle = style.getPropertyValue(`--holds-${holds}`);
      context.fillRect(start / PART, 0, (end + 1 - start) / PART, 1);
    }
  });

  const percent = (address: number) => `${(address / 0x10000) * 100}%`;

  function addressAt(event: MouseEvent): number {
    const { left, width } = bar.getBoundingClientRect();
    return Math.min(Math.max(Math.floor(((event.clientX - left) / width) * 0x10000), 0), 0xffff);
  }

  function describe(address: number): string {
    const holds = TITLES[HOLDS[parts[Math.floor(address / PART)]]];
    const area = machine.names.whereIs(address, machine.computer.regions());
    // That is where it usually is.
    const where = area === "Screen memory" && holds !== TITLES.screen ? "" : area;
    return `${hex4(address)}: ${holds.toLowerCase()}${where ? `, ${where}` : ""}`;
  }

  /** The arrow keys go from one stretch to the next. */
  function keyDown(event: KeyboardEvent) {
    const at = list.findIndex(({ start, end }) => start <= chosen && chosen <= end);
    const to: Record<string, number> = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: list.length - 1 };
    if (event.ctrlKey || event.metaKey || event.altKey || !(event.key in to)) return;
    event.preventDefault();
    chosen = list[Math.min(Math.max(to[event.key], 0), list.length - 1)].start;
    page.goToCode(chosen);
  }
</script>

<section aria-label="All of memory">
  <!-- Its value is an address. -->
  <div
    class="bar"
    bind:this={bar}
    role="slider"
    tabindex="0"
    aria-label="A place in memory, to show in the code"
    aria-describedby="{id}-about"
    data-explain="debugger/strip"
    data-does="Click to show that place in the code"
    aria-valuemin={0}
    aria-valuemax={0xffff}
    aria-valuenow={chosen}
    aria-valuetext={describe(chosen)}
    onkeydown={keyDown}
    onpointermove={(event) => (pointed = addressAt(event))}
    onpointerleave={() => (pointed = null)}
    onclick={(event) => {
      chosen = addressAt(event);
      page.goToCode(chosen);
    }}
  >
    <canvas bind:this={canvas} width={PARTS} height="1"></canvas>
    {#each breakpoints as { first }, index (index)}<span class="stop" style:left={percent(first)}></span>{/each}
    <span class="now" style:left={percent(at)}></span>
  </div>
  <div class="key" bind:this={key} role="toolbar" tabindex="-1" aria-label="What the colors mean" onkeydown={alongKey}>
    {#each KEY as holds, index (holds)}
      <!-- Panes have some of the same names. -->
      <button
        class="explains"
        aria-label="About {TITLES[holds]}"
        data-explain={EXPLAINED[holds]}
        data-opens
        tabindex={index === keyAt ? 0 : -1}
        onfocus={() => (keyAt = index)}
      ><i style:background="var(--holds-{holds})"></i>{TITLES[holds]}</button>
    {/each}
    <span class="pointed">{pointed === null ? "" : describe(pointed)}</span>
  </div>
  <p class="unseen" id="{id}-about">{describeStretches(list)}</p>
</section>

<style>
  section {
    padding: 0.4375rem 0.75rem 0.25rem;
  }

  .bar {
    position: relative;
    height: 0.875rem;
    cursor: crosshair;
  }

  canvas {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: 3px;
    image-rendering: pixelated;
  }

  .now,
  .stop {
    position: absolute;
    top: -2px;
    bottom: -2px;
    width: 3px;
    margin-left: -1px;
    border-radius: 1px;
    background: var(--text);
    box-shadow: 0 0 0 1px var(--surface);
    pointer-events: none;
  }

  .stop {
    background: var(--stop);
  }

  .key {
    display: flex;
    flex-wrap: wrap;
    gap: 0 0.875rem;
    margin-top: 0.125rem;
    color: var(--muted);
    font-size: 0.75rem;
    line-height: 1rem;
  }

  i {
    display: inline-block;
    width: 0.5rem;
    height: 0.5rem;
    margin-right: 0.25rem;
    border-radius: 2px;
  }

  @media (max-width: 40rem) {
    section {
      padding: 0.625rem 1.125rem;
    }
  }

  .pointed {
    margin-left: auto;
    color: var(--text);
    font-family: var(--mono);
  }
</style>
