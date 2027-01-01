<script lang="ts">
  import { spans } from "emu6502-wasm";
  import { explain, type Subject } from "../lib/explain";
  import type { Asked } from "../lib/explaining.svelte";
  import { hex2 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import { placeBy } from "../lib/place";

  interface Props {
    machine: Machine;
    asked: Asked;
    /** For whatever this describes. */
    id: string;
    /** Whether to say everything, and stay. */
    open?: boolean;
    onopen?: (subject: Subject) => void;
    onclose?: () => void;
    /** Whether to get out of the way for now. */
    away?: boolean;
  }

  let { machine, asked, id, open = false, onopen, onclose, away = false }: Props = $props();

  const GUIDES = "https://github.com/benjamin-small/sixty-five-o-two-emulator/blob/main/docs/";
  /** Narrower than this, in rem, it goes across the bottom of the window, or the top. */
  const NARROW = 40;

  /** What someone followed from here, latest last. */
  let trail: Subject[] = $state.raw([]);
  const subject = $derived(trail.at(-1) ?? asked.subject);
  const about = $derived.by(() => {
    machine.look;
    machine.steady;
    return explain(machine, subject);
  });

  // Its button can change while this stays, as when someone chooses a line for it.
  let changed: string | null = $state(null);
  const does = $derived(changed ?? asked.does);
  $effect(() => {
    const { control } = asked;
    if (!control) return;
    const observer = new MutationObserver(() => (changed = control.dataset.does ?? ""));
    observer.observe(control, { attributeFilter: ["data-does"] });
    return () => observer.disconnect();
  });

  let card: HTMLDivElement | undefined = $state();
  let width = $state(0);
  let height = $state(0);
  let room = $state({ width: innerWidth, height: innerHeight });
  const narrow = $derived(room.width < NARROW * parseFloat(getComputedStyle(document.documentElement).fontSize));
  const place = $derived.by(() => {
    if (!narrow) return placeBy(asked.clear, { width, height }, room, asked.beside);
    return { left: 0, top: isAbove ? 0 : room.height - height };
  });
  // Across the end with more room, and no taller than that, to leave what it is about in view.
  const above = $derived(asked.clear.top);
  const below = $derived(room.height - asked.clear.top - asked.clear.height);
  const isAbove = $derived(above > below);

  function show(node: HTMLDivElement) {
    // Over everything, and cut off by no pane.
    node.showPopover();
    if (open) node.focus({ preventScroll: true });
  }

  function follow(to: Subject) {
    if (!open) return onopen?.(to);
    trail = [...trail, to];
    card?.focus({ preventScroll: true });
    card?.scrollTo(0, 0);
  }

  function back() {
    trail = trail.slice(0, -1);
    card?.focus({ preventScroll: true });
  }
</script>

<svelte:window onresize={() => (room = { width: innerWidth, height: innerHeight })} />

{#snippet words(text: string)}
  {#each spans(text) as part, index (index)}{#if part.kind === "code"}<code>{part.text}</code>{:else if part.kind === "title"}<cite>{part.text}</cite>{:else}{part.text}{/if}{/each}
{/snippet}

{#if about}
  <div
    class={["card", { narrow, open, away }]}
    popover="manual"
    data-explanation
    role={open ? "dialog" : "group"}
    aria-labelledby="{id}-name"
    tabindex="-1"
    bind:this={card}
    bind:offsetWidth={width}
    bind:offsetHeight={height}
    style:left="{place.left}px"
    style:top="{place.top}px"
    style:--room="{Math.max(above, below) - 6}px"
    {@attach show}
  >
    <div class="top">
      <h2 id="{id}-name">{about.name}{#if about.meaning}<span class="meaning">{" "}{about.meaning}</span>{/if}</h2>
      {#if open}
        {#if trail.length > 0}<button class="small" onclick={back}>Back</button>{/if}
        <button class="small" onclick={onclose}>Close</button>
      {/if}
    </div>
    <p id="{id}-short">
      {@render words(about.entry.short)}
    </p>

    {#if about.now}
      <div class="now">
        <h3>{about.now.title}</h3>
        <ul>
          {#each about.now.says as says, index (index)}<li>{says}</li>{/each}
        </ul>
      </div>
    {/if}

    {#if about.entry.bits.length > 0}
      <table>
        <thead>
          <tr><th scope="col">Bits</th>{#if about.value !== null}<th scope="col">Now</th>{/if}<th scope="col">What they do</th></tr>
        </thead>
        <tbody>
          {#each about.entry.bits as { high, low, name, does } (high)}
            <tr>
              <td class="mono">{high === low ? high : `${low}-${high}`}</td>
              {#if about.value !== null}<td class="mono"><b>{(about.value >> low) & ((1 << (high - low + 1)) - 1)}</b></td>{/if}
              <td><b>{name}.</b> {does}.</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}

    {#if open}
      {#each about.entry.more as paragraph, index (index)}<p>{@render words(paragraph)}</p>{/each}
    {/if}
    {#if open && about.ways.length > 0}
      <table>
        <thead><tr><th scope="col">Written</th><th scope="col">Takes</th></tr></thead>
        <tbody>
          {#each about.ways as { example, cost } (example)}<tr><td class="mono">{example}</td><td>{cost}</td></tr>{/each}
        </tbody>
      </table>
    {/if}
    {#if about.measured}<p class="muted">{about.measured}</p>{/if}

    {#if open}
      {#if trail.length === 0 && asked.others && asked.others.length > 0}
        <p class="links">
          <span class="muted">On this line</span>
          {#each asked.others as { subject, name } (name)}<button class="link" onclick={() => follow(subject)}>{name}</button>{/each}
        </p>
      {/if}
      {#if about.links.length > 0 || about.entry.guide}
        <p class="links">
          <span class="muted">See also</span>
          {#each about.links as { subject, name } (name)}<button class="link" onclick={() => follow(subject)}>{name}</button>{/each}
          {#if about.entry.guide}<a href="{GUIDES}{about.entry.guide}" target="_blank" rel="noreferrer">A guide to this</a>{/if}
        </p>
      {/if}
      {#if trail.length === 0 && does}<p class="muted">{does}</p>{/if}
    {:else}
      <p class="foot">
        <button class="link" tabindex="-1" onclick={() => onopen?.(subject)}>More</button><kbd aria-label="or press question mark">?</kbd>
        {#if does}<span class="muted">{does}</span>{/if}
      </p>
    {/if}
  </div>
{/if}

<style>
  .card {
    position: fixed;
    inset: auto;
    width: min(23rem, 100vw - 1rem);
    max-height: min(34rem, 100dvh - 1rem);
    margin: 0;
    padding: 0.625rem 0.75rem;
    overflow-y: auto;
    border: 1px solid var(--muted);
    border-radius: 8px;
    background: var(--surface);
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.18);
    color: var(--text);
    font-size: 0.8125rem;
    line-height: 1.45;
  }

  /* Only what is showing. The browser hides the rest. */
  .card:popover-open {
    display: grid;
    gap: 0.5rem;
  }

  .away {
    visibility: hidden;
  }

  .card:focus-visible {
    outline-width: 2px;
    outline-offset: 0;
  }

  .narrow {
    width: 100vw;
    max-height: min(60dvh, var(--room));
    padding: 0.875rem 1rem;
    border-radius: 0;
    border-width: 1px 0;
    font-size: 0.9375rem;
  }

  .top {
    display: flex;
    align-items: baseline;
    gap: 0.375rem;
  }

  h2 {
    flex: 1;
    font-size: 0.9375rem;
  }

  .meaning {
    font-weight: 400;
  }

  h3 {
    margin: 0;
    color: var(--muted);
    font-size: inherit;
    font-weight: 400;
  }

  .now {
    padding: 0.375rem 0.5rem;
    border-radius: 5px;
    background: var(--sunken);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  code,
  .mono {
    font-family: var(--mono);
  }

  code {
    white-space: nowrap;
  }

  .muted {
    color: var(--muted);
  }

  table {
    border-collapse: collapse;
  }

  th {
    color: var(--muted);
    font-weight: 400;
    text-align: left;
  }

  th,
  td {
    padding: 0.125rem 0.625rem 0.125rem 0;
    vertical-align: baseline;
  }

  td {
    border-top: 1px solid var(--line);
  }

  td:first-child,
  td.mono {
    white-space: nowrap;
  }

  .links,
  .foot {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.25rem 0.75rem;
  }

  .foot .muted {
    margin-left: auto;
  }

  .link {
    display: inline;
    min-height: 0;
    padding: 0;
    border: 0;
    background: none;
    color: var(--accent);
    font-size: inherit;
    text-decoration: underline;
    text-underline-offset: 0.2em;
  }

  kbd {
    margin-left: -0.375rem;
    padding: 0 0.3rem;
    border: 1px solid var(--line);
    border-radius: 4px;
    color: var(--muted);
    font: 0.75rem var(--mono);
  }

  .top .small {
    min-height: 1.5rem;
    padding: 0 0.5rem;
  }

  @media (any-pointer: coarse) {
    .top .small {
      min-height: 2.5rem;
      padding: 0 0.875rem;
    }

    .link,
    .links a {
      padding: 0.5rem 0;
    }
  }

  @media (hover: none) {
    kbd {
      display: none;
    }
  }
</style>
