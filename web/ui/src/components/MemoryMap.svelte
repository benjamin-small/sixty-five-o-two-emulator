<script lang="ts">
  import { hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const SIZE = 0x10000;
  const KINDS = [
    { kind: "reads", name: "Read", color: "--read" },
    { kind: "writes", name: "Written", color: "--written" },
    { kind: "fetches", name: "Run", color: "--ran" },
  ] as const;

  let canvas: HTMLCanvasElement;
  let [boxWidth, boxHeight] = $state([1, 1]);
  let pointed: number | null = $state(null);

  // One dot a byte, in whichever shape fits the space better.
  const across = $derived(boxWidth > boxHeight * 2 ? 512 : 256);
  const down = $derived(SIZE / across);

  type Rgb = [number, number, number];

  /** A color from app.css as numbers, whatever way it is written there. */
  function color(context: CanvasRenderingContext2D, name: string): Rgb {
    context.fillStyle = getComputedStyle(canvas).getPropertyValue(name);
    const value = parseInt(String(context.fillStyle).slice(1), 16);
    return [value >> 16, (value >> 8) & 0xff, value & 0xff];
  }

  $effect(() => {
    const context = canvas.getContext("2d")!;
    const picture = new ImageData(across, down);
    // Changing its size wipes it, so do that right before it is drawn.
    [canvas.width, canvas.height] = [across, down];
    let bytes: Uint8Array = new Uint8Array(SIZE);
    let read = -1;
    return machine.onPaint((panels) => {
      if (!panels) return;
      const { computer, heat, steady } = machine;
      if (read !== steady) bytes = computer.peekRange(0, SIZE);
      read = steady;
      const empty = color(context, "--sunken");
      const filled = color(context, "--dot");
      const levels = KINDS.map(({ kind }) => heat[kind]);
      const colors = KINDS.map((kind) => color(context, kind.color));
      const dots = picture.data;
      for (let address = 0; address < SIZE; address++) {
        let [red, green, blue] = bytes[address] === 0 ? empty : filled;
        for (let kind = 0; kind < 3; kind++) {
          const level = levels[kind][address];
          if (level === 0) continue;
          red += (colors[kind][0] - red) * level;
          green += (colors[kind][1] - green) * level;
          blue += (colors[kind][2] - blue) * level;
        }
        const dot = address * 4;
        dots[dot] = red;
        dots[dot + 1] = green;
        dots[dot + 2] = blue;
        dots[dot + 3] = 255;
      }
      context.putImageData(picture, 0, 0);
    });
  });

  // Clicks are only accurate to a pixel, which can be another byte. So go to
  // the one that was named as the pointer moved.
  function addressAt(event: PointerEvent | MouseEvent): number {
    const { left, top, width, height } = canvas.getBoundingClientRect();
    const part = (at: number, size: number, count: number) =>
      Math.min(Math.max(Math.floor((at / size) * count), 0), count - 1);
    return part(event.clientY - top, height, down) * across + part(event.clientX - left, width, across);
  }

  const caption = $derived.by(() => {
    if (pointed === null) return "One dot a byte";
    return `${hex4(pointed)}: ${machine.names.whereIs(pointed, machine.computer.regions())}`;
  });
</script>

<section class="panel" aria-label="Memory map">
  <div class="heading">
    <h2 data-explain="debugger/map">All memory</h2>
    <ul>
      {#each KINDS as { name, color } (name)}
        <li data-explain="debugger/colors"><span style:background="var({color})"></span>{name}</li>
      {/each}
    </ul>
    <p>{caption}</p>
  </div>
  <!-- The byte panel's address box does the same for keyboards. -->
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
  <div
    class="map"
    data-explain="debugger/map"
    data-does="Click to show that byte in Memory"
    bind:clientWidth={boxWidth}
    bind:clientHeight={boxHeight}
    role="img"
    aria-label="Which bytes of memory are being run, read and written"
    onpointermove={(event) => (pointed = addressAt(event))}
    onpointerleave={() => (pointed = null)}
    onpointerdown={(event) => (pointed = addressAt(event))}
    onclick={(event) => page.showByte(pointed ?? addressAt(event))}
  >
    <canvas bind:this={canvas}></canvas>
    <span
      class="chosen"
      style:left="{(((page.selected % across) + 0.5) / across) * 100}%"
      style:top="{((Math.floor(page.selected / across) + 0.5) / down) * 100}%"
    ></span>
  </div>
</section>

<style>
  .panel {
    container-type: inline-size;
  }

  /* The caption changes with the pointer, so it must never move the map. */
  .heading {
    flex-wrap: nowrap;
  }

  p {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-align: right;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @container (max-width: 30rem) {
    .heading {
      flex-wrap: wrap;
    }

    p {
      flex: 1 0 100%;
      text-align: left;
    }
  }

  ul {
    display: flex;
    gap: 0.875rem;
    margin: 0 auto 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  li span {
    width: 0.625rem;
    height: 0.625rem;
    border-radius: 3px;
  }

  .map {
    position: relative;
    flex: 1 1 0;
    min-height: 8rem;
    overflow: hidden;
    border-radius: 6px;
    cursor: crosshair;
  }

  canvas {
    position: absolute;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
  }

  .chosen {
    position: absolute;
    width: 0.625rem;
    height: 0.625rem;
    margin: -0.3125rem;
    border: 2px solid var(--text);
    border-radius: 3px;
    pointer-events: none;
  }
</style>
