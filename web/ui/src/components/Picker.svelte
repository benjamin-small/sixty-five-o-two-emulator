<script lang="ts">
  import { programs } from "emu6502-wasm";
  import type { Desk } from "../lib/desk.svelte";
  import { DOS_PROGRAMS, type Listed } from "../lib/dos-programs";
  import type { RomName } from "../lib/machine.svelte";
  import Dialog from "./Dialog.svelte";

  let { desk, onstart }: { desk: Desk; onstart: () => void } = $props();

  /** Desks keep theirs for good. */
  // svelte-ignore state_referenced_locally
  const { machine } = desk;

  let dialog: Dialog;

  const ROMS: { name: RomName; title: string; size: string }[] = [
    { name: "kernal", title: "KERNAL", size: "8K" },
    { name: "basic", title: "BASIC", size: "8K" },
    { name: "characters", title: "Characters", size: "4K" },
  ];

  const id = $props.id();
  const LISTS = [
    { computer: "c64", title: "Commodore 64" },
    { computer: "nes", title: "Nintendo Entertainment System" },
  ] as const;

  export function open() {
    machine.problem = desk.problem = "";
    dialog.open();
  }

  export function close() {
    dialog.close();
  }

  function started() {
    dialog.close();
    onstart();
  }

  /** Start something on the C64 or NES, in place of a PC if one is on. */
  function start(run: () => void) {
    desk.leave(() => {
      run();
      desk.showMachine();
      started();
    });
  }

  function startListed(listed: Listed) {
    desk.leave(async () => {
      if (await desk.startListed(listed)) started();
    });
  }

  // Some browsers on phones can't choose a folder.
  const canChooseFolders = "webkitdirectory" in HTMLInputElement.prototype;

  function openDos(event: Event & { currentTarget: HTMLInputElement }) {
    const input = event.currentTarget;
    const chosen = Array.from(input.files ?? [], (file) => ({ path: file.webkitRelativePath || file.name, file }));
    input.value = "";
    if (chosen.length === 0) return;
    desk.leave(async () => {
      if (await desk.openFiles(chosen)) started();
    });
  }

  /** The file someone chose. Forgets it, so the same one can be chosen again. */
  function takeFile(event: Event & { currentTarget: HTMLInputElement }): File | undefined {
    const file = event.currentTarget.files?.[0];
    event.currentTarget.value = "";
    return file;
  }

  function openFile(event: Event & { currentTarget: HTMLInputElement }) {
    const file = takeFile(event);
    if (!file) return;
    desk.leave(async () => {
      if (!(await machine.openFile(file))) return;
      desk.showMachine();
      started();
    });
  }

  function useRom(name: RomName, event: Event & { currentTarget: HTMLInputElement }) {
    const file = takeFile(event);
    if (file) machine.useRom(name, file);
  }
</script>

<Dialog bind:this={dialog} title="Choose what runs">
  {#each LISTS as { computer, title } (computer)}
    <h3 id="{id}-{computer}">{title}</h3>
    <ul aria-labelledby="{id}-{computer}">
      {#each programs().filter((it) => it.computer === computer) as program (program.id)}
        <li>
          <button class="choice" onclick={() => start(() => machine.start(program))}>
            <strong>{program.name}</strong>
            <span>{program.description}</span>
          </button>
        </li>
      {/each}
      {#if computer === "c64"}
        <li>
          <button class="choice" onclick={() => start(() => machine.startAtPrompt())}>
            <strong>C64 prompt</strong>
            <span>The C64 as it starts up, for use with your own ROMs. To write programs, choose BASIC.</span>
          </button>
        </li>
      {/if}
    </ul>
  {/each}

  <h3 id="{id}-pc">PC with DOS</h3>
  <ul aria-labelledby="{id}-pc">
    {#each DOS_PROGRAMS as listed (listed.id)}
      <li>
        <button class="choice" onclick={() => startListed(listed)}>
          <strong>{listed.title}</strong>
          <span>{listed.description}</span>
        </button>
      </li>
    {/each}
  </ul>

  <div class="own">
    <label class="button">
      Open a .prg file or .nes cartridge
      <input class="unseen" type="file" accept=".prg,.nes" onchange={openFile} />
    </label>
    <p>Or drop one anywhere on the page. Files stay on your computer. C64 programs that load more from a disk, or were made for American C64s, may not work.</p>
  </div>

  <div class="own">
    <div class="ways">
      <label class="button">
        Open a DOS program
        <input class="unseen" type="file" multiple onchange={openDos} />
      </label>
      {#if canChooseFolders}
        <label class="button">
          Open its folder
          <input class="unseen" type="file" webkitdirectory onchange={openDos} />
        </label>
      {/if}
    </div>
    <p>Choose a .COM or .EXE along with every file it needs, or the folder they are in. Programs for Windows or a 32-bit PC don't run here yet, and there is no sound.</p>
  </div>

  {#if desk.opening}<p role="status">Getting {desk.opening} ready…</p>{/if}
  {#if desk.problem || machine.problem}<p class="problem" role="alert">{desk.problem || machine.problem}</p>{/if}

  {#if machine.is("c64") && !desk.pc}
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
  {/if}
</Dialog>

<style>
  h3 {
    margin: 0 0 -0.5rem;
    font-size: 1rem;
    font-weight: 600;
  }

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

  .ways {
    display: grid;
    gap: 0.375rem;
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
