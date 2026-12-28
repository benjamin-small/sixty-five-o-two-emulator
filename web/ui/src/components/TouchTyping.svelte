<script lang="ts">
  import type { KeyName } from "emu6502-wasm";
  import type { Machine } from "../lib/machine.svelte";
  import { TouchTyping } from "../lib/touch-typing";

  let { machine, onopen }: { machine: Machine; /** The device's keyboard is about to cover part of the page, or has. */ onopen: () => void } = $props();

  const typing = new TouchTyping();
  let box: HTMLTextAreaElement;
  let open = $state(false);

  const cycles = () => machine.c64.cpu.cycles;

  export function show() {
    box.focus({ preventScroll: true });
  }

  function startLine() {
    box.value = typing.start();
    box.setSelectionRange(box.value.length, box.value.length);
  }

  function typed() {
    machine.input.type(typing.changed(box.value), cycles());
    if (typing.finished) startLine();
  }

  /** Keys that some keyboards have but that don't change the text. */
  function keyDown(event: KeyboardEvent) {
    if (!/^(Escape|Arrow|Home|Page|F\d)/.test(event.code)) return;
    if (machine.input.keyDown(event, cycles())) event.preventDefault();
    startLine();
  }

  $effect(() => {
    if (!open) return;
    onopen();
    const viewport = window.visualViewport;
    viewport?.addEventListener("resize", onopen);
    return () => viewport?.removeEventListener("resize", onopen);
  });

  let touched = false;

  const ARROWS: { name: string; keys: KeyName[]; turn: number }[] = [
    { name: "Cursor left", keys: ["LeftShift", "CursorRight"], turn: 270 },
    { name: "Cursor up", keys: ["LeftShift", "CursorDown"], turn: 0 },
    { name: "Cursor down", keys: ["CursorDown"], turn: 180 },
    { name: "Cursor right", keys: ["CursorRight"], turn: 90 },
  ];

  /** Works like a real key: held for as long as it is touched. */
  function key(keys: KeyName[]) {
    const letGo = () => machine.input.letGoKeys(keys, cycles());
    const push = () => {
      machine.input.pushKeys(keys, cycles());
      // The cursor may have moved, so what is in the box can't be corrected.
      startLine();
    };
    return {
      onpointerdown: (event: PointerEvent & { currentTarget: HTMLButtonElement }) => {
        event.currentTarget.setPointerCapture(event.pointerId);
        touched = true;
        push();
      },
      onpointerup: letGo,
      onpointercancel: () => {
        touched = false;
        letGo();
      },
      // Keyboards and screen readers only send this.
      onclick: () => {
        if (!touched) {
          push();
          letGo();
        }
        touched = false;
      },
    };
  }
</script>

<!-- Touching the buttons leaves the box focused, so that the keyboard stays. -->
<!-- svelte-ignore a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions -->
<div class="typing" role="group" aria-label="C64 keyboard" onmousedown={(event) => event.target !== box && event.preventDefault()}>
  <div class="main">
    <button class="keyboard" aria-pressed={open} onclick={() => (open ? box.blur() : show())}>
      Keyboard
    </button>
    <!-- Only there to be typed in. What is typed shows on the C64's screen. -->
    <textarea
      bind:this={box}
      aria-label="Type on the C64"
      tabindex="-1"
      rows="1"
      autocomplete="off"
      autocapitalize="off"
      autocorrect="off"
      spellcheck="false"
      oninput={typed}
      onkeydown={keyDown}
      onkeyup={(event) => machine.input.keyUp(event, cycles())}
      onfocus={() => {
        startLine();
        open = true;
      }}
      onblur={() => {
        open = false;
        machine.input.releaseKeys();
      }}
    ></textarea>
    <button {...key(["RunStop"])}>Run/Stop</button>
  </div>
  <div class="arrows">
    {#each ARROWS as { name, keys, turn } (name)}
      <button aria-label={name} {...key(keys)}>
        <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true" style:rotate="{turn}deg">
          <path d="m6 14 6-6 6 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
      </button>
    {/each}
  </div>
</div>

<style>
  .typing {
    display: none;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0.375rem;
    padding: 0.5rem 0 0.25rem;
    user-select: none;
    -webkit-user-select: none;
  }

  @media (any-pointer: coarse) {
    .typing {
      display: flex;
    }
  }

  .main,
  .arrows {
    position: relative;
    display: flex;
    gap: 0.375rem;
  }

  button {
    min-width: 2.75rem;
    min-height: 2.75rem;
    padding: 0 0.625rem;
    font-size: var(--small);
    touch-action: none;
  }

  .arrows button {
    padding: 0;
  }

  /* On a phone these make two rows, so fill them. */
  @media (max-width: 30rem) {
    .main,
    .arrows,
    button {
      flex: 1 1 auto;
    }

    .main,
    .arrows {
      width: 100%;
    }
  }

  .keyboard[aria-pressed="true"],
  button:active {
    background: var(--accent);
    color: var(--on-accent);
  }

  /* Under the first button. Smaller text than this makes iPhones zoom in. */
  textarea {
    position: absolute;
    inset: 0 auto auto 0;
    width: 2.75rem;
    height: 2.75rem;
    padding: 0;
    border: 0;
    opacity: 0;
    font-size: 16px;
    resize: none;
    pointer-events: none;
  }

  /* A phone on its side: see Screen.svelte, which places these. */
  @media (any-pointer: coarse) and (max-height: 30rem) and (orientation: landscape) {
    .typing {
      display: contents;
    }

    .main {
      flex-direction: column;
      grid-column: 1;
    }

    .arrows {
      display: grid;
      grid-template-columns: auto auto;
      grid-column: 3;
    }
  }
</style>
