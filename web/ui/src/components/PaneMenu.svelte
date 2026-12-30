<script lang="ts">
  import { tick } from "svelte";
  import { canShare, namesOf, titleOf, type Moved, type Place, type Side } from "../lib/arrange";
  import type { Page } from "../lib/page.svelte";
  import { cardsOf, type Card, type PanelName } from "../lib/views";

  interface Props {
    page: Page;
    /** After anything it does: which panel that was about, to take the keyboard there. */
    ondone: (panel: PanelName) => void;
  }

  let { page, ondone }: Props = $props();

  const WHERE: Record<Side | "tabs", string> = {
    left: "to the left of",
    right: "to the right of",
    above: "above",
    below: "below",
    tabs: "into tabs with",
  };

  let box: HTMLDivElement;
  let id: string | null = $state(null);
  let whole = $state(false);
  let where = $state<Side | "tabs">("left");
  let which = $state("");

  const cards = $derived(cardsOf(page.layout.body));
  const card: Card | undefined = $derived(cards.find((card) => card.id === id));
  const panel = $derived(card ? page.tab(card) : null);
  const name = $derived(panel ? namesOf([panel]) : "");
  const at = $derived(card && panel ? card.panels.indexOf(panel) : 0);
  /** What it can go beside. A tab can go beside the rest of its own card. */
  const others = $derived(cards.filter((other) => other !== card || (card.tabs && !whole)));

  const what: Moved | null = $derived(!card || !panel ? null : whole || !card.tabs ? { card: card.id! } : { panel });
  const place: Place = $derived(
    where === "tabs" ? { into: which, at: Infinity } : { beside: which === "" ? null : which, side: where },
  );
  const canMove = $derived(what !== null && page.canMove(what, place));

  export async function open(about: Card, button: HTMLElement) {
    id = about.id!;
    whole = false;
    where = "left";
    which = cards.find((other) => other.id !== id)?.id ?? "";
    await tick();
    box.showPopover();
    const from = button.getBoundingClientRect();
    const { width, height } = box.getBoundingClientRect();
    box.style.left = `${Math.max(8, Math.min(from.right - width, innerWidth - width - 8))}px`;
    box.style.top = `${from.bottom + height + 8 > innerHeight ? Math.max(8, from.top - height - 4) : from.bottom + 4}px`;
    box.querySelector("button")?.focus();
  }

  function act(change: () => void) {
    const about = panel!;
    box.hidePopover();
    change();
    ondone(about);
  }
</script>

<div
  bind:this={box}
  popover="auto"
  role="dialog"
  aria-label="Arrange {name}"
>
  {#if card && panel}
    <div class="row">
      <button class="small" onclick={() => act(() => page.fold(card, true))}>Fold</button>
      <button class="small" onclick={() => act(() => page.fill(page.filling ? null : card))}>
        {page.filling ? "Back to its place" : "Fill the window"}
      </button>
    </div>
    {#if card.tabs}
      <div class="row">
        <button class="small" disabled={at === 0} onclick={() => act(() => page.move({ panel }, { into: card.id!, at: at - 1 }))}>← Tab earlier</button>
        <button class="small" disabled={at === card.panels.length - 1} onclick={() => act(() => page.move({ panel }, { into: card.id!, at: at + 2 }))}>Tab later →</button>
      </div>
    {/if}
    <form
      onsubmit={(event) => {
        event.preventDefault();
        if (canMove) act(() => page.move(what!, place));
      }}
    >
      <label>
        Move
        {#if card.tabs}
          <select class="small" bind:value={whole}>
            <option value={false}>{name}</option>
            <option value={true}>all {card.panels.length} tabs</option>
          </select>
        {:else}<b>{name}</b>{/if}
      </label>
      <select class="small" aria-label="Where" bind:value={where}>
        {#each Object.entries(WHERE) as [value, words] (value)}
          {#if value !== "tabs" || canShare(card)}<option {value}>{words}</option>{/if}
        {/each}
      </select>
      <select class="small" aria-label="Which pane" bind:value={which}>
        {#each others as other (other.id)}
          <option value={other.id}>{other === card ? "the other tabs here" : titleOf(other)}</option>
        {/each}
        <option value="">everything</option>
      </select>
      <button class="small" disabled={!canMove}>Move</button>
    </form>
    <p>Or drag it by its title or its dots. Double-click the title to fold it. Lines between panes can be dragged too.</p>
  {/if}
</div>

<style>
  [popover] {
    position: fixed;
    width: 17rem;
    margin: 0;
    padding: 0.75rem;
    border: 1px solid var(--line);
    border-radius: var(--button-radius);
    background: var(--surface);
    color: var(--text);
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.18);
    font-size: var(--small);
  }

  .row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
    margin-bottom: 0.5rem;
  }

  form {
    display: grid;
    gap: 0.5rem;
    margin-top: 0.75rem;
    padding-top: 0.75rem;
    border-top: 1px solid var(--line);
  }

  p {
    margin-top: 0.75rem;
    color: var(--muted);
    line-height: 1.4;
  }

  label {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  label select {
    flex: 1;
  }
</style>
