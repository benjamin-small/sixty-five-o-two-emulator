<script lang="ts">
  import { type Found, lookUp } from "../lib/explain";
  import { loadLibrary, theLibrary } from "../lib/library.svelte";
  import type { Machine } from "../lib/machine.svelte";

  let { machine }: { machine: Machine } = $props();

  const id = $props.id();
  let wanted = $state("");
  let list: HTMLDivElement;
  let failed = $state(false);

  loadLibrary().catch(() => (failed = true));

  const library = $derived(theLibrary());
  const isSearch = $derived(wanted.trim() !== "");
  const found = $derived(lookUp(machine, wanted));
  const all = $derived((library?.subjects ?? []).map(({ title, entries }) => ({ title, rows: entries.map((entry): Found => ({ entry, at: null })) })));
  const groups = $derived(isSearch ? [{ title: "", rows: found }] : all);
  const count = $derived(isSearch ? found.length : (library?.entries.length ?? 0));

  /** Down goes from the box into the list, and the arrow keys go along it. */
  function keyDown(event: KeyboardEvent) {
    const steps: Record<string, number> = { ArrowUp: -1, ArrowDown: 1 };
    if (event.ctrlKey || event.metaKey || event.altKey || !(event.key in steps)) return;
    const buttons = [...list.querySelectorAll("button")];
    const next = buttons.indexOf(document.activeElement as HTMLButtonElement) + steps[event.key];
    event.preventDefault();
    if (next < 0) list.closest("section")?.querySelector("input")?.focus();
    else buttons[next]?.focus();
  }
</script>

{#snippet row({ entry: { id, name, meaning, short }, at }: Found)}
  <li>
    <button data-explain={at === null ? id : "byte"} data-at={at} data-explain-row data-opens>
      <span class="name">{name}</span>
      <span class="meaning">{meaning || short.replaceAll(/[`*]/g, "")}</span>
    </button>
  </li>
{/snippet}

<section class="panel" aria-label="Look up">
  <form
    class="heading"
    role="search"
    onsubmit={(event) => {
      event.preventDefault();
      if (isSearch) list.querySelector("button")?.click();
    }}
  >
    <h2 data-explain="debugger/look-up">Look up</h2>
    <input
      class="small"
      type="search"
      bind:value={wanted}
      onkeydown={keyDown}
      aria-label="Look up an instruction, a word or an address"
      placeholder="A word, LDA or $D011"
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
    />
    <p aria-live="polite">{failed ? "" : `${count} ${count === 1 ? "entry" : "entries"}`}</p>
  </form>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="scrolls" bind:this={list} onkeydown={keyDown}>
    {#each groups as { title, rows }, index (title)}
      {#if title}<h3 id="{id}-{index}">{title}</h3>{/if}
      <ul aria-labelledby={title ? `${id}-${index}` : undefined} aria-label={title ? undefined : "What was found"}>
        {#each rows as found (found.entry.id)}{@render row(found)}{/each}
      </ul>
    {/each}
    {#if failed}<p class="none">The explanations didn't arrive. Reload the page to try again.</p>
    {:else if isSearch && library && found.length === 0}<p class="none">Nothing says "{wanted.trim()}". Try one word, or part of one.</p>{/if}
  </div>
</section>

<style>
  .heading {
    flex-wrap: nowrap;
    align-items: center;
  }

  .heading p {
    flex: none;
    font-variant-numeric: tabular-nums;
  }

  input {
    flex: 1 1 9rem;
    min-width: 0;
    max-width: 22rem;
  }

  .scrolls {
    container-type: inline-size;
  }

  h3 {
    margin: 0.5rem 0 0.125rem;
    font-size: inherit;
    font-weight: 600;
  }

  h3:first-child {
    margin-top: 0;
  }

  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(16rem, 100%), 1fr));
    gap: 0 0.75rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    min-width: 0;
  }

  button {
    display: flex;
    gap: 0.625rem;
    justify-content: start;
    width: 100%;
    min-height: var(--row);
    padding: 0 0.25rem;
    border: 0;
    border-radius: 5px;
    background: none;
    font-size: var(--small);
    text-align: left;
    white-space: nowrap;
  }

  button:hover {
    background: var(--sunken);
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  .name {
    flex: none;
    min-width: 2.25rem;
    font-weight: 600;
  }

  .meaning {
    overflow: hidden;
    color: var(--muted);
    text-overflow: ellipsis;
  }

  .none {
    color: var(--muted);
  }

  @media (any-pointer: coarse) {
    button {
      min-height: 2.25rem;
    }
  }
</style>
