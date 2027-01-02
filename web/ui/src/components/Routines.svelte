<script lang="ts">
  import { untrack } from "svelte";
  import { pressOnName } from "../lib/code-keys";
  import { hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { offsetOf } from "../lib/source";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  interface Routine {
    name: string;
    address: number;
    bank: number | null;
  }

  const MOST_BUSY = 50;

  $effect(() => {
    machine.names;
    machine.program;
    untrack(() => {
      page.keepUp();
      if (!page.sourceFailed) void page.fetchSource();
    });
  });

  const routines: Routine[] = $derived(
    machine.names.everything.filter(({ code }) => code).map(({ name, address, bank = null }) => ({ name, address, bank })),
  );

  /** The routines by the file they are written in, each in the order of memory. */
  const files = $derived.by(() => {
    const { source } = page;
    const found = new Map<string, Routine[]>();
    for (const it of routines) {
      const offset = source && offsetOf(machine, it.address, it.bank);
      const place = offset === null ? null : source!.lineAt(offset);
      const file = place ? source!.files[place.file].name : "";
      const others = found.get(file);
      if (others) others.push(it);
      else found.set(file, [it]);
    }
    return [...found].map(([file, all]) => ({ file, all }));
  });

  const busiest = $derived.by(() => {
    machine.steady;
    return machine.profile.busiest(Infinity);
  });
  const shares = $derived(new Map(busiest.map(({ name, share }) => [name, share])));
  const byWork = $derived(busiest.slice(0, MOST_BUSY).map((it) => ({ ...it, routine: routines.find(({ name }) => name === it.name) })));

  /** The routine that someone is at. While it runs that would never stay the same. */
  const current = $derived(page.subject === null ? null : machine.names.routineStart(page.subject));

  /** Whether it can be marked: what is in another bank shares its address with something else. */
  const shows = (routine: Routine) => machine.names.isShowing(routine);

  // Keep it in view, without moving the page around it.
  let list: HTMLDivElement;
  $effect(() => {
    if (page.busiestFirst) {
      list.scrollTop = 0;
      return;
    }
    if (current === null) return;
    files;
    const row = list.querySelector<HTMLElement>("[aria-current]");
    if (!row) return;
    const [inside, box] = [row.getBoundingClientRect(), list.getBoundingClientRect()];
    if (inside.top < box.top || inside.bottom > box.bottom) list.scrollTop += inside.top - box.top - box.height / 3;
  });

  const percent = (share: number) => (share < 0.01 ? "<1%" : `${Math.round(share * 100)}%`);

  function show({ address, bank }: Routine) {
    page.goToCode(address, bank);
    page.about = page.code.line;
  }
</script>

{#snippet row(routine: Routine, share: number, withShare: boolean)}
  <li>
    <button
      class={{ marked: shows(routine) && page.isMarked(routine.address) }}
      aria-current={(shows(routine) && routine.address === current) || undefined}
      data-explain="name"
      data-at={routine.address}
      data-bank={routine.bank}
      data-called={routine.name}
      data-explain-row
      data-does="Click to show it in the code"
      onclick={() => show(routine)}
      onkeydown={(event) => pressOnName(page, event, routine.address, routine.bank)}
      onpointerenter={() => (page.pointed = shows(routine) ? routine.address : null)}
      onpointerleave={() => (page.pointed = null)}
    >
      <span class="bar" style:width="{share * 100}%"></span>
      <span class="name">{routine.name}</span>
      <span class="at">{withShare ? percent(share) : `${routine.bank === null ? "" : `${routine.bank}:`}${hex4(routine.address)}`}</span>
    </button>
  </li>
{/snippet}

<section class="panel" aria-label="Routines">
  <div class="heading">
    <h2 data-explain="debugger/routines">Routines</h2>
    <p data-explain="debugger/time">Bars show share of time</p>
    <button class="small" data-explain="debugger/time" aria-pressed={page.busiestFirst} onclick={() => (page.busiestFirst = !page.busiestFirst)}>Busiest first</button>
  </div>
  <div class="scrolls" bind:this={list}>
    {#if page.busiestFirst || routines.length === 0}
      <ol>
        {#each byWork as { name, share, routine } (name)}
          {#if routine}{@render row(routine, share, true)}
          {:else}
            <li class="area">
              <span class="bar" style:width="{share * 100}%"></span>
              <span class="name">{name}</span>
              <span class="at">{percent(share)}</span>
            </li>
          {/if}
        {:else}
          <li class="none">Nothing has run yet.</li>
        {/each}
      </ol>
    {:else}
      {#each files as { file, all } (file)}
        {#if file}<h3>{file}</h3>{/if}
        <ol aria-label={file || undefined}>
          {#each all as routine (`${routine.bank}:${routine.address}:${routine.name}`)}{@render row(routine, shares.get(routine.name) ?? 0, false)}{/each}
        </ol>
      {/each}
    {/if}
  </div>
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
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  h3 {
    margin: 0;
    padding-top: 0.25rem;
    color: var(--muted);
    font: 1em/var(--row) var(--mono);
  }

  li button,
  .area {
    position: relative;
    display: flex;
    justify-content: space-between;
    gap: 0.5rem;
    width: 100%;
    height: var(--row);
    min-height: 0;
    padding: 0 0.25rem 0 0.5rem;
    overflow: hidden;
    border: 0;
    border-radius: 3px;
    background: none;
    font: 1em/var(--row) var(--mono);
    white-space: nowrap;
  }

  li button:hover {
    background: var(--sunken);
  }

  li button:focus-visible {
    outline-offset: -2px;
  }

  li button[aria-current] {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }

  .bar {
    position: absolute;
    top: 1px;
    bottom: 1px;
    left: 0;
    border-radius: 2px;
    background: color-mix(in srgb, var(--ran) 28%, transparent);
  }

  .name {
    position: relative;
    overflow: hidden;
    color: var(--ran);
    font-weight: 600;
    text-overflow: ellipsis;
  }

  .area .name {
    color: inherit;
    font-weight: 400;
  }

  .at {
    position: relative;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }

  .none {
    color: var(--muted);
  }

  @container (max-width: 17rem) {
    .heading p {
      display: none;
    }
  }

  @media (any-pointer: coarse) {
    li button {
      height: 2.25rem;
      line-height: 2.25rem;
    }
  }
</style>
