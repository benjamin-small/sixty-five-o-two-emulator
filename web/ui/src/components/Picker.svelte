<script lang="ts">
  import { programs } from "emu6502-wasm";
  import type { Machine, RomName } from "../lib/machine.svelte";
  import Dialog from "./Dialog.svelte";

  let { machine, onstart }: { machine: Machine; onstart: () => void } = $props();

  let dialog: Dialog;

  const ROMS: { name: RomName; title: string; size: string }[] = [
    { name: "kernal", title: "KERNAL", size: "8K" },
    { name: "basic", title: "BASIC", size: "8K" },
    { name: "characters", title: "Characters", size: "4K" },
  ];

  export function open() {
    machine.problem = "";
    dialog.open();
  }

  export function close() {
    dialog.close();
  }

  function started() {
    dialog.close();
    onstart();
  }

  /** The file someone chose. Forgets it, so the same one can be chosen again. */
  function takeFile(event: Event & { currentTarget: HTMLInputElement }): File | undefined {
    const file = event.currentTarget.files?.[0];
    event.currentTarget.value = "";
    return file;
  }

  async function openFile(event: Event & { currentTarget: HTMLInputElement }) {
    const file = takeFile(event);
    if (file && (await machine.openFile(file))) started();
  }

  function useRom(name: RomName, event: Event & { currentTarget: HTMLInputElement }) {
    const file = takeFile(event);
    if (file) machine.useRom(name, file);
  }
</script>

<Dialog bind:this={dialog} title="Choose what runs">
  <ul>
    {#each programs() as program (program.id)}
      <li>
        <button class="choice" onclick={() => (machine.start(program), started())}>
          <strong>{program.name}</strong>
          <span>{program.description}</span>
        </button>
      </li>
    {/each}
    <li>
      <button class="choice" onclick={() => (machine.startAtPrompt(), started())}>
        <strong>C64 prompt</strong>
        <span>The C64 as it starts up, for use with your own ROMs. To write programs, choose BASIC.</span>
      </button>
    </li>
  </ul>

  <div class="own">
    <label class="button">
      Open a .prg file
      <input class="unseen" type="file" accept=".prg" onchange={openFile} />
    </label>
    <p>Or drop one anywhere on the page. Files stay on your computer. Programs that use sprites, bitmap graphics or sound won't work fully yet.</p>
  </div>

  {#if machine.problem}<p class="problem" role="alert">{machine.problem}</p>{/if}

  <details>
    <summary>Use your own C64 ROMs</summary>
    <p>The page comes with free replacements for Commodore's system software. If you have the originals, you can use them instead. Changing one restarts the C64.</p>
    <ul class="roms">
      {#each ROMS as { name, title, size } (name)}
        <li>
          <span>{title}, {size}</span>
          <span class="file">{machine.romNames[name] ?? "Built in"}</span>
          <label class="button">
            Choose
            <input class="unseen" type="file" aria-label="Choose a {title} file" onchange={(event) => useRom(name, event)} />
          </label>
        </li>
      {/each}
    </ul>
    {#if machine.romsWaiting}
      <p class="problem" role="status">The C64 can't start with these yet, so it carries on with the ones it had. Choose the others that go with them, or go back to the built-in ones.</p>
    {/if}
    {#if Object.keys(machine.romNames).length > 0}
      <button onclick={() => machine.useBundledRoms()}>Go back to the built-in ROMs</button>
    {/if}
  </details>
</Dialog>

<style>
  ul {
    display: grid;
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .choice {
    display: grid;
    justify-content: start;
    gap: 0;
    width: 100%;
    padding: 0.625rem 0.875rem;
    text-align: left;
  }

  strong {
    font-weight: 600;
  }

  .choice span,
  p,
  .file {
    color: var(--muted);
    font-size: var(--small);
  }

  .own {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: center;
    gap: 0.5rem 1rem;
  }

  .button {
    position: relative;
    gap: 0;
    white-space: nowrap;
  }

  .problem {
    color: var(--accent);
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  summary {
    cursor: pointer;
  }

  details > :global(* + *) {
    margin-top: 0.75rem;
  }

  .roms li {
    display: grid;
    grid-template-columns: 8.5rem 1fr auto;
    align-items: center;
    gap: 0.5rem;
  }

  .file {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 30rem) {
    .own {
      grid-template-columns: 1fr;
    }

    .roms li {
      grid-template-columns: 1fr auto;
    }

    .roms .file {
      grid-row: 2;
    }

    .roms .button {
      grid-row: 1 / 3;
      grid-column: 2;
    }
  }
</style>
