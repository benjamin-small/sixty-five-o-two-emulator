<script lang="ts">
  import { describeRange, isSame, type When } from "../lib/breakpoints";
  import { hex4 } from "../lib/hex";
  import { named } from "../lib/listing";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { DOES, whereIn, writes } from "../lib/uses";
  import Assembly from "./Assembly.svelte";
  import GoTo from "./GoTo.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  let list: HTMLUListElement;
  let goTo: GoTo;

  /** What it is about: what someone chose, or else the routine they are at. */
  const about = $derived(page.about ?? (page.subject === null ? null : machine.names.routineStart(page.subject)));
  const range = $derived(about === null ? null : { first: about, last: about + machine.names.extent(about) - 1 });
  const name = $derived(about === null ? "" : machine.names.at(about) || hex4(about));
  const isRoutine = $derived(about !== null && machine.names.isRoutine(about));

  const rows = $derived.by(() => {
    if (about === null) return [];
    const { computer, names } = machine;
    return page.usesOf(about).map((use) => ({
      ...use,
      does: DOES[use.kind],
      isWrite: writes(use),
      place: whereIn(machine, use.by),
      text: named(computer.disassemble(use.by, 1)[0], names).text,
    }));
  });

  const PAUSES: When[] = ["read", "written"];
  const isSet = (when: When) => machine.breakpoints.some((it) => isSame(it, { ...range!, when }));

  $effect(() => {
    if (page.wantsFocus !== "uses") return;
    page.wantsFocus = null;
    list.scrollIntoView({ block: "nearest" });
    const first = list.querySelector("button");
    if (first) first.focus({ preventScroll: true });
    else goTo.focus();
  });

  function show(address: number) {
    const chosen = about;
    page.goToCode(address);
    // Keep the list, to look at the next one.
    page.about = chosen;
    page.wantsFocus = "code";
  }

  /** The arrow keys go from one to the next, and Escape goes back to the code. */
  function keyDown(event: KeyboardEvent) {
    const steps: Record<string, number> = { ArrowUp: -1, ArrowDown: 1 };
    if (event.key === "Escape") page.leaveUses();
    else if (event.key in steps) {
      const buttons = [...list.querySelectorAll("button")];
      buttons[buttons.indexOf(document.activeElement as HTMLButtonElement) + steps[event.key]]?.focus();
    } else return;
    event.preventDefault();
  }
</script>

<section class="panel" aria-label="Uses">
  <div class="heading">
    <h2 data-explain="debugger/uses">Uses</h2>
    <p aria-live="polite">
      {#if about === null}What uses something
      {:else}<span class="mono">{name}</span>: {rows.length === 1 ? "1 use" : `${rows.length} uses`}{/if}
    </p>
    <GoTo bind:this={goTo} {machine} label="See what uses a name or address" onplace={(address, bank) => page.askUses(address, bank)}
      onleave={() => page.leaveUses()} />
  </div>
  <ul class="scrolls" bind:this={list}>
    {#each rows as { by, does, isWrite, place, text }, index (index)}
      <li>
        <button data-explain="instruction" data-at={by} data-explain-row data-does="Click to go there" onclick={() => show(by)} onkeydown={keyDown}>
          <span class={["does", { isWrite }]}>{does}</span>
          <span class="place">{place}</span>
          <Assembly {text} />
        </button>
      </li>
    {:else}
      <li class="none">
        {#if about === null}Choose a name anywhere, or type one. In the code, X does it for the chosen line.
        {:else}Nothing that was found names {name}.{/if}
      </li>
    {/each}
  </ul>
  {#if about !== null && !isRoutine}
    <p class="more">
      Uses through a pointer aren't listed. Pause when it is
      {#each PAUSES as when (when)}
        <button
          class="small"
          data-explain="debugger/watch"
          aria-pressed={isSet(when)}
          aria-label="Pause when {describeRange(machine.names, range!)} is {when}"
          onclick={() => machine.toggleBreakpoint({ ...range!, when })}>{when}</button>
      {/each}
    </p>
  {:else if machine.names.bankCount > 0}
    <p class="more">Only those in the banks that show now.</p>
  {/if}
</section>

<style>
  .panel {
    container-type: inline-size;
  }

  .heading {
    flex-wrap: nowrap;
    align-items: center;
  }

  .heading p {
    flex: 1 0 auto;
    max-width: 60%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .heading :global(form) {
    flex: 0 1 11rem;
  }

  .scrolls {
    margin: 0 -0.25rem;
  }

  .mono {
    color: var(--text);
    font-family: var(--mono);
  }

  .heading :global(input) {
    flex-basis: 3rem;
  }

  ul {
    margin: 0;
    padding: 0 0.25rem;
    list-style: none;
  }

  li button {
    display: grid;
    grid-template-columns: 9ch minmax(0, 18ch) minmax(0, 1fr);
    gap: 0.75rem;
    justify-content: start;
    width: calc(100% + 0.5rem);
    min-height: var(--row);
    margin: 0 -0.25rem;
    padding: 0 0.25rem;
    border: 0;
    border-radius: 5px;
    background: none;
    font-family: var(--mono);
    font-size: var(--small);
    line-height: 1.4;
    text-align: left;
    white-space: nowrap;
  }

  li button:hover {
    background: var(--sunken);
  }

  li button:focus-visible {
    outline-offset: -2px;
  }

  .does {
    color: var(--muted);
  }

  .isWrite {
    color: var(--written);
    font-weight: 600;
  }

  .place {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .none {
    color: var(--muted);
  }

  .more {
    flex: none;
    padding: 0.25rem 0;
    color: var(--muted);
    font-size: var(--small);
  }

  .more button {
    min-height: 1.5rem;
    padding: 0 0.4375rem;
  }

  @media (any-pointer: coarse) {
    li button {
      min-height: 2.25rem;
    }

    .more button {
      min-height: 2.5rem;
    }
  }

  @container (max-width: 24rem) {
    li button {
      grid-template-columns: 9ch minmax(0, 1fr);
      gap: 0 0.5rem;
    }

    li button > :global(.assembly) {
      display: none;
    }
  }
</style>
