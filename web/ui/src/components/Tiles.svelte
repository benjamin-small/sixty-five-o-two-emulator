<script lang="ts">
  import { palette } from "emu6502-wasm";
  import { dotsOf, findUses, SHAPE, shapesIn, sizeInWords, UNUSED, viewsOf } from "../lib/cartridge";
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import Named from "./Named.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const ACROSS = 16;
  /** The video chip has two sets of shapes, which go side by side. */
  const SET = 0x1000;
  const COLORS = palette("nes");
  /** How much of its color a shape keeps while it isn't on the screen. */
  const FAINT = 0.3;

  const nes = $derived(machine.nes!);
  let canvas: HTMLCanvasElement;
  let pointed: number | null = $state(null);

  /** Whose shapes to show, where sprites have others than the background. */
  let ofSprites = $state(false);
  const views = $derived.by(() => {
    machine.steady;
    return viewsOf(nes).slice(1);
  });
  const areApart = $derived(views.length > 1);

  /** The bank someone chose. Without one, whatever is in view. */
  const bank = $derived(page.shapes);
  const size = $derived(bank?.size ?? 2 * SET);
  const sets = $derived(Math.ceil(size / SET));
  const width = $derived(sets * ACROSS * 8);
  const height = $derived((Math.min(size, SET) / SHAPE / ACROSS) * 8);

  function read(): Uint8Array {
    return bank ? nes.peekChip(bank.chip, bank.offset, bank.size) : shapesIn(nes, views[areApart && !ofSprites ? 1 : 0].windows);
  }

  $effect(() => {
    machine.steady;
    const shapes = read();
    // Shapes in a bank that isn't in view have no colors yet.
    const uses = bank ? null : findUses(nes, !areApart ? "both" : ofSprites ? "sprites" : "background");
    const chosen = nes.peekPictureRange(0x3f00, 0x20);
    const picture = new ImageData(width, height);
    const paper = getComputedStyle(canvas).backgroundColor.match(/[\d.]+/g)?.map(Number) ?? [0, 0, 0];
    for (let shape = 0; shape * SHAPE < shapes.length; shape++) {
      const use = uses ? uses[shape] : 0;
      const strength = use === UNUSED ? FAINT : 1;
      const set = use === UNUSED ? 0 : use;
      const [left, top] = placeOf(shape);
      dotsOf(shapes, shape * SHAPE).forEach((color, dot) => {
        // Color 0 is the backdrop, whichever set it is.
        const rgb = COLORS[chosen[color === 0 ? 0 : set * 4 + color] & 0x3f];
        const at = ((top + (dot >> 3)) * width + left + (dot & 7)) * 4;
        for (let part = 0; part < 3; part++) picture.data[at + part] = paper[part] + (rgb[part] - paper[part]) * strength;
        picture.data[at + 3] = 255;
      });
    }
    canvas.width = width;
    canvas.height = height;
    canvas.getContext("2d")!.putImageData(picture, 0, 0);
  });

  /** Where a shape goes, in dots. */
  function placeOf(shape: number): [number, number] {
    const [set, within] = [Math.floor(shape / 256), shape % 256];
    return [(set * ACROSS + (within % ACROSS)) * 8, Math.floor(within / ACROSS) * 8];
  }

  function point(event: PointerEvent) {
    const box = canvas.getBoundingClientRect();
    const part = (at: number, size: number, count: number) =>
      Math.min(Math.max(Math.floor((at / size) * count), 0), count - 1);
    const column = part(event.clientX - box.left, box.width, width / 8);
    const row = part(event.clientY - box.top, box.height, height / 8);
    pointed = Math.floor(column / ACROSS) * 256 + row * ACROSS + (column % ACROSS);
  }

  /** Which set of shapes the background is made of, and which the sprites. */
  const uses = $derived.by(() => {
    machine.steady;
    const { control } = nes.ppu;
    const set = (bit: number) => hex4(control & bit ? SET : 0);
    // A tall sprite chooses by itself.
    return { background: set(0x10), sprites: control & 0x20 ? "both" : set(0x08) };
  });

  const caption = $derived.by(() => {
    if (pointed !== null) {
      const place = `Shape ${hex2(pointed % 256)}`;
      return bank ? `${place} of bank ${bank.offset / bank.size}` : `${place}, at ${hex4(pointed * SHAPE)}`;
    }
    return bank ? `Bank ${bank.offset / bank.size}, ${sizeInWords(bank.size)}` : "Faint ones aren't on the screen";
  });
</script>

<section class="panel" aria-label="Tiles">
  <div class="heading">
    <h2 data-explain="debugger/tiles">Tiles</h2>
    <p><button class="explains" data-explain="nes/shapes" data-opens>{caption}</button></p>
    {#if bank}<button class="small" onclick={() => (page.shapes = null)}>Show what is in view</button>{/if}
  </div>
  <div class="space">
    <canvas
      bind:this={canvas}
      style:--shape={width / height}
      aria-label="The shapes the video chip {bank ? 'has in that bank' : 'can see'}"
      onpointermove={point}
      onpointerdown={point}
      onpointerleave={() => (pointed = null)}
    ></canvas>
  </div>
  {#if !bank && areApart}
    <p class="uses">
      <button class="small" data-explain="mmc5/background-shapes" aria-pressed={!ofSprites} onclick={() => (ofSprites = false)}>Background</button>
      <button class="small" data-explain="mmc5/sprite-shapes" aria-pressed={ofSprites} onclick={() => (ofSprites = true)}>Sprites</button>
      Each has its own here
    </p>
  {/if}
  {#if !bank}
    <p class="uses">
      <Named name="Background" about={{ id: "nes/background" }} /> from <Named name={uses.background} about={{ id: "nes/2000" }} />,
      <Named name="sprites" about={{ id: "nes/sprite" }} /> from <Named name={uses.sprites} about={{ id: "nes/2000" }} />,
      in the <Named name="colors" about={{ id: "nes/colors" }} /> they have now
    </p>
  {/if}
</section>

<style>
  .heading {
    align-items: center;
  }

  .heading p {
    min-height: 1.875rem;
    line-height: 1.875rem;
  }

  .space {
    display: grid;
    flex: 1 1 0;
    min-height: 9rem;
    place-items: start center;
    container-type: size;
  }

  .uses {
    margin-top: 0.375rem;
    font-size: var(--small);
    color: var(--muted);
  }

  canvas {
    width: min(100cqw, 100cqh * var(--shape));
    border-radius: 6px;
    background: var(--sunken);
    image-rendering: pixelated;
    cursor: crosshair;
  }
</style>
