<script lang="ts">
  import { describe } from "../lib/computers";
  import { type KeyName, keyForCharacter } from "emu6502-wasm";
  import type { Mode } from "../lib/input";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { outlines, spritesOnScreen, type Outline } from "../lib/video";
  import Display from "./Display.svelte";
  import TouchControls from "./TouchControls.svelte";
  import TouchTyping, { type Typist } from "./TouchTyping.svelte";

  interface Props {
    machine: Machine;
    page: Page;
    /** Fill the space given, instead of the window. */
    fit?: boolean;
  }

  let { machine, page, fit = false }: Props = $props();

  let display: Display;
  let beam: HTMLDivElement;
  let typing: TouchTyping | undefined = $state();
  let focused = $state(false);
  /** Where the chosen sprite is. */
  let boxes: Outline[] = $state.raw([]);

  const width = $derived(machine.computer.width);
  const height = $derived(machine.computer.height);

  export function focus() {
    display.focus();
  }

  $effect(() => {
    return machine.onPaint(() => {
      const { computer, atRealSpeed } = machine;
      // At real speed the machine stops partway down the picture, so showing
      // it as it stands would tear. Slowed down, that is the point.
      const picture = atRealSpeed ? computer.wholePicture() : computer.livePicture();
      display.paint(picture, width);

      const at = atRealSpeed ? null : computer.beam();
      beam.hidden = at === null;
      if (at) {
        beam.style.left = `${(at.x / width) * 100}%`;
        beam.style.top = `${(at.y / height) * 100}%`;
      }

      const sprite = machine.is("c64") ? page.sprite : null;
      if (sprite !== null) boxes = outlines(spritesOnScreen(machine), sprite);
      else if (boxes.length > 0) boxes = [];
    });
  });

  function keyDown(event: KeyboardEvent) {
    if (machine.input.keyDown(event, cycles())) event.preventDefault();
  }

  function choose(mode: Mode) {
    machine.setMode(mode);
    focus();
  }

  const cycles = () => machine.computer.cpu.cycles;
  const touchKey = (name: string, ...keys: KeyName[]) => ({
    name,
    push: () => machine.input.pushKeys(keys, cycles()),
    letGo: () => machine.input.letGoKeys(keys, cycles()),
  });
  const typist: Typist = {
    name: "C64",
    hasKey: (character) => keyForCharacter(character) !== undefined,
    type: (text) => machine.input.type(text, cycles()),
    keyDown: (event) => machine.input.keyDown(event, cycles()),
    keyUp: (event) => machine.input.keyUp(event, cycles()),
    leave: () => machine.input.releaseKeys(),
    keys: [touchKey("Run/Stop", "RunStop")],
    arrows: [
      { ...touchKey("Cursor left", "LeftShift", "CursorRight"), turn: 270 },
      { ...touchKey("Cursor up", "LeftShift", "CursorDown"), turn: 0 },
      { ...touchKey("Cursor down", "CursorDown"), turn: 180 },
      { ...touchKey("Cursor right", "CursorRight"), turn: 90 },
    ],
  };

  const CONTROLS: Record<Mode, string> = {
    joystick: "Arrows or WASD move. Space starts a game.",
    keyboard: "Type as you would on a C64. Escape is Run/Stop.",
    controller: "Arrow keys or WASD to move. X is A, Z is B, Enter is Start and Shift is Select.",
  };
</script>

