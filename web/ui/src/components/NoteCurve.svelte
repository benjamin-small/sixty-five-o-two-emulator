<script lang="ts">
  import { drawEnvelope } from "../lib/envelope";
  import type { Machine } from "../lib/machine.svelte";

  let { machine, voice }: { machine: Machine; voice: number } = $props();

  const WIDTH = 100;
  const HEIGHT = 28;
  /** Room for the dot at the edges. */
  const EDGE = 4;

  const curve = $derived.by(() => {
    machine.steady;
    const { registers, voices } = machine.c64.sid;
    // Each voice has seven registers, and the last two are for this.
    return drawEnvelope(registers.subarray(voice * 7 + 5), voices[voice].envelope, WIDTH, HEIGHT);
  });
</script>

<svg viewBox="{-EDGE} {-EDGE} {WIDTH + 2 * EDGE} {HEIGHT + 2 * EDGE}" preserveAspectRatio="none" role="img" aria-label="How its note rises and fades" data-explain="c64/envelope">
  <path d={curve.path} />
  <!-- A line of no length has round ends, which stay round however the picture is stretched. -->
  <path class="now" d="M{curve.x.toFixed(1)} {curve.y.toFixed(1)}h0" />
</svg>

<style>
  svg {
    grid-area: curve;
    width: 100%;
    height: 1.75rem;
    border-radius: 4px;
    background: var(--sunken);
  }

  path {
    fill: none;
    stroke: var(--muted);
    stroke-width: 1.5;
    stroke-linejoin: round;
    vector-effect: non-scaling-stroke;
  }

  .now {
    stroke: var(--written);
    stroke-width: 6;
    stroke-linecap: round;
  }

  @container (min-width: 33rem) {
    svg {
      height: 1.5rem;
    }
  }
</style>
