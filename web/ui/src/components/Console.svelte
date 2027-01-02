<script lang="ts">
  import type { BrowserTerminal, ITheme } from "@benjamin-small/browser-terminal";
  import { untrack } from "svelte";
  import { complete, greeting, register, suggestions } from "../lib/console";
  import type { Shown } from "../lib/panels";

  let { machine, open, onclose }: { machine: Shown; open: boolean; onclose: () => void } = $props();

  let place: HTMLDivElement;
  let terminal: BrowserTerminal | null = $state.raw(null);
  let loading: Promise<void> | null = null;
  let problem = $state("");
  /** The suggestions it showed last. */
  let suggested = "";

  /** Small enough on a phone for most tables to fit. */
  const FONT_SIZE = { usual: 14, phone: 11 };

  /** The page's own colors, as the terminal wants them. */
  function theme(): ITheme {
    const style = getComputedStyle(document.documentElement);
    const color = (name: string) => style.getPropertyValue(name).trim();
    const [text, muted, ran, read, written] = ["--text", "--muted", "--ran", "--read", "--written"].map(color);
    return {
      background: color("--surface"),
      foreground: text,
      cursor: color("--accent"),
      cursorAccent: color("--surface"),
      selectionBackground: color("--dot"),
      black: text, brightBlack: muted, white: text, brightWhite: text,
      red: written, brightRed: written, yellow: written, brightYellow: written,
      green: ran, brightGreen: ran,
      blue: read, brightBlue: read, cyan: read, brightCyan: read, magenta: read, brightMagenta: read,
    };
  }

  /** Download the console, the first time someone wants it. */
  async function load() {
    problem = "";
    try {
      const [{ BrowserTerminal }] = await Promise.all([
        import("@benjamin-small/browser-terminal"),
        import("@xterm/xterm/css/xterm.css"),
      ]);
      const style = getComputedStyle(document.documentElement);
      const phone = matchMedia("(max-width: 40rem)").matches;
      const created = await BrowserTerminal.create({
        mount: place,
        filesystem: false, // Nothing here needs files, so ask for no storage.
        terminal: { theme: theme(), fontFamily: style.getPropertyValue("--mono").trim(), fontSize: phone ? FONT_SIZE.phone : FONT_SIZE.usual },
      });
      created.addCompletionProvider(({ command, argumentIndex }) =>
        complete(machine, command, argumentIndex).map((value) => ({ value })),
      );
      created.print(greeting(machine));
      suggested = suggestions(machine);
      terminal = created;
    } catch (error) {
      problem = `The console couldn't start. Check your connection, then close this and open it again. (${error instanceof Error ? error.message : error})`;
      loading = null;
    }
  }

  $effect(() => {
    if (!open) return;
    loading ??= load();
    // It may have been closed again before it was ready.
    if (terminal) {
      terminal.show(); // It has a command of its own for hiding.
      terminal.focus();
    }
  });

  // Each computer has commands of its own.
  $effect(() => {
    const shown = terminal;
    if (!shown) return;
    const names = register(shown, machine);
    return () => names.forEach((name) => shown.unregisterCommand(name));
  });

  // What it suggested for one game doesn't work in another.
  $effect(() => {
    const now = suggestions(machine);
    if (!terminal || now === suggested) return;
    suggested = now;
    terminal.print(`Now running ${untrack(() => machine.title)}. ${now}`);
  });

  $effect(() => {
    if (!terminal) return;
    const { stop } = machine;
    if (stop) untrack(() => terminal!.print(machine.panels.stopped()));
  });

  $effect(() => {
    if (!terminal) return;
    const dark = matchMedia("(prefers-color-scheme: dark)");
    const follow = () => terminal!.setTheme(theme());
    dark.addEventListener("change", follow);
    return () => dark.removeEventListener("change", follow);
  });

  $effect(() => () => terminal?.dispose());

  // Before the terminal sees it. Tab finishes words in there, so there has to
  // be another way out by keyboard.
  function keyDown(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    onclose();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section aria-label="Console" class={{ closed: !open }} onkeydowncapture={keyDown}>
  <div class="bar">
    <h2>Console</h2>
    <button onclick={onclose}>Close</button>
  </div>
  {#if problem}
    <p class="note" role="alert">{problem}</p>
  {:else if !terminal}
    <p class="note" role="status">Getting the console…</p>
  {/if}
  <div class="terminal" bind:this={place}></div>
</section>

<style>
  section {
    position: sticky;
    z-index: 1;
    bottom: 0;
    display: flex;
    flex: none;
    flex-direction: column;
    height: var(--console-height);
    border-top: 1px solid var(--line);
    background: var(--surface);
  }

  /* Out of sight, but the same size, as the terminal refits its text to any
     other and would lose some of it. */
  .closed {
    position: fixed;
    right: 0;
    left: 0;
    visibility: hidden;
  }

  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.375rem 1rem 0.375rem 1.25rem;
  }

  h2 {
    font-size: var(--small);
  }

  button {
    min-height: 2rem;
    padding-block: 0.125rem;
    font-size: var(--small);
  }

  .note {
    padding: 0 1.25rem;
    color: var(--muted);
  }

  .terminal {
    position: relative;
    flex: 1;
    min-height: 0;
    margin: 0 0.5rem 0.5rem 1.25rem;
    overflow: hidden;
  }

  /* The console frames its panes. That only helps once there are two. */
  .terminal :global([data-active]:only-child) {
    outline: none !important;
  }
</style>
