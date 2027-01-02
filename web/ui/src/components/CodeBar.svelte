<!-- The top of the code and of its graph: where to go, and what to do at the chosen line. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { isAtLine } from "../lib/breakpoints";
  import { toggle } from "../lib/code-keys";
    import type { Page } from "../lib/page.svelte";
  import type { Shown } from "../lib/panels";
  import GoTo from "./GoTo.svelte";

  interface Props {
    machine: Shown;
    page: Page;
    title: string;
    /** The entry that says what the panel is for. */
    about: string;
    /** What the box is for, for a screen reader. */
    label: string;
    /** What to tell a screen reader after a click. */
    said: string;
    /** Buttons that only this panel has. */
    children?: Snippet;
  }

  let { machine, page, title, about, label, said = $bindable(), children }: Props = $props();

  let box: GoTo;

  /** Take the keyboard to the box for a name or address. */
  export function goTo() {
    box.focus();
  }

  const subject = $derived(page.subject);
  const hasChosen = $derived(page.code.line !== null);
  const pausesHere = $derived(subject !== null && machine.breakpoints.some((it) => isAtLine(it, subject, machine.bankAt(subject))));

  /** Go somewhere, and on with the keys from there. */
  function goToPlace(address: number, bank: number | null): string | void {
    const problem = machine.panels.whyNoCode(address);
    if (problem) return problem;
    page.goToCode(address, bank);
    page.focusCode();
  }
</script>

<div class={["heading", { more: children }]}>
  <h2 data-explain={about}>{title}</h2>
  <GoTo bind:this={box} {machine} {label} onplace={goToPlace} />
  <button class="small arrow" aria-label="Back to where you were" title="Back to where you were"
    disabled={!page.canGoBack} onclick={() => page.goBack()}>
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M13 8H3m4-4L3 8l4 4" /></svg>
  </button>
  <button class="small arrow" aria-label="Forward again" title="Forward again"
    disabled={!page.canGoForward} onclick={() => page.goForward()}>
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M3 8h10M9 4l4 4-4 4" /></svg>
  </button>
  <span class="break"></span>
  <button
    class="small"
    data-explain="debugger/follow"
    aria-pressed={page.code.following}
    onclick={() => (page.code.following ? page.choose(null) : page.follow())}>Follow</button>
  {@render children?.()}
  <span class="space"></span>
  {#if machine.kind !== "pc"}
    <button
      class="small arrow"
      aria-label={subject === null ? "Your names and comments" : "Name or comment"}
      data-explain="debugger/notes"
      data-does={subject === null ? "Click to see all of yours. Choose a line first to name it" : `Click to name ${hasChosen ? "the chosen line" : "the line that runs next"}, or write about it`}
      aria-haspopup="dialog"
      onclick={() => (subject === null ? (page.noting = "all") : page.note(subject, "name"))}>
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M3 13l.7-3L10.8 2.9l2.3 2.3L6 12.3zM9.3 4.4l2.3 2.3" /></svg>
    </button>
  {/if}
  <button
    class="small"
    data-explain="debugger/breakpoint"
    data-does={subject === null ? "Choose a line first" : `Click to ${pausesHere ? "stop pausing" : "pause"} at ${hasChosen ? "the chosen line" : "the line that runs next"}`}
    aria-pressed={pausesHere}
    aria-disabled={subject === null}
    onclick={() => subject !== null && (said = toggle(machine, subject))}>Pause here</button>
  <button
    class="small"
    data-explain="debugger/run-to"
    data-does={hasChosen ? "Click to run until the chosen line is next" : "Choose a line first"}
    aria-disabled={!hasChosen || machine.lockedUp}
    onclick={() => hasChosen && !machine.lockedUp && machine.runTo(subject!)}>Run to here</button>
</div>

<style>
  .heading {
    flex-wrap: nowrap;
    align-items: center;
    gap: 0.375rem;
    padding: 0 0.75rem 0 1.125rem;
  }

  .heading > button {
    padding: 0 0.5rem;
  }

  .space {
    flex: 1;
  }

  .break {
    display: none;
  }

  .arrow path {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* Then the header takes two lines. */
  @container (max-width: 36rem) {
    .heading {
      flex-wrap: wrap;
    }

    .heading > :global(form) {
      flex: 1;
    }

    .break {
      display: block;
      flex-basis: 100%;
    }
  }

  /* With more in it, that is sooner. */
  @container (max-width: 46rem) {
    .more {
      flex-wrap: wrap;
    }

    .more > :global(form) {
      flex: 1;
    }

    .more > .break {
      display: block;
      flex-basis: 100%;
    }
  }

  /* So that its buttons stay in one line. */
  @container (max-width: 26rem) {
    .more {
      gap: 0.25rem;
      padding: 0 0.625rem;
    }

    .more > button {
      padding: 0 0.3125rem;
    }
  }
</style>
