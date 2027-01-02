<script lang="ts">
  import { describeMaker } from "../lib/breakpoints";
  import { type About, NES_VOICES } from "../lib/chips";
  import { hex2, hex4 } from "../lib/hex";
  import type { Machine } from "../lib/machine.svelte";
  import type { Page } from "../lib/page.svelte";
  import { LOWEST_HEARD, type Order } from "../lib/notes";
  import { describeVoices, describeWrites, writesOf } from "../lib/sound-chip";
  import { lineUp, outline } from "../lib/waves";
  import Named from "./Named.svelte";
  import NoteCurve from "./NoteCurve.svelte";
  import SoundFilter from "./SoundFilter.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const computer = $derived(machine.computer);
  const isC64 = $derived(machine.is("c64"));
  /** How many cycles apart the levels are that waves are drawn from. */
  const APART = 16;
  /** Every wave is this much of a second wide, so that a higher note has more of them. */
  const PART = 60;
  /** So slow that people can follow the chip along a wave, in cycles a second. */
  const FOLLOWED = 1000;
  /** How many writes to list while they fly by. */
  const FEW = 12;
  const LOUDEST = 15;
  /** How many of the voices are only there with an MMC5. Their names are longer. */
  const MMC5_VOICES = 3;
  /** What gives an NES's voices their waves and their volumes. The triangle's is always the same. The last three are an MMC5's. */
  const OWN: About[] = [{ id: "mmc5/pulse", at: 0x5000 }, { id: "mmc5/pulse", at: 0x5004 }];
  const WAVES: About[] = [{ id: "nes/4000", at: 0x4000 }, { id: "nes/4000", at: 0x4004 }, { id: "nes/triangle" }, { id: "nes/400e" }, { id: "nes/4010" }, ...OWN, { id: "mmc5/recording", at: 0x5011 }];
  const VOLUMES: About[] = [{ id: "nes/4000", at: 0x4000 }, { id: "nes/4000", at: 0x4004 }, { id: "nes/4008" }, { id: "nes/400c" }, { id: "nes/4011" }, ...OWN];

  const length = $derived(Math.round(computer.cyclesPerSecond / PART / APART));
  const showsNow = $derived(!machine.running || machine.speed <= FOLLOWED);

  /** The curve of a C64's note is slow enough to follow at any speed. */
  const marks = $derived(isC64 ? (showsNow ? "The marks are" : "The dot is") : showsNow ? "The line is" : "");

  const voices = $derived.by(() => {
    machine.steady;
    // Nobody hears a lower one, and it would take long to come round.
    const pitches = computer.notes.map(({ hertz }) => Math.max(hertz ?? Infinity, LOWEST_HEARD));
    const longest = computer.cyclesPerSecond / Math.min(...pitches);
    const waves = computer.wavesAhead(APART, length + Math.ceil(longest / APART) + 2);
    const { muted } = machine;
    return describeVoices(computer).map((voice, index) => {
      // Only a note comes round again.
      const { levels, now } = voice.pitch ? lineUp(waves[index], length) : { levels: waves[index].subarray(0, length), now: null };
      const { highest } = machine.voices[index];
      return { ...voice, highest, path: outline(levels, highest), now, isMuted: muted[index], isAlone: machine.hearsOnly(index) };
    });
  });

  const orders = $derived.by(() => {
    machine.steady;
    const writes = writesOf(computer);
    return describeWrites(machine.running ? writes.slice(-FEW - 1) : writes).slice(0, machine.running ? FEW : undefined);
  });
  function goTo({ write: { instruction, instruction_bank: bank } }: Order) {
    if (instruction !== null) page.goToCode(instruction, bank);
  }
</script>

