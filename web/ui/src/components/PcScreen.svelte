<script lang="ts">
  import type { KeyName } from "emu6502-wasm-pc";
  import { DOS_PROGRAMS } from "../lib/dos-programs";
  import type { PcMachine } from "../lib/pc.svelte";
  import Display from "./Display.svelte";
  import PcTouch from "./PcTouch.svelte";
  import TouchTyping, { type Typist } from "./TouchTyping.svelte";

  /** `machine` stays the same for as long as this is there. */
  let { machine, fit = false }: { machine: PcMachine; /** Whether it is as large as its pane allows. */ fit?: boolean } = $props();

  /** Every screen of the time was this wide for its height, however many dots a picture had. */
  const SHAPE = 4 / 3;

  let display: Display;
  let typing: TouchTyping | undefined = $state();
  let focused = $state(false);

  const listed = $derived(DOS_PROGRAMS.find(({ id }) => id === machine.id));
  /** What fingers get: keys for a game, or the device's own keyboard. */
  // svelte-ignore state_referenced_locally
  let touches: "keys" | "typing" = $state(machine.id === null || machine.id === "keepers-light" ? "keys" : "typing");

  const CONTROLS: Record<string, string> = {
    "keepers-light": "Left and right turn the lamp. Up makes the beam long and narrow, and down makes it wide.",
  };

  export function focus() {
    display.focus();
  }

  $effect(() => machine.onPaint(() => display.paint(machine.computer.wholePicture(), machine.computer.width)));

  function keyDown(event: KeyboardEvent): boolean {
    const taken = machine.input.keyDown(event, machine.ticks);
    if (taken) event.preventDefault();
    return taken;
  }

  const touchKey = (name: string, key: KeyName) => ({
    name,
    push: () => machine.input.push(key, machine.ticks),
    letGo: () => machine.input.letGo(key, machine.ticks),
  });
  // svelte-ignore state_referenced_locally
  const { keyForCharacter } = machine.api;
  const typist: Typist = {
    name: "PC",
    hasKey: (character) => keyForCharacter(character) !== undefined,
    type: (text) => machine.input.type(text, machine.ticks, keyForCharacter),
    keyDown,
    keyUp: (event) => machine.input.keyUp(event, machine.ticks),
    leave: () => machine.input.releaseKeys(),
    keys: [touchKey("Esc", "escape"), touchKey("Tab", "tab")],
    arrows: [
      { ...touchKey("Left", "left"), turn: 270 },
      { ...touchKey("Up", "up"), turn: 0 },
      { ...touchKey("Down", "down"), turn: 180 },
      { ...touchKey("Right", "right"), turn: 90 },
    ],
  };
</script>

<section class={{ fit }} aria-label="Screen">
  <Display
    bind:this={display}
    bind:focused
    label="PC screen: {machine.title}"
    shape={SHAPE}
    bezel={!fit}
    {fit}
    onkeydown={keyDown}
    onkeyup={(event) => machine.input.keyUp(event, machine.ticks)}
    onleave={() => machine.input.releaseKeys()}
    ontouch={() => typing?.show()}
  />

  {#if touches === "keys"}
    <PcTouch {machine} />
  {:else}
    <TouchTyping bind:this={typing} {typist} onopen={() => display.bringIntoView()} />
  {/if}

  <div class="below">
    <p id="controls">
      {#if listed}<span class="goal">{listed.description}</span>{/if}
      <!-- Both take their room, so that nothing moves while someone clicks elsewhere. -->
      <span class="keys">
        <span class={{ waiting: !focused }}><span class="how">{(machine.id && CONTROLS[machine.id]) || "The program gets the whole keyboard."}</span> Shift+Tab leaves the screen.</span>
        <span class={{ waiting: focused }}>Click the screen to use the keyboard.</span>
      </span>
    </p>
    <fieldset>
      <legend>Touch gives</legend>
      {#each [["keys", "Game keys"], ["typing", "Keyboard"]] as const as [value, name] (value)}
        <label>
          <input type="radio" name="touches" {value} checked={touches === value} onchange={() => (touches = value)} />
          {name}
        </label>
      {/each}
    </fieldset>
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

  .fit {
    display: flex;
    flex: 1;
    flex-direction: column;
    width: 100%;
    min-height: 0;
  }

  /* All the room is for the picture. */
  .fit .goal,
  .fit .how {
    display: none;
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

  .fit .below {
    padding: 0.25rem 0.75rem;
    font-size: 0.8125rem;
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
    display: none;
    flex-wrap: wrap;
    gap: 0.25rem 0.875rem;
    margin: 0;
    padding: 0;
    border: 0;
  }

  @media (any-pointer: coarse) {
    fieldset {
      display: flex;
    }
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

  @media (any-pointer: coarse) and (max-height: 30rem) and (orientation: landscape) {
    section {
      --under: 8.5rem;
      display: grid;
      grid-template-columns: auto 1fr auto;
      align-items: center;
      gap: 0 1rem;
      width: 100%;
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
