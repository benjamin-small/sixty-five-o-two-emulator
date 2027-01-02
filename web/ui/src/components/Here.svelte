<script lang="ts">
  import { pressOnName } from "../lib/code-keys";
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { usedHere } from "../lib/uses";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  /** How many of a variable's bytes to show. */
  const MOST = 4;

  const place = $derived(page.subject);
  const routine = $derived.by(() => {
    const start = place === null ? null : machine.names.routineStart(place);
    return start === null ? "" : machine.names.at(start);
  });
  const rows = $derived.by(() => {
    machine.steady;
    if (place === null) return null;
    return usedHere(machine, page, place)?.map(({ address, name, size, pointedAt }) => {
      // The first bytes, or if X or Y is further on, those around it.
      const from = pointedAt.length > 0 ? pointedAt[0] - (pointedAt[0] % MOST) : 0;
      const bytes = Array.from(machine.computer.peekRange(address + from, Math.min(MOST, size - from)), (value, index) => ({
        item: from + index, value: hex2(value), isPointedAt: pointedAt.includes(from + index),
      }));
      return { address, name, from, bytes, hasMore: from + bytes.length < size };
    });
  });

  const nothing = $derived(
    place === null ? `${machine.running ? "Pause, or choose" : "Choose"} a line of code, to see what its routine uses.`
    : routine ? `${routine} doesn't name any variables.`
    : machine.names.labels().length > 0 ? "This is outside the program, so its names don't help here."
    : "This program came without names, so there is no telling where a routine starts.",
  );
</script>

<section class="panel" aria-label="Used here">
  <div class="heading">
    <h2 data-explain="debugger/used-here">Used here</h2>
    <p>{#if routine}In <span class="mono">{routine}</span>{:else}What a routine uses{/if}</p>
  </div>
  <ul class="scrolls">
    {#each rows ?? [] as { address, name, from, bytes, hasMore } (address)}
      <li>
        <button
          class={["name", { marked: page.isMarked(address) }]}
          data-explain="name"
          data-at={address}
          data-called={name}
          data-explain-row
          data-does="Click to show it in memory"
          onclick={() => {
            page.about = address;
            page.showByte(address);
          }}
          onkeydown={(event) => pressOnName(page, event, address)}
          onpointerenter={() => (page.pointed = address)}
          onpointerleave={() => (page.pointed = null)}>{name}</button>
        <span class="address">{hex4(address)}</span>
        <span class="values">
          {#if from > 0}<span class="address">…</span>{/if}
          {#each bytes as { item, value, isPointedAt } (item)}
            {#if isPointedAt}<mark data-explain="debugger/used-here" data-explain-row>{value}</mark>
            {:else}<span>{value}</span>{/if}
          {/each}
          {#if hasMore}<span class="address">…</span>{/if}
        </span>
      </li>
    {:else}
      <li class="none">{nothing}</li>
    {/each}
  </ul>
</section>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 16ch) 4.5ch minmax(0, 1fr);
    align-items: center;
    gap: 0 0.75rem;
    min-height: var(--row);
    font-family: var(--mono);
    white-space: nowrap;
  }

  .mono {
    font-family: var(--mono);
  }

  .name {
    display: block;
    min-height: 0;
    justify-self: start;
    max-width: 100%;
    overflow: hidden;
    padding: 0;
    border: 0;
    border-radius: 3px;
    background: none;
    color: var(--variable);
    font: inherit;
    text-overflow: ellipsis;
  }

  .name:hover {
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-underline-offset: 0.2em;
  }

  .address {
    color: var(--muted);
  }

  .values {
    display: flex;
    gap: 1ch;
    overflow: hidden;
  }

  mark {
    margin: 0 -0.2em;
    padding: 0 0.2em;
    border-radius: 4px;
    background: var(--lit);
    color: var(--text);
    font-weight: 600;
  }

  .none {
    display: block;
    color: var(--muted);
    font-family: var(--sans);
    white-space: normal;
  }

  @media (any-pointer: coarse) {
    li,
    .name {
      min-height: 2.25rem;
    }
  }
</style>
