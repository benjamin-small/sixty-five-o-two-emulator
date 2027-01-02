<!-- Where people name addresses and write about them, and the list of all they did. -->
<script lang="ts">
  import type { Note } from "emu6502-wasm";
  import { tick, untrack } from "svelte";
  import type { Machine } from "../lib/machine.svelte";
  import { placeOf } from "../lib/names";
  import { placeName, undo } from "../lib/notebook";
  import type { Noting, Page } from "../lib/page.svelte";
  import { download } from "../lib/download";
  import Dialog from "./Dialog.svelte";

  let { machine, page }: { machine: Machine; page: Page } = $props();

  const id = $props.id();
  let dialog: Dialog;
  let nameBox: HTMLInputElement | undefined = $state();
  let commentBox: HTMLInputElement | undefined = $state();
  let undoButton: HTMLButtonElement | undefined = $state();
  let name = $state("");
  let comment = $state("");
  /** What is wrong with the name, or with a file. */
  let problem = $state("");
  /** What just happened, in the list. */
  let done = $state("");
  /** Everything as it was before and after that, to take it back. */
  let change: { before: Note[]; after: Note[] } | null = $state.raw(null);
  /** Whether someone came from the list, to go back there. */
  let fromList = false;
  /** What to tell a screen reader once the dialog has closed. */
  let said = $state("");

  const { noting } = $derived(page);
  const place = $derived(noting === "all" ? null : noting);
  /** What the program calls it. */
  const given = $derived(place && machine.names.given(place.address, place.bank)?.name);
  /** The instruction there, to be sure that it is the right line. */
  const code = $derived.by(() => {
    if (!place || !machine.names.isShowing(place)) return "";
    const row = untrack(() => machine.panels.row(page.listing, page.listing.rowOf(place.address)));
    return row.isCode && row.address === place.address ? row.text : "";
  });

  $effect(() => {
    // What it was about can be gone, as when a program is dropped on the page.
    if (!noting) return dialog.close();
    untrack(() => void show(noting));
  });

  async function show(what: Noting | "all") {
    problem = "";
    if (what !== "all") ({ name, comment } = machine.noteAt(what));
    dialog.open();
    await tick();
    if (what === "all") return;
    const box = what.field === "name" ? nameBox : commentBox;
    box?.focus();
    box?.select();
  }

  function closed() {
    page.noting = null;
    fromList = false;
    done = "";
    change = null;
  }

  function save() {
    if (!place) return;
    try {
      machine.write(place, { name, comment });
    } catch (error) {
      problem = (error as Error).message;
      nameBox?.focus();
      return;
    }
    said = `Saved for ${placeName(place)}.`;
    if (fromList) backToList(said);
    else dialog.close();
  }

  function backToList(what = "") {
    fromList = false;
    done = what;
    change = null;
    page.noting = "all";
  }

  function edit(note: Note) {
    fromList = true;
    page.noting = { ...placeOf(note), field: note.name ? "name" : "comment" };
  }

  function goTo(note: Note) {
    const { address, bank } = placeOf(note);
    dialog.close();
    page.goToCode(address, bank);
    page.focusCode();
  }

  async function remove(note: Note) {
    const before = machine.notes;
    machine.setNotes(before.filter((it) => it !== note));
    change = { before, after: machine.notes };
    done = `Removed ${note.name || `the comment at ${placeName(note)}`}.`;
    problem = "";
    await tick();
    undoButton?.focus();
  }

  async function add(event: Event & { currentTarget: HTMLInputElement }) {
    const input = event.currentTarget;
    const [file] = input.files ?? [];
    if (!file) return;
    problem = done = "";
    const before = machine.notes;
    const { launch } = machine.names;
    try {
      const text = await file.text();
      // Something else may have started in the meantime.
      if (machine.names.launch !== launch) return;
      const { names, comments } = machine.addNotes(text);
      change = { before, after: machine.notes };
      done = `Opened ${file.name}, with ${count(names, "name")} and ${count(comments, "comment")}.`;
    } catch (error) {
      problem = `Nothing was added. ${(error as Error).message}`;
    } finally {
      input.value = "";
    }
  }

  const nameOf = (note: Note) => note.name || placeName(note);
  const count = (number: number, what: string) => `${number} ${what}${number === 1 ? "" : "s"}`;

  function saveFile() {
    const title = machine.title.replace(/\.(prg|nes)$/i, "").replace(/[\\/:*?"<>|\s]+/g, " ").trim();
    download(new Blob([machine.notesFile()], { type: "text/plain" }), `${title} names.txt`);
  }
</script>

<p class="unseen" role="status">{said}</p>
<Dialog bind:this={dialog} title={place ? `Name or comment for ${placeName(place)}` : "Your names and comments"} onclose={closed}>
  {#if place}
    <form
      onsubmit={(event) => {
        event.preventDefault();
        save();
      }}
    >
      {#if code}<p class="code">{code}</p>{/if}
      <label for="{id}-name">Name</label>
      <input
        id="{id}-name"
        bind:this={nameBox}
        bind:value={name}
        oninput={() => (problem = "")}
        placeholder={given ?? ""}
        aria-invalid={problem !== ""}
        aria-describedby="{id}-problem{given ? ` ${id}-given` : ''}"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
      />
      <p id="{id}-problem" class="problem" role="alert">{problem}</p>
      {#if given}<p id="{id}-given" class="muted">The program calls it <span class="mono">{given}</span>. Leave this empty to keep that.</p>{/if}
      <label for="{id}-comment">Comment</label>
      <input id="{id}-comment" bind:this={commentBox} bind:value={comment} autocomplete="off" />
      <div class="buttons">
        <button class="save">Save</button>
        <button type="button" onclick={() => backToList()}>{machine.notes.length > 0 ? `All of yours (${machine.notes.length})` : "All of yours"}</button>
      </div>
    </form>
  {:else}
    {#if machine.notes.length > 0}
      <ul>
        {#each machine.notes as note (`${note.bank}:${note.address}`)}
          <li>
            <button class="go" aria-label="Go to {nameOf(note)}" onclick={() => goTo(note)}>
              <span class="muted">{placeName(note)}</span>
              {#if note.name}<span class="called">{note.name}</span>{/if}
              {#if note.comment}<span class="comment">; {note.comment}</span>{/if}
            </button>
            <button class="small" aria-label="Edit {nameOf(note)}" onclick={() => edit(note)}>Edit</button>
            <button class="small" aria-label="Remove {nameOf(note)}" onclick={() => remove(note)}>Remove</button>
          </li>
        {/each}
      </ul>
    {:else}
      <p>Nothing yet. Choose a line of code, then press <kbd>N</kbd> to name it or <kbd>;</kbd> to write about it.</p>
    {/if}
    <div class="done">
      <p role="status">{done}</p>
      {#if change}
        <button
          class="small"
          bind:this={undoButton}
          onclick={() => {
            machine.setNotes(undo(machine.notes, change!.before, change!.after));
            change = null;
            done = "Undone.";
          }}>Undo</button>
      {/if}
    </div>
    <p class="problem" role="alert">{problem}</p>
    <div class="buttons">
      <button disabled={machine.notes.length === 0} onclick={saveFile}>Save to a file</button>
      <label class="button">Open a file<input class="unseen" type="file" accept=".txt,.labels,text/plain" onchange={add} /></label>
    </div>
  {/if}
  {#if machine.keepsNotes}
    <p class="muted">This browser keeps them for {machine.title}. They aren't sent anywhere.</p>
  {:else}
    <p class="problem">This browser won't keep them, so they go when you close the page. Save them to a file to have them again.</p>
  {/if}
</Dialog>

<style>
  form {
    display: grid;
    gap: 0.375rem;
  }

  .code {
    margin-bottom: 0.375rem;
    padding: 0.375rem 0.625rem;
    border-radius: 7px;
    background: var(--sunken);
    font-family: var(--mono);
  }

  form label {
    font-weight: 600;
  }

  form label:not(:first-of-type) {
    margin-top: 0.625rem;
  }

  form input {
    min-width: 0;
    height: 2.5rem;
    padding: 0 0.625rem;
    border: 1px solid var(--line);
    border-radius: 7px;
    background: var(--surface);
    color: var(--text);
    /* Any smaller, and an iPhone zooms in. */
    font: 1rem var(--mono);
  }

  form input::placeholder {
    color: var(--muted);
  }

  .muted,
  .comment {
    color: var(--muted);
  }

  .mono,
  .go {
    font-family: var(--mono);
  }

  .problem {
    color: var(--stop);
  }

  .problem:empty {
    display: none;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  form .buttons {
    margin-top: 0.75rem;
  }

  .save {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
  }

  ul {
    max-height: min(24rem, 50vh);
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.25rem 0;
    border-top: 1px solid var(--line);
  }

  li:first-child {
    border-top: 0;
  }

  .go {
    display: block;
    flex: 1;
    min-width: 0;
    height: auto;
    min-height: 2rem;
    padding: 0.25rem;
    border: 0;
    background: none;
    text-align: left;
  }

  .go:hover .called {
    text-decoration: underline;
    text-underline-offset: 0.2em;
  }

  .called {
    color: var(--ran);
    font-weight: 600;
  }

  .go .comment {
    overflow-wrap: anywhere;
  }

  .done {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .done:not(:has(button)):has(p:empty) {
    display: none;
  }
</style>
