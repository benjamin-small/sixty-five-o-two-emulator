<script lang="ts">
  import type { Page } from "../lib/page.svelte";
  import type { Shown } from "../lib/panels";

  let { machine, page }: { machine: Shown; page: Page } = $props();

  const { writeStack, width } = $derived(machine.panels.addresses);
  const stack = $derived.by(() => {
    machine.steady;
    return machine.panels.stack();
  });
</script>

<section class="panel" aria-label="Stack">
  <div class="heading">
    <h2 data-explain="debugger/stack">Stack</h2>
    <p class="size">{#if stack.size}{stack.size}<span class="order">, latest first</span>{:else}<span class="order">Latest first</span>{/if}</p>
  </div>
  <ol class="scrolls" style:--address="{width + 2}ch" style:--values="{width > 4 ? width + 1 : width + 2.5}ch">
    {#each stack.rows as { address, values, returnsTo, note, about } (address)}
      <li>
        <span class="address" data-explain="byte" data-at={address} data-explain-row>{writeStack(address)}</span>
        <span data-explain="byte" data-at={address} data-explain-row>{values}</span>
        {#if returnsTo}
          <button data-explain="debugger/return" data-explain-row data-does="Click to show it in the code"
            onclick={() => page.goToCode(returnsTo.address)}>
            <span class="note">back to</span> {returnsTo.name}
          </button>
        {:else if note}
          <span class="note" data-explain={about} data-explain-row>{note}</span>
        {/if}
      </li>
    {:else}
      <li class="none">Empty.</li>
    {/each}
  </ol>
</section>

<style>
  .panel {
    container-type: inline-size;
  }

  /* Beside the tabs, which leave room for it. */
  :global(.window [role="tabpanel"]) .heading {
    position: absolute;
    top: 0;
    right: calc(0.75rem + var(--corner, 0px));
    margin: 0;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: var(--address) var(--values) minmax(0, 1fr);
    height: var(--row);
    font-family: var(--mono);
    line-height: var(--row);
    white-space: nowrap;
  }

  button {
    justify-content: start;
    overflow: hidden;
    color: var(--ran);
    font-weight: 600;
    min-height: 0;
    padding: 0;
    border: 0;
    background: none;
    font-size: inherit;
    text-decoration: underline;
    text-decoration-color: var(--line);
    text-underline-offset: 0.2em;
  }

  button:hover {
    background: none;
    text-decoration-color: var(--accent);
  }

  .address,
  .note,
  .none {
    color: var(--muted);
  }

  button .note {
    font-weight: 400;
  }

  .note,
  .none {
    overflow: hidden;
    font-family: var(--sans);
    text-overflow: ellipsis;
  }

  .none {
    display: block;
  }

  /* Its tabs need the room. */
  @container (max-width: 18rem) {
    :global(.window [role="tabpanel"]) .order {
      display: none;
    }
  }

  @container (max-width: 16.5rem) {
    button .note {
      display: none;
    }
  }
</style>
