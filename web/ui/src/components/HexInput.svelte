<script lang="ts">
  import { untrack } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { hexRule, parseHex } from "../lib/hex";

  interface Props {
    label: string;
    digits: number;
    /** The number as it is now. */
    value: string;
    /** What someone has typed already, in place of that. */
    draft?: string;
    onset: (value: number) => void;
    /** Called once when done. `byKey` is whether a key ended it. */
    onclose: (byKey: boolean, changed: boolean) => void;
  }

  let { label, digits, value, draft, onset, onclose }: Props = $props();

  /** Space around the message, in pixels. */
  const GAP = 6;

  const id = $props.id();
  // svelte-ignore state_referenced_locally
  let typed = $state(draft ?? value);
  let wrong = $state(false);
  let done = false;

  function close(byKey: boolean, changed: boolean) {
    if (done) return;
    done = true;
    onclose(byKey, changed);
  }

  function accept(byKey: boolean) {
    if (done) return;
    const number = parseHex(typed, digits);
    if (number !== null) {
      // Setting PC starts a new instruction, so leave alone what is the same.
      if (number !== parseHex(value, digits)) onset(number);
      close(byKey, true);
    } else if (byKey) {
      wrong = true;
    } else {
      close(false, false);
    }
  }

  const start: Attachment<HTMLInputElement> = (input) => {
    input.focus();
    if (untrack(() => draft === undefined)) input.select();
  };

  /**
   * Put the message just below the box. It shows above everything else on the
   * page, so that no panel can cut it off.
   */
  const show: Attachment<HTMLElement> = (rule) => {
    const place = () => {
      const { left, bottom } = rule.previousElementSibling!.getBoundingClientRect();
      const { width, height } = rule.getBoundingClientRect();
      const { clientWidth, clientHeight } = document.documentElement;
      rule.style.left = `${Math.max(GAP, Math.min(left, clientWidth - width - GAP))}px`;
      rule.style.top = `${Math.min(bottom + GAP, clientHeight - height - GAP)}px`;
    };
    rule.showPopover();
    place();
    addEventListener("scroll", place, { passive: true });
    addEventListener("resize", place);
    return () => {
      removeEventListener("scroll", place);
      removeEventListener("resize", place);
    };
  };

  function keyDown(event: KeyboardEvent) {
    event.stopPropagation();
    if (event.key === "Enter") accept(true);
    else if (event.key === "Escape") close(true, false);
    else return;
    event.preventDefault();
  }
</script>

<span class="box">
  <input
    {@attach start}
    bind:value={typed}
    aria-label={label}
    aria-invalid={wrong}
    aria-describedby={wrong ? id : undefined}
    autocomplete="off"
    autocapitalize="characters"
    spellcheck="false"
    style:width="calc({digits}ch + 0.5rem)"
    oninput={() => (wrong = false)}
    onkeydown={keyDown}
    onblur={() => accept(false)}
  />
  {#if wrong}<span class="rule" {id} role="alert" popover="manual" {@attach show}>{hexRule(digits)}</span>{/if}
</span>

<style>
  .box {
    display: inline-block;
  }

  input {
    height: 1.5rem;
    padding: 0 0.1875rem;
    border: 1px solid var(--accent);
    border-radius: 5px;
    background: var(--surface);
    color: var(--text);
    font: inherit;
    line-height: 1;
  }

  input:focus-visible {
    outline-offset: 0;
  }

  .rule {
    position: fixed;
    inset: auto;
    width: 15rem;
    margin: 0;
    padding: 0.5rem 0.625rem;
    border: 1px solid var(--accent);
    border-radius: var(--button-radius);
    background: var(--surface);
    color: var(--text);
    font: 400 var(--small)/1.4 var(--sans);
    text-align: left;
    white-space: normal;
  }
</style>
