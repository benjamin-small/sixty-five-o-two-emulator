<script lang="ts">
  import { untrack } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { hexRule, parseHex } from "../lib/hex";

  interface Props {
    label: string;
    digits: number;
    /** What the box starts with. */
    value: string;
    /** Select it all, so that typing replaces it. */
    replace?: boolean;
    onset: (value: number) => void;
    /** Called once when done. `byKey` is whether a key ended it. */
    onclose: (byKey: boolean, changed: boolean) => void;
  }

  let { label, digits, value, replace = true, onset, onclose }: Props = $props();

  const id = $props.id();
  // svelte-ignore state_referenced_locally
  let typed = $state(value);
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
      if (byKey || typed !== value) onset(number);
      close(byKey, true);
    } else if (byKey) {
      wrong = true;
    } else {
      close(false, false);
    }
  }

  const start: Attachment<HTMLInputElement> = (input) => {
    input.focus();
    if (untrack(() => replace)) input.select();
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
    maxlength={digits + 2}
    autocomplete="off"
    autocapitalize="characters"
    spellcheck="false"
    style:width="calc({digits}ch + 0.5rem)"
    oninput={() => (wrong = false)}
    onkeydown={keyDown}
    onblur={() => accept(false)}
  />
  {#if wrong}<span class="rule" {id} role="alert">{hexRule(digits)}</span>{/if}
</span>

<style>
  .box {
    position: relative;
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
    position: absolute;
    z-index: 2;
    top: calc(100% + 0.375rem);
    left: 0;
    width: 15rem;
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
