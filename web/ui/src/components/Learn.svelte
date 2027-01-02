<!-- The list of lessons. -->
<script lang="ts">
  import { programs, type Lesson } from "emu6502-wasm";
  import type { Desk } from "../lib/desk.svelte";
  import Dialog from "./Dialog.svelte";

  let { desk }: { desk: Desk } = $props();

  const { tutor } = $derived(desk);
  const nameOf = (id: string) => programs().find((program) => program.id === id)?.name ?? "";
  /** What a lesson is about, in its own first words. */
  const about = ({ intro }: Lesson) => (intro[0] ?? []).map(({ text }) => text).join("");

  let dialog: Dialog;

  export function open() {
    dialog.open();
  }

  async function start(lesson: Lesson) {
    dialog.close();
    await desk.startLesson(lesson);
  }
</script>

<Dialog bind:this={dialog} title="Learn">
  <p>Each lesson has you do something to a running game, one step at a time. You can't break anything, and can leave whenever you like.</p>
  <ol>
    {#each tutor.lessons as lesson (lesson.id)}
      <li>
        <h3>{lesson.title}</h3>
        <p>{about(lesson)}</p>
        <p class="note">
          With {nameOf(lesson.program)}, about {lesson.minutes} minutes{#if tutor.finished.includes(lesson.id)}. <b>You finished this one</b>{/if}
        </p>
        <button aria-label="Start {lesson.title}" onclick={() => start(lesson)}>Start</button>
      </li>
    {/each}
  </ol>
  <p class="note">Starting one starts its game again.</p>
  {#if tutor.finished.length > 0}
    <button class="small forget" onclick={() => tutor.forget()}>Forget what I finished</button>
  {/if}
</Dialog>

<style>
  ol {
    display: grid;
    gap: 1rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    gap: 0.25rem 1rem;
    grid-template-columns: 1fr auto;
    align-items: center;
    padding-top: 0.75rem;
    border-top: 1px solid var(--line);
  }

  h3 {
    margin: 0;
    font-size: 1rem;
  }

  li p {
    grid-column: 1;
  }

  li button {
    grid-area: 1 / 2 / span 3;
  }

  .note {
    color: var(--muted);
    font-size: var(--small);
  }

  b {
    color: var(--ran);
  }

  .forget {
    justify-self: start;
  }
</style>