{#snippet order({ write, words }: Order)}
  <span class="written">{hex4(write.address)} <b>{hex2(write.value)}</b></span>
  <span class="told">{words}</span>
  <span class="by">by {describeMaker(machine, write)}</span>
{/snippet}

<section class={["panel", { brief: page.view === "inside" }]} aria-label="Sound">
  <div class="heading">
    <h2 data-explain="debugger/sound">Sound</h2>
    <p>Each wave: 1/{PART} second{marks ? `. ${marks} now` : ""}</p>
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="scrolls" role="group" aria-label="What each voice plays" tabindex="0">
    <ul class={{ long: voices.length > NES_VOICES.length - MMC5_VOICES }}>
      {#each voices as { name, note, pitch, volume, level, words, highest, path, now, isMuted, isAlone, isSilent }, index (name)}
        <li class={["voice", { muted: isMuted, silent: isSilent, curved: isC64 }]} aria-label={name}>
          <h3><Named {name} about={{ id: isC64 ? "c64/voice" : NES_VOICES[index] }} /></h3>
          <p class="note">
            <b>{note}</b> <span class={{ pitch: note }}>{pitch}</span>
            {#if volume}<span class="volume-text">volume {volume}</span>{/if}
            {#if level}<span class="volume-text">level {level}</span>{/if}
          </p>
          {#snippet wave()}
            <svg class="wave" viewBox="0 {-highest * 0.08} {length} {highest * 1.16}" preserveAspectRatio="none" role="img" aria-label="Its wave">
              <path d={path} />
              {#if showsNow && now !== null}<line x1={now} x2={now} y1={-highest * 0.08} y2={highest * 1.08} />{/if}
            </svg>
          {/snippet}
          <button class="picture" aria-label="About its wave" data-explain={isC64 ? "c64/wave" : WAVES[index].id} data-at={isC64 ? undefined : WAVES[index].at} data-opens>{@render wave()}</button>
          {#if isC64}
            <NoteCurve {machine} voice={index} />
          {:else if volume !== null}
            <button class="volume" aria-label="About its volume" data-explain={VOLUMES[index].id} data-at={VOLUMES[index].at} data-opens>
              {#each { length: LOUDEST }, step}<i class={{ on: step < volume }}></i>{/each}
            </button>
          {/if}
          <span class="buttons">
            <button class="small" aria-pressed={isMuted} aria-label="Mute {name}" title="Mute" onclick={() => machine.mute(index, !isMuted)}>
              <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
                <path d="M2.5 6v4H5l3.5 3V3L5 6Z M11 6l3.5 4 M14.5 6 11 10" />
              </svg>
              <span class="label">Mute</span>
            </button>
            <button class="small" aria-pressed={isAlone} aria-label="Only this, {name}" title="Only this" onclick={() => machine.hearOnly(index)}>
              <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
                <path d="M3 10V8a5 5 0 0 1 10 0v2 M3 9.5h2V13H3.5L3 12.5Z M13 9.5h-2V13h1.5l.5-.5Z" />
              </svg>
              <span class="label">Only this</span>
            </button>
          </span>
          <p class="words">{isMuted ? "Muted. " : ""}{words}</p>
        </li>
      {/each}
    </ul>
    {#if isC64}<SoundFilter {machine} />{/if}
    <h3 id="writes">Latest writes</h3>
    <p class="about">What the chip was told, latest first</p>
    <ol aria-labelledby="writes">
      {#each orders as it, index (index)}
        <li>
          {#if it.write.instruction === null}
            <button class="order" data-explain="sound" data-at={it.write.address} data-explain-row data-opens>{@render order(it)}</button>
          {:else}
            <button class="order" data-explain="sound" data-at={it.write.address} data-explain-row data-does="Click to show the instruction that did it" onclick={() => goTo(it)}>
              {@render order(it)}
            </button>
          {/if}
        </li>
      {:else}
        <li class="about">None yet. They show up here as they happen.</li>
      {/each}
    </ol>
  </div>
</section>

<style>
  .scrolls {
    container-type: inline-size;
  }

  h3 {
    margin: 0;
    font-size: inherit;
    font-weight: 600;
  }

  ul,
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .long {
    --longer: 1rem;
  }

  .voice {
    display: grid;
    grid-template: "name note buttons" "wave wave wave" "words words words" / auto 1fr auto;
    align-items: center;
    gap: 0.125rem 0.625rem;
    margin-bottom: 0.625rem;
  }

  /* A C64's notes also have a curve beside the wave. */
  .curved {
    grid-template: "name note buttons" "wave wave curve" "words words words" / auto 1fr 6.5rem;
  }

  .voice h3 {
    grid-area: name;
  }

  .note {
    grid-area: note;
    /* If it doesn't all fit, the volume at its end goes, and the row stays as high. The wave shows that too. */
    height: 1lh;
    overflow: hidden;
    font-variant-numeric: tabular-nums;
  }

  .note > * {
    white-space: nowrap;
  }

  .picture {
    display: block;
    grid-area: wave;
    width: 100%;
    height: 1.75rem;
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 4px;
  }

  .wave {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: 4px;
    background: var(--sunken);
  }

  .wave * {
    fill: none;
    stroke: var(--read);
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }

  .wave line {
    stroke: var(--written);
    stroke-width: 2;
  }

  .muted .wave path {
    stroke: var(--muted);
    stroke-dasharray: 3 3;
  }

  .silent .words,
  .muted .words {
    color: var(--muted);
  }

  .volume {
    display: none;
    grid-area: volume;
    align-items: stretch;
    gap: 1px;
    height: 1.5rem;
    min-height: 0;
    padding: 0.375rem 0;
    border: 0;
    border-radius: 1px;
    background: none;
  }

  .volume i {
    flex: 1;
    border-radius: 1px;
    background: var(--sunken);
    box-shadow: inset 0 0 0 1px var(--line);
  }

  .volume .on {
    background: var(--read);
    box-shadow: none;
  }

  .muted .on {
    background: var(--muted);
  }

  .words {
    grid-area: words;
    /* Room for as many lines as it nearly always needs, so that the buttons further down don't move while someone presses them. */
    min-height: calc(2 * 1.35em);
    line-height: 1.35;
  }

  .buttons {
    display: flex;
    grid-area: buttons;
    gap: 0.25rem;
  }

  .buttons button {
    min-height: 1.5rem;
    padding: 0 0.375rem;
  }

  .buttons svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .label {
    display: none;
  }

  .about,
  .by {
    color: var(--muted);
  }

  .order {
    display: grid;
    grid-template: "written told" ". by" / 4.5rem 1fr;
    justify-items: start;
    gap: 0 0.625rem;
    width: 100%;
    min-height: var(--row);
    padding: 0.125rem 0;
    border: 0;
    border-radius: 5px;
    background: none;
    font-size: var(--small);
    line-height: 1.35;
    text-align: left;
  }

  .written {
    grid-area: written;
  }

  .told {
    grid-area: told;
  }

  .by {
    grid-area: by;
  }

  .written,
  .by {
    font-family: var(--mono);
    font-size: 0.8125rem;
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  .volume-text {
    margin-left: 0.375rem;
    color: var(--muted);
  }

  /* Inside has little height for it, so only what fits on one line. Chips, beside it, has the words. */
  @container (max-width: 32.99rem) {
    :global(.wide) .brief .voice {
      grid-template: "name wave note buttons" / calc(4.25rem + var(--longer, 0rem)) 1fr minmax(1.75rem, auto) auto;
      margin-bottom: 0.25rem;
    }

    :global(.wide) .brief .curved {
      grid-template: "name wave curve note buttons" / 3.75rem 1fr 4rem minmax(1.75rem, auto) auto;
    }

    :global(.wide) .brief .picture {
      height: 1.5rem;
    }

    :global(.wide) .brief :is(.words, .pitch, .volume-text) {
      display: none;
    }
  }

  @container (max-width: 32.99rem) {
    .words {
      min-height: calc(3 * 1.35em);
    }
  }

  /* Room for the volume too, and the buttons in words. */
  @container (min-width: 33rem) {
    .voice {
      grid-template: "name wave note volume buttons" ". words words words words" / calc(4.5rem + var(--longer, 0rem)) 1fr 5.75rem 4rem auto;
      margin-bottom: 0.25rem;
    }

    .curved {
      grid-template: "name wave curve note buttons" ". words words words words" / 4.5rem 1fr 6.5rem 5.75rem auto;
    }

    .picture {
      height: 1.5rem;
    }

    .volume {
      display: flex;
    }

    /* Still there for people who can't see the bars. */
    .volume-text {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }

    .label {
      display: inline;
    }

    .buttons svg {
      display: none;
    }

    .order {
      grid-template: "written told by" / 4.5rem 1fr auto;
    }
  }

  @media (any-pointer: coarse) {
    .buttons button {
      min-width: 2.5rem;
      min-height: 2.5rem;
    }

    .order {
      min-height: 2.5rem;
      align-content: center;
    }
  }
</style>
