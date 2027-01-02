<script lang="ts">
  import { describeMaker } from "../lib/breakpoints";
  import { describeChip, findChoices, mapChips, sizeInWords, viewsOf, type ChipMap, type Window } from "../lib/cartridge";
  import { hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import Named from "./Named.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const nes = $derived(machine.nes!);
  /** Up to this many banks go side by side, joined to where they show. */
  const ONE_ROW = 32;
  /** Narrower than this, a bank has no room for its number. */
  const ROOM = 20;
  let width = $state(0);

  /** Each side of the console, with what it sees of the cartridge. */
  const sides = $derived.by(() => {
    machine.look;
    machine.steady;
    const { switches } = nes;
    return viewsOf(nes).map(({ who, sees, windows, others }) => ({
      who: `${who} ${sees}`,
      others: others.length,
      chips: mapChips(nes, windows, switches, others)
        // Most have it in one place only, which is said below.
        .filter(({ chip, windows }) => chip !== "ProgramRam" || windows.some(({ start }) => start >= 0x8000))
        // The program comes before memory that is among it.
        .sort((one, other) => Number(one.chip === "ProgramRam") - Number(other.chip === "ProgramRam"))
        .map((map) => ({ ...map, map, oneRow: map.banks.length <= ONE_ROW })),
    }));
  });

  const choices = $derived.by(() => {
    machine.look;
    machine.steady;
    return findChoices(nes);
  });

  const chip = $derived.by(() => {
    machine.look;
    machine.steady;
    return describeChip(nes);
  });

  const switches = $derived.by(() => {
    machine.steady;
    return nes.switches.reverse();
  });

  const extra = $derived.by(() => {
    machine.steady;
    return nes.chipSizes.ProgramRam;
  });

  const NAMES = {
    ProgramRom: "Program ROM", ProgramRam: "Program RAM", PictureRom: "Picture ROM", PictureRam: "Picture RAM",
  } as const;

  const EXPLAINED = { ProgramRom: "nes/cartridge-program", ProgramRam: "nes/cartridge-memory", PictureRom: "nes/picture-rom", PictureRam: "nes/picture-ram" } as const;

  /** The space each window looks through, from corner to corner, in percent. */
  function beam({ banks, bankSize }: ChipMap, windows: number, index: number, { offset }: Window) {
    const bank = offset / bankSize;
    const [top, bottom] = [100 / windows, 100 / banks.length];
    return `${index * top},0 ${(index + 1) * top},0 ${(bank + 1) * bottom},100 ${bank * bottom},100`;
  }

  /** Where a bank shows, if it does. */
  const windowOf = ({ bankSize, windows }: ChipMap, number: number) => windows.find(({ offset }) => offset === number * bankSize);

  function goToBank(map: ChipMap, number: number) {
    const { chip, bankSize } = map;
    if (chip === "ProgramRom") page.goToBank(number);
    else if (chip === "ProgramRam") page.showByte(windowOf(map, number)!.start);
    else page.showShapes({ chip, offset: number * bankSize, size: bankSize });
  }

  function goToWindow(map: ChipMap, { start, offset }: Window) {
    if (map.chip === "ProgramRom") page.goToCode(start);
    // The same memory can be in view at several places.
    else if (map.chip === "ProgramRam") page.showByte(start);
    else goToBank(map, offset / map.bankSize);
  }
</script>

<section class="panel" aria-label="Cartridge">
  {#if machine.lookingAt !== null}
    <p class="looking" role="status">
      You are looking at bank {machine.lookingAt}. The game gets its own back when it goes on.
      <button class="small" onclick={() => machine.lookAway()}>Put it back</button>
    </p>
  {/if}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="scrolls" role="group" aria-label="What is in the cartridge" tabindex="0">
    {#each sides as { who, chips, others }, side (who)}
      {#each chips as { map, oneRow, chip, bankSize, banks, windows }, place (chip)}
        <div class="top">
          <h3>{who}</h3>
          {#if side === 0 && place === 0}<button class="explains address" data-explain="board" data-opens>{nes.boardName} board</button>{/if}
        </div>
        <div class="map" bind:clientWidth={width}>
          <div class="windows">
            {#each windows as window (window.start)}
              <button
                class={["window", { fresh: window.isFresh }]}
                data-explain="bank"
                data-chip={chip}
                data-start={window.start}
                data-does="Click to show it"
                onclick={() => goToWindow(map, window)}
              >
                <span class="address">{hex4(window.start)}</span>
                <span>{width / windows.length > 5 * ROOM ? "bank " : ""}{window.bank}</span>
              </button>
            {/each}
          </div>
          {#if windows.length === 0}
            <p class="about">Nothing from here</p>
          {:else if oneRow}
            <svg class="beams" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
              {#each windows as window, index (window.start)}
                <polygon class={{ fresh: window.isFresh }} points={beam(map, windows.length, index, window)} />
              {/each}
            </svg>
          {/if}
          <div class="banks" style:--across={oneRow ? banks.length : ONE_ROW}>
            {#each banks as { number, use } (number)}
              <button
                class={["bank", use]}
                aria-label="Bank {number}{use === 'now' ? ', showing' : ''}"
                data-explain="bank"
                data-chip={chip}
                data-number={number}
                data-does={chip === "ProgramRam" && use !== "now" ? undefined : "Click to show it"}
                aria-disabled={chip === "ProgramRam" && use !== "now"}
                onclick={() => (chip !== "ProgramRam" || use === "now") && goToBank(map, number)}>{width / (oneRow ? banks.length : ONE_ROW) >= ROOM ? number : ""}</button>
            {/each}
          </div>
          <p class="about">
            <button class="explains" data-explain={EXPLAINED[chip]} data-opens>{NAMES[chip]}, {sizeInWords(banks.length * bankSize)}{banks.length > 1 ? ` in ${banks.length} banks of ${sizeInWords(bankSize)}` : ""}</button>
          </p>
          {#if others > 0}
            <p class="about"><button class="explains" data-explain="mmc5/tiles" data-opens>The chip itself picks {others} {others === 1 ? "piece" : "pieces"} of 4 KB for the picture</button></p>
          {/if}
        </div>
        {#if side === 1 && choices.length > 0}
          <h3 id="choices"><button class="explains" data-explain="mmc2/shapes" data-opens>The picture picks</button></h3>
          <ul class="choices" aria-labelledby="choices">
            {#each choices as { start, banks, picked } (start)}
              <li>
                <span class="address">{hex4(start)}</span>
                {#each banks as bank, which (which)}
                  <button
                    class={{ now: which === picked }}
                    aria-label="Bank {bank}{which === picked ? ', showing' : ''}"
                    data-explain="bank"
                    data-chip={chip}
                    data-number={bank}
                    data-does="Click to show it"
                    onclick={() => goToBank(map, bank)}>bank {bank}</button>
                  <span class="address">after shape {["FD", "FE"][which]}</span>
                {/each}
              </li>
            {/each}
          </ul>
        {/if}
      {/each}
    {/each}
    {#if extra > 0}
      <p class="about" data-explain={machine.keepsMemory === null ? "nes/cartridge-memory" : "nes/saved-memory"}>
        <button class="link" onclick={() => page.showByte(0x6000)}>Memory at 6000</button>, {sizeInWords(extra)}{#if machine.keepsMemory}. Its battery is your browser, which keeps it for next time{:else if machine.keepsMemory === false}. Its battery would keep it, but this browser won't{/if}
      </p>
    {/if}
    {#if chip.length > 0}
      <h3 id="chip">The chip itself</h3>
      <dl aria-labelledby="chip">
        {#each chip as { name, about, text } (name)}
          <dt><Named {name} {about} /></dt>
          <dd>{text}</dd>
        {/each}
      </dl>
    {/if}
    <h3 id="switches">Latest switches</h3>
    <ol aria-labelledby="switches">
      {#each switches as it, index (index)}
        <li>
          <button data-explain="nes/bank" data-explain-row data-does="Click to show the instruction that did it" onclick={() => page.goToCode(it.instruction, it.instruction_bank)}>
            <span class="address">{hex4(it.window.start)}</span>
            <span>{it.from_chip === it.window.chip ? "" : `${NAMES[it.from_chip]} `}{it.from} to {it.from_chip === it.window.chip ? "" : `${NAMES[it.window.chip]} `}{it.window.bank}</span>
            <span class="address">by {describeMaker(machine, it)}</span>
          </button>
        </li>
      {:else}
        <li class="about">None yet. {nes.boardName === "NROM" ? "This board can't." : "They show up here as they happen."}</li>
      {/each}
    </ol>
  </div>
</section>

<style>
  h3 {
    margin: 0 0 0.25rem;
    font-size: inherit;
    font-weight: 600;
  }

  .map {
    margin-bottom: 0.75rem;
  }

  .windows {
    display: flex;
    gap: 2px;
  }

  .map button:not(.explains) {
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    padding: 0;
    border-radius: 4px;
    font-family: var(--mono);
    font-size: 0.8125rem;
    line-height: 1.25rem;
  }

  .window {
    flex: 1 1 0;
    flex-wrap: wrap;
    gap: 0 0.5rem;
    border-color: color-mix(in srgb, var(--read) 55%, var(--line));
    transition: none;
  }

  .address,
  .about {
    color: var(--muted);
  }

  /* What joins a window to its bank. */
  .beams {
    display: block;
    width: 100%;
    height: 1.75rem;
  }

  polygon {
    fill: color-mix(in srgb, var(--read) 22%, transparent);
  }

  .fresh {
    border-color: var(--written);
    background: color-mix(in srgb, var(--written) 25%, transparent);
  }

  polygon.fresh {
    fill: color-mix(in srgb, var(--written) 45%, transparent);
  }

  .banks {
    display: grid;
    grid-template-columns: repeat(var(--across), minmax(0, 1fr));
    gap: 1px 0;
  }

  .windows + .banks {
    margin-top: 0.375rem;
  }

  .map .bank {
    height: 1.5rem;
    border-width: 1px 1px 1px 0;
    border-radius: 0;
    background: var(--sunken);
    color: var(--muted);
  }

  .map .bank:first-child {
    border-left-width: 1px;
  }

  .map .now {
    background: color-mix(in srgb, var(--read) 38%, var(--surface));
    color: var(--text);
    font-weight: 600;
  }

  .map .lately {
    background: color-mix(in srgb, var(--read) 18%, var(--surface));
  }

  .map .about {
    margin-top: 0.125rem;
  }

  .about {
    margin-bottom: 0.625rem;
  }

  .link {
    display: inline;
    min-height: 0;
    padding: 0;
    border: 0;
    background: none;
    font-size: inherit;
    text-decoration: underline;
    text-decoration-color: var(--line);
    text-underline-offset: 0.2em;
  }

  .top {
    display: flex;
    justify-content: space-between;
  }

  .looking {
    margin-bottom: 0.375rem;
    font-size: var(--small);
    color: var(--written);
  }

  .looking button {
    margin-left: 0.25rem;
    min-height: 1.5rem;
  }

  ol,
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  dl {
    display: grid;
    grid-template-columns: 5.5rem 1fr;
    gap: 0 0.75rem;
    margin: 0 0 0.75rem;
  }

  dt {
    color: var(--muted);
  }

  dd {
    margin: 0;
    font-variant-numeric: tabular-nums;
  }

  .choices {
    margin-bottom: 0.75rem;
    font-family: var(--mono);
    font-size: var(--small);
  }

  .choices li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.125rem 0.5rem;
  }

  .choices button {
    min-height: 1.5rem;
    padding: 0 0.375rem;
    border-radius: 4px;
    font: inherit;
  }

  .choices .now {
    background: color-mix(in srgb, var(--read) 38%, var(--surface));
    font-weight: 600;
  }

  ol button {
    justify-content: start;
    gap: 0.75rem;
    width: 100%;
    min-height: 0;
    height: var(--row);
    padding: 0;
    border: 0;
    border-radius: 5px;
    background: none;
    font-family: var(--mono);
    font-size: var(--small);
    white-space: nowrap;
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  @media (any-pointer: coarse) {
    ol button,
    .choices button,
    .map .bank {
      height: 2rem;
    }

    .window {
      padding: 0.375rem 0;
    }
  }
</style>
