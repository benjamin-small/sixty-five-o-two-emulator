<script lang="ts" module>
  /** What typing by touch needs of a computer. */
  export interface Typist {
    /** What people call it, as in "Type on the C64". */
    name: string;
    hasKey: (character: string) => boolean;
    type: (text: string) => void;
    keyDown: (event: KeyboardEvent) => boolean;
    keyUp: (event: KeyboardEvent) => void;
    leave: () => void;
    /** Buttons for keys that phones don't have, for beside the one for typing. */
    keys: TouchKey[];
    arrows: (TouchKey & { turn: number })[];
  }

  export interface TouchKey {
    name: string;
    push: () => void;
    letGo: () => void;
  }
</script>

<script lang="ts">
  import { TouchTyping } from "../lib/touch-typing";

  let { typist, onopen }: { typist: Typist; /** The device's keyboard is about to cover part of the page, or has. */ onopen: () => void } = $props();

  // Each computer makes its own, so this never changes.
  // svelte-ignore state_referenced_locally
  const typing = new TouchTyping(typist.hasKey);
  let box: HTMLTextAreaElement;
  let open = $state(false);

  export function show() {
    box.focus({ preventScroll: true });
  }

  function startLine() {
    box.value = typing.start();
    box.setSelectionRange(box.value.length, box.value.length);
  }

  function typed() {
    typist.type(typing.changed(box.value));
    if (typing.finished) startLine();
  }

  /** Keys that some keyboards have but that don't change the text. */
  function keyDown(event: KeyboardEvent) {
    if (!/^(Escape|Arrow|Home|Page|F\d)/.test(event.code)) return;
    if (typist.keyDown(event)) event.preventDefault();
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

  /** Works like a real key: held for as long as it is touched. */
  function key({ push: pushIt, letGo }: TouchKey) {
    const push = () => {
      pushIt();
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
<div class="typing" role="group" aria-label="{typist.name} keyboard" onmousedown={(event) => event.target !== box && event.preventDefault()}>
  <div class="main">
    <button class="keyboard" aria-pressed={open} onclick={() => (open ? box.blur() : show())}>
      Keyboard
    </button>
    <!-- Only there to be typed in. What is typed shows on the computer's screen. -->
    <textarea
      bind:this={box}
      aria-label="Type on the {typist.name}"
      tabindex="-1"
      rows="1"
      autocomplete="off"
      autocapitalize="off"
      autocorrect="off"
      spellcheck="false"
      oninput={typed}
      onkeydown={keyDown}
      onkeyup={typist.keyUp}
      onfocus={() => {
        startLine();
        open = true;
      }}
      onblur={() => {
        open = false;
        typist.leave();
      }}
    ></textarea>
    {#each typist.keys as it (it.name)}
      <button {...key(it)}>{it.name}</button>
    {/each}
  </div>
  <div class="arrows">
    {#each typist.arrows as it (it.name)}
      <button aria-label={it.name} {...key(it)}>
        <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true" style:rotate="{it.turn}deg">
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

  /* A phone on its side: see Display.svelte, which places these. */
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
