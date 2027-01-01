<script lang="ts">
  import { DOS_PROGRAMS } from "../lib/dos-programs";
  import { leftOut, sortOut } from "../lib/dos-files";
  import type { PcMachine } from "../lib/pc.svelte";

  /** `onstart` is called when a program has started, so that its screen gets the keyboard. */
  let { machine, onstart }: { machine: PcMachine; onstart: () => void } = $props();

  const id = $props.id();
  /** What to type after the program's name next time. */
  // svelte-ignore state_referenced_locally
  let typed = $state(machine.typed);

  const files = $derived(machine.files);
  const gone = $derived(machine.gone);
  const missing = $derived(machine.missing);
  const hint = $derived(DOS_PROGRAMS.find((it) => it.id === machine.id)?.arguments ?? "");

  function run(name: string, after: string) {
    machine.tryToRun(name, after);
    if (!machine.problem) {
      typed = after;
      onstart();
    }
  }

  async function add(event: Event & { currentTarget: HTMLInputElement }) {
    const input = event.currentTarget;
    const chosen = Array.from(input.files ?? [], (file) => ({ path: file.name, file }));
    input.value = "";
    const { files, others } = sortOut(chosen, machine.api.dosName);
    for (const { name, file } of files) machine.addFile(name, new Uint8Array(await file.arrayBuffer()));
    machine.note = leftOut(others);
  }

  function download(name: string) {
    const bytes = machine.computer.readFile(name);
    if (!bytes) return;
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([bytes as BlobPart]));
    link.download = name;
    link.click();
    // Not at once, as some browsers only begin to read it after this.
    setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
    machine.took(name);
  }

  const size = (bytes: number) => (bytes < 10_000 ? `${bytes.toLocaleString("en-US")} bytes` : `${Math.round(bytes / 1024).toLocaleString("en-US")} KB`);
</script>

<section class="files" aria-label="Files">
  <div role="alert">
    {#if machine.ending}
      <p class="ending">
        <span>{machine.ending}</span>
        <button class="small" onclick={() => (machine.restart(), onstart())}>Start again</button>
      </p>
    {/if}
  </div>

  <form
    onsubmit={(event) => {
      event.preventDefault();
      run(machine.name, typed.trim());
    }}
  >
    <label for="{id}-typed">C:\&gt;{machine.name}</label>
    <input
      id="{id}-typed"
      class="small"
      aria-label="What to type after {machine.name}"
      bind:value={typed}
      placeholder={hint}
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
    />
    <button class="small">Run again</button>
  </form>

  <div class="heading">
    <h2>Files</h2>
    <p>The program works on copies. They stay in this page until you close it or start something else.</p>
  </div>
  <ul>
    {#each files as file (file.name)}
      <li>
        <span class="name">{file.name}</span>
        <span class="size">{size(file.length)}</span>
        <span class="state">{file.is_changed ? (file.is_given ? "Changed" : "New") : ""}</span>
        <span class="does">
          {#if machine.canRun(file) && file.name !== machine.name}
            <button class="small" aria-label="Run {file.name}" onclick={() => run(file.name, "")}>Run</button>
          {/if}
          <button class="small" aria-label="Download {file.name}" onclick={() => download(file.name)}>Download</button>
        </span>
      </li>
    {/each}
  </ul>
  {#if gone.length > 0}<p class="about">Deleted by the program: {gone.join(", ")}.</p>{/if}
  {#if machine.note}<p class="about" role="status">{machine.note}</p>{/if}
  {#if missing.length > 0}
    <p class="about">It tried to use hardware that isn't here: {missing.join(", ")}. Many programs go on without it.</p>
  {/if}
  <label class="button small">
    Add files
    <input class="unseen" type="file" multiple onchange={add} />
  </label>
</section>

<style>
  .files {
    display: grid;
    /* No wider than its box, whatever is in it. */
    grid-template-columns: minmax(0, 1fr);
    gap: 0.5rem;
    padding: 0.75rem 1.125rem;
    font-size: var(--small);
  }

  .ending {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem 1rem;
    margin-bottom: 0.25rem;
    color: var(--accent);
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .ending button {
    flex: none;
    font-weight: 400;
  }

  /* The line that starts it, as at a DOS prompt. */
  form {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  form label,
  form input,
  .name {
    font-family: var(--mono);
  }

  form input {
    flex: 1;
  }

  .heading {
    margin: 0.25rem 0 0;
  }

  ul {
    max-height: 14rem;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(7.5rem, 1fr) 6.5rem 4.5rem minmax(9.5rem, auto);
    align-items: center;
    gap: 0 0.75rem;
    min-height: 2.375rem;
  }

  li + li {
    border-top: 1px solid var(--line);
  }

  .size {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .state {
    color: var(--accent);
    font-weight: 600;
  }

  .does {
    display: flex;
    justify-content: end;
    gap: 0.375rem;
  }

  .about {
    color: var(--muted);
    overflow-wrap: anywhere;
  }

  .button {
    position: relative;
    justify-self: start;
  }

  @media (max-width: 34rem) {
    li {
      grid-template-columns: 1fr auto;
      padding: 0.375rem 0;
    }

    .size {
      grid-row: 2;
      text-align: left;
    }

    .state {
      grid-row: 1;
      grid-column: 2;
      text-align: right;
    }
  }
</style>
