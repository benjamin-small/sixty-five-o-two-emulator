<script lang="ts">
  import { BLOCKS, type Glow } from "../lib/glow";
  import { hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";

  let { machine }: { machine: Machine } = $props();

  const LANES = [
    { kind: "fetches", name: "Run", color: "--ran" },
    { kind: "reads", name: "Read", color: "--read" },
    { kind: "writes", name: "Written", color: "--written" },
  ] as const satisfies { kind: keyof Glow; name: string; color: string }[];

  let lanes: HTMLDivElement;
  const canvases: HTMLCanvasElement[] = $state([]);
  let pointed: number | null = $state(null);

  $effect(() => {
    const contexts = canvases.map((canvas) => canvas.getContext("2d")!);
    return machine.onPaint((panels) => {
      if (!panels) return;
      LANES.forEach(({ kind }, lane) => {
        const context = contexts[lane];
        context.clearRect(0, 0, BLOCKS, 1);
        // The canvas's text color follows the theme.
        context.fillStyle = getComputedStyle(context.canvas).color;
        machine.glow[kind].forEach((level, block) => {
          if (level < 0.02) return;
          context.globalAlpha = level;
          context.fillRect(block, 0, 1, 1);
        });
        context.globalAlpha = 1;
      });
    });
  });

  function point(event: PointerEvent) {
    const { left, width } = lanes.getBoundingClientRect();
    const place = Math.min(Math.max((event.clientX - left) / width, 0), 0.99999);
    pointed = Math.floor(place * 0x10000);
  }

  const caption = $derived.by(() => {
    if (pointed === null) return "";
    const address = pointed;
    const area = machine.computer.regions().find(({ start, end }) => start <= address && address <= end);
    return `${hex4(address)}: ${area?.name ?? ""}`;
  });
</script>

<section aria-label="Memory">
  <div class="top">
    <h2 data-explain="debugger/colors">Memory in use</h2>
    <p>{caption || "All 64K, from address 0000 to FFFF"}</p>
  </div>
  <div class="ribbon">
    <div class="names">
      {#each LANES as { name, color } (name)}<span style:color="var({color})">{name}</span>{/each}
    </div>
    <div
      class="lanes"
      bind:this={lanes}
      role="img"
      aria-label="Which parts of memory are being run, read and written"
      onpointermove={point}
      onpointerdown={point}
      onpointerleave={() => (pointed = null)}
    >
      {#each LANES as { name, color }, lane (name)}
        <canvas bind:this={canvases[lane]} width={BLOCKS} height="1" style:color="var({color})"></canvas>
      {/each}
    </div>
  </div>
</section>

<style>
  section {
    padding: 0.625rem 1.125rem 0.75rem;
  }

  .top {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 1rem;
    margin-bottom: 0.375rem;
    font-size: var(--small);
  }

  h2 {
    font-size: inherit;
    line-height: inherit;
  }

  p {
    color: var(--muted);
  }

  .ribbon {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.75rem;
  }

  /* The same rows in both, so that each name sits beside its lane. */
  .names,
  .lanes {
    display: grid;
    grid-auto-rows: 1rem;
    align-items: center;
  }

  .names {
    font-size: 0.8125rem;
    font-weight: 600;
    line-height: 1rem;
  }

  .lanes {
    cursor: crosshair;
  }

  canvas {
    display: block;
    width: 100%;
    height: 0.75rem;
    border-radius: 3px;
    background: var(--sunken);
    image-rendering: pixelated;
  }
</style>
