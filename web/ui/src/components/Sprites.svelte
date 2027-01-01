<script lang="ts">
  import { palette, type SpriteShown } from "emu6502-wasm";
  import type { Attachment } from "svelte/attachments";
  import { bankOf, COLORS } from "../lib/chips";
  import { hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { bestOf, describeShowing, hiddenBy, isInCharacterRom, isInSight, paintSprite, SPRITE, spritesOnScreen, summarize } from "../lib/video";
  import Named from "./Named.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const RGB = palette("c64");
  const colors = RGB.map((parts) => `rgb(${parts.join(" ")})`);
  const NUMBERS = [0, 1, 2, 3, 4, 5, 6, 7];

  /** Registers with a bit for each sprite, and what a 1 means. */
  const SWITCHES = [
    { register: 0x15, name: "On", about: "c64/d015" },
    { register: 0x1d, name: "Twice as wide", about: "c64/d01d" },
    { register: 0x17, name: "Twice as tall", about: "c64/d017" },
    { register: 0x1c, name: "Three colors", about: "c64/d01c" },
    { register: 0x1b, name: "Behind the picture", about: "c64/d01b" },
  ];
  const HIGH_PLACES = 0x10;
  const BACKGROUND = 0x21;
  const OWN_COLORS = 0x27;

  const now = $derived.by(() => {
    machine.steady;
    const { vic, cia2 } = machine.c64;
    const shown = spritesOnScreen(machine);
    const pointers = bankOf(cia2) + (vic.registers[0x18] >> 4) * 0x0400 + 0x03f8;
    return { vic, registers: vic.registers, shown, pointers, summary: summarize(vic, shown) };
  });
  const chosen = $derived(page.sprite);
  const isOn = (register: number, sprite: number) => (now.registers[register] & (1 << sprite)) !== 0;
  const showings = (sprite: number) => now.shown.filter(({ number }) => number === sprite);
  const place = $derived(
    chosen === null ? 0 : now.registers[chosen * 2] | (isOn(HIGH_PLACES, chosen) ? 0x100 : 0),
  );

  /** Something for each of the eight: its shape, and what to write under that and to call it. */
  const sprites = $derived(
    NUMBERS.map((sprite) => {
      const times = showings(sprite).filter(isInSight).length;
      const state = times > 0 ? "on" : isOn(0x15, sprite) ? "out of sight" : "off";
      return {
        sprite,
        best: bestOf(now.vic, now.shown, sprite),
        // Each is as short as "off". A second line would move all that is below, under someone's pointer.
        note: state === "off" ? "off" : times === 1 ? "" : `×${times}`,
        name: `Sprite ${sprite}, ${state}${times > 1 ? `, seen ${times} times` : ""}`,
      };
    }),
  );

  /** The chip sees all of the RAM, but Memory shows what the processor sees. */
  const hidden = (address: number) => `RAM hidden from the processor by the ${hiddenBy(machine.c64, address)}`;

  /** Draw a sprite's shape in its own colors, over the color of the background. */
  const draw = (shown: SpriteShown | undefined): Attachment<HTMLCanvasElement> => (canvas) => {
    const context = canvas.getContext("2d")!;
    context.clearRect(0, 0, SPRITE.width, SPRITE.height);
    if (!shown) return;
    const picture = new ImageData(SPRITE.width, SPRITE.height);
    paintSprite(shown).forEach((color, dot) => {
      if (color !== null) picture.data.set([...RGB[color], 255], dot * 4);
    });
    context.putImageData(picture, 0, 0);
  };

  function turn(register: number, sprite: number, on: boolean) {
    machine.setVideoRegister(register, on ? 0xff : 0, 1 << sprite);
  }

  /** Take a place as soon as it is one. Until then, what someone typed can stay. */
  function move(event: Event, most: number, set: (value: number) => void) {
    const { valueAsNumber: value } = event.currentTarget as HTMLInputElement;
    if (Number.isInteger(value) && value >= 0 && value <= most) set(value);
  }

  function moveAcross(sprite: number, x: number) {
    machine.setVideoRegister(sprite * 2, x & 0xff);
    turn(HIGH_PLACES, sprite, x > 0xff);
  }

  /** Put back what the chip has, if what was typed can't be used. */
  const restore = (value: number) => (event: Event) => {
    (event.currentTarget as HTMLInputElement).value = `${value}`;
  };
</script>

<section class="panel" aria-label="Sprites">
  <div class="heading">
    <h2 data-explain="debugger/sprites">Sprites</h2>
    <p>{now.summary}</p>
  </div>
  <div class="sides">
    <div class="sprites" role="group" aria-label="All eight" style:--paper={colors[now.registers[BACKGROUND] & 0x0f]}>
      {#each sprites as { sprite, note, name, best } (sprite)}
        <button
          class={{ off: note === "off" }}
          aria-pressed={sprite === chosen}
          aria-label={name}
          onclick={() => (page.sprite = sprite === chosen ? null : sprite)}
        >
          <canvas {@attach draw(best)} width={SPRITE.width} height={SPRITE.height}></canvas>
          <span><b>{sprite}</b> {note}</span>
        </button>
      {/each}
    </div>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div class="scrolls" role="group" aria-label="The chosen sprite" tabindex="0">
      {#if chosen === null}
        <p class="hint">
          A <Named name="sprite" about={{ id: "c64/sprite" }} /> is a small picture that the video chip moves over the screen by itself. It has eight.
          Choose one to outline it on the screen.
        </p>
      {:else}
        {#each showings(chosen) as shown, time (time)}
          <h3>
            {showings(chosen).length > 1 ? `Sprite ${chosen}, time ${time + 1} of ${showings(chosen).length}` : `Sprite ${chosen}`}
          </h3>
          <dl>
            {#each describeShowing(shown) as { name, about, text, color } (name)}
              <dt><Named {name} {about} /></dt>
              <dd>
                {#if color !== undefined}<span class="swatch" style:background={colors[color]}></span>{/if}
                {text}
              </dd>
            {/each}
            <dt>Shape</dt>
            <dd>
              {#if isInCharacterRom(shown.address)}From {hex4(shown.address)} in the ROM of character shapes
              {:else if hiddenBy(machine.c64, shown.address)}From {hex4(shown.address)}, in {hidden(shown.address)}
              {:else}From <button class="link" onclick={() => page.showByte(shown.address)}>Memory at {hex4(shown.address)}</button>
              {/if}
            </dd>
          </dl>
        {:else}
          <h3>Sprite {chosen}</h3>
          <p>{isOn(0x15, chosen) ? "It is on, but its line didn't come up in this picture." : "It isn't in this picture."}</p>
        {/each}
        <h3>What the program has set now</h3>
        <div class="settings">
          <label data-explain="c64/d000" data-at={0xd000 + chosen * 2}>x <input class="small" type="number" min="0" max="511" value={place}
            oninput={(event) => move(event, 511, (x) => moveAcross(chosen, x))} onblur={restore(place)} /></label>
          <label data-explain="c64/d001" data-at={0xd001 + chosen * 2}>y <input class="small" type="number" min="0" max="255" value={now.registers[chosen * 2 + 1]}
            oninput={(event) => move(event, 255, (y) => machine.setVideoRegister(chosen * 2 + 1, y))}
            onblur={restore(now.registers[chosen * 2 + 1])} /></label>
          <label data-explain="c64/d027" data-at={0xd000 + OWN_COLORS + chosen}>Color
            <select class="small" aria-label="Color" value={now.registers[OWN_COLORS + chosen] & 0x0f}
              onchange={(event) => machine.setVideoRegister(OWN_COLORS + chosen, Number(event.currentTarget.value))}>
              {#each COLORS as name, color (color)}<option value={color}>{name}</option>{/each}
            </select>
          </label>
          {#each SWITCHES as { register, name, about } (register)}
            <label data-explain={about}><input type="checkbox" checked={isOn(register, chosen)} onchange={(event) => turn(register, chosen, event.currentTarget.checked)} /> {name}</label>
          {/each}
        </div>
        <p class="hint">
          Where its shape is comes from the byte at
          {#if hiddenBy(machine.c64, now.pointers + chosen)}{hex4(now.pointers + chosen)}, in {hidden(now.pointers + chosen)}{:else}<button
            class="link" onclick={() => page.showByte(now.pointers + chosen)}>{hex4(now.pointers + chosen)}</button>{/if},
          its “<Named name="pointer" about={{ id: "c64/sprite-pointer" }} />”. A change here pauses, and shows once the picture is drawn again: press Frame.
          The program may then set its own again.
        </p>
      {/if}
    </div>
  </div>
</section>

<style>
  .sides {
    display: grid;
    flex: 1 1 auto;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    gap: 0.5rem 1rem;
  }

  /* It is as high as the page has room for, and what doesn't fit scrolls. */
  :global(.wide) .sides {
    flex-basis: 0;
    min-height: 8.75rem;
  }

  .panel {
    container-type: inline-size;
  }

  .sprites {
    display: grid;
    grid-template-columns: repeat(4, 3.75rem);
    align-content: start;
    gap: 0.25rem;
  }

  .sprites button {
    flex-direction: column;
    gap: 0;
    padding: 0.1875rem;
    border-width: 2px;
    font-size: 0.75rem;
    line-height: 1.25;
  }

  .sprites button[aria-pressed="true"] {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }

  .off span {
    color: var(--muted);
  }

  canvas {
    width: 100%;
    max-width: 2.75rem;
    border-radius: 4px;
    background: var(--paper);
    image-rendering: pixelated;
  }

  .off canvas {
    background: var(--sunken);
  }

  @container (max-width: 34rem) {
    .sides {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto minmax(0, 1fr);
    }

    .sprites {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }

  /* In a narrow column, one row leaves room for the rest. */
  @container (max-width: 34rem) {
    :global(.wide) .sides {
      min-height: 6.75rem;
    }

    :global(.wide) .sprites {
      grid-template-columns: repeat(8, minmax(0, 1fr));
      gap: 0.125rem;
    }

    :global(.wide) .sprites button {
      padding: 0.0625rem;
    }
  }

  h3 {
    margin: 0;
    font-size: inherit;
    font-weight: 600;
  }

  dl {
    display: grid;
    grid-template-columns: 4.5rem 1fr;
    gap: 0 0.75rem;
    margin-bottom: 0.625rem;
  }

  dt,
  .hint {
    color: var(--muted);
  }

  dd {
    font-variant-numeric: tabular-nums;
  }

  .swatch {
    display: inline-block;
    width: 0.875rem;
    height: 0.875rem;
    margin-right: 0.25rem;
    border: 1px solid var(--line);
    border-radius: 3px;
    vertical-align: -0.125rem;
  }

  .settings {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.375rem 1rem;
    margin: 0.375rem 0;
  }

  .settings label {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    white-space: nowrap;
  }

  .settings input[type="number"] {
    width: 4.5rem;
  }

  .settings input[type="checkbox"] {
    margin: 0;
    accent-color: var(--accent);
  }

  .link {
    display: inline;
    min-height: 0;
    padding: 0;
    border: 0;
    background: none;
    font-size: inherit;
    text-decoration: underline;
    text-decoration-color: var(--line);
    text-underline-offset: 0.2em;
  }
</style>