<section class={{ fit, controller: machine.mode === "controller", sound: machine.voices.length > 0 }} aria-label="Screen">
  <Display
    bind:this={display}
    bind:focused
    label="{describe(machine.computer).name} screen: {machine.title}"
    shape={width / height}
    {fit}
    onkeydown={keyDown}
    onkeyup={(event) => machine.input.keyUp(event, cycles())}
    onleave={() => machine.input.releaseKeys()}
    ontouch={() => typing?.show()}
  >
    {#each boxes as { left, top, seen, ...size }, time (time)}
      <div
        class={["outline", { hidden: !seen }]}
        style:left="{(left / width) * 100}%"
        style:top="{(top / height) * 100}%"
        style:width="{(size.width / width) * 100}%"
        style:height="{(size.height / height) * 100}%"
      ></div>
    {/each}
    <div class="beam" bind:this={beam} hidden style:width="{(8 / width) * 100}%" style:height="{100 / height}%"></div>
  </Display>

  {#if machine.mode !== "keyboard"}
    <TouchControls {machine} />
  {:else}
    <TouchTyping bind:this={typing} {typist} onopen={() => display.bringIntoView()} />
  {/if}

  <div class="below">
    <p id="controls">
      {#if machine.program}<span class="goal">{machine.program.description}</span>{/if}
      <!-- Both take their room, so that nothing moves while someone clicks elsewhere. -->
      <span class="keys">
        <span class={{ waiting: !focused }}>{CONTROLS[machine.mode]}</span>
        <span class={{ waiting: focused }}>Click the screen to use the keyboard.</span>
      </span>
    </p>
    {#if machine.is("c64")}
    <fieldset>
      <legend>Keys act as</legend>
      {#each [["joystick", "Joystick"], ["keyboard", "C64 keyboard"]] as const as [mode, name] (mode)}
        <label>
          <input type="radio" name="mode" value={mode} checked={machine.mode === mode} onchange={() => choose(mode)} />
          {name}
        </label>
      {/each}
    </fieldset>
    {/if}
  </div>
</section>

<style>
  section {
    width: min(100%, 65rem);
    /* The header and the controls */
    --above: 9.75rem;
  }

  /* Then the controls take two lines. */
  @media (max-width: 58rem) {
    section {
      --above: 13rem;
    }
  }

  /* With a button for sound, they do sooner. */
  @media (max-width: 68rem) {
    .sound {
      --above: 13rem;
    }
  }

  .fit {
    display: flex;
    flex: 1;
    flex-direction: column;
    width: 100%;
  }

  .fit .below {
    padding: 0.25rem 0.75rem;
    font-size: 0.8125rem;
  }

  .fit .goal {
    display: none;
  }

  /* Where the picture is being drawn, big enough to find. */
  .beam {
    position: absolute;
    background: #fff;
    box-shadow:
      0 0 0 1px #000,
      0 0 0 3px #fff,
      0 0 12px 4px rgb(255 255 255 / 0.6);
  }

  /* Around the chosen sprite: white between black, so that it shows on any color. */
  .outline {
    position: absolute;
    outline: 2px solid #fff;
    outline-offset: 1px;
    box-shadow:
      0 0 0 1px #000,
      0 0 0 4px #000;
    pointer-events: none;
  }

  /* It is under the border or another sprite, or has nothing in it. */
  .outline.hidden {
    outline-style: dashed;
  }

  .below {
    display: flex;
    flex-wrap: wrap;
    align-items: start;
    justify-content: space-between;
    gap: 0.25rem 2rem;
    padding: 0.625rem 0.25rem 0;
    font-size: var(--small);
  }

  .goal {
    display: block;
  }

  .keys {
    display: grid;
    color: var(--muted);
  }

  .keys > span {
    grid-area: 1 / 1;
  }

  .waiting {
    visibility: hidden;
  }

  fieldset {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem 0.875rem;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    float: left;
    padding: 0;
    color: var(--muted);
  }

  label {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    white-space: nowrap;
  }

  input {
    margin: 0;
    accent-color: var(--accent);
  }

  /* A phone on its side: the controls go either side of the screen. */
  @media (any-pointer: coarse) and (max-height: 30rem) and (orientation: landscape) {
    section {
      display: grid;
      grid-template-columns: auto 1fr auto;
      align-items: center;
      gap: 0 1rem;
      width: 100%;
    }

    /* Start and Select go under it. */
    .controller {
      --under: 8.5rem;
    }

    .below {
      grid-column: 1 / -1;
    }
  }

  @media (hover: none) and (pointer: coarse) {
    .keys {
      display: none;
    }
  }
</style>
