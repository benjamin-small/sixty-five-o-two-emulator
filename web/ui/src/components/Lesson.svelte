<!-- The lesson that someone is taking: one step at a time. -->
<script lang="ts">
  import { programs } from "emu6502-wasm";
  import { tick } from "svelte";
  import type { Desk } from "../lib/desk.svelte";
  import LessonText from "./LessonText.svelte";

  let { desk }: { desk: Desk } = $props();

  const { tutor } = $derived(desk);
  const { lesson } = $derived(tutor);
  const step = $derived(lesson?.steps[tutor.step]);
  const program = $derived(programs().find(({ id }) => id === lesson?.program)?.name ?? "");
  /** Whether this is a step that someone did or left before. */
  const isBefore = $derived(tutor.step < tutor.trying);
  const hasHint = $derived(step !== undefined && tutor.hints < step.hints.length);

  let title: HTMLHeadingElement | undefined = $state();

  /** Someone asked for another step, so take them to its start. */
  async function goTo(act: () => void) {
    act();
    await tick();
    title?.focus({ preventScroll: true });
    title?.scrollIntoView({ block: "nearest" });
  }
</script>

{#if lesson && step}
  <section class="panel" aria-label="Lesson: {lesson.title}">
    <div class="heading">
      <h2 data-explain="debugger/lesson">{lesson.title}</h2>
      <p>Step {tutor.step + 1} of {lesson.steps.length}</p>
    </div>
    <div class="scrolls text">
      {#if tutor.step === 0}<LessonText {tutor} text={lesson.intro} />{/if}
      <h3 bind:this={title} tabindex="-1">{step.title}</h3>
      {#if desk.isAway}
        <div class="aside">
          <p>This lesson is about {program}, and something else is on.</p>
          <button class="small" onclick={() => desk.setUpStep()}>Go back to {program}</button>
        </div>
      {:else if !tutor.isReady && !isBefore}
        <div class="aside">
          <p>You skipped the step before this one, so the computer may not be where this one starts.</p>
          <button class="small" onclick={() => desk.setUpStep()}>Get it ready</button>
        </div>
      {/if}
      <LessonText {tutor} text={step.task} />
      {#if !tutor.isDone}
        {#each step.hints.slice(0, tutor.hints) as hint, index (index)}
          <div class="hint"><LessonText {tutor} text={[hint]} /></div>
        {/each}
      {/if}
      {#if tutor.isDone}
        <div class="after">
          <p class="done">
            <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M3 8.5 6.5 12 13 4.5" /></svg>
            Done
          </p>
          <LessonText {tutor} text={step.after} />
        </div>
      {/if}
    </div>
    <div class="ways">
      {#if !tutor.isDone && !isBefore}
        {#if hasHint}<button class="small" onclick={() => tutor.hint()}>{tutor.hints === 0 ? "Hint" : "Another hint"}</button>
        {:else}<button class="small" aria-disabled={tutor.isShowing} onclick={() => !tutor.isShowing && desk.showStep()}>Show me</button>{/if}
      {/if}
      <button
        class="small"
        data-explain="debugger/lesson"
        data-does="Click to start {program} again, with the steps before this one done for you"
        onclick={() => desk.setUpStep()}>Start this step again</button>
      <button class="small" onclick={() => tutor.close()}>Leave</button>
    </div>
    <div class="ways last">
      <button class="small" disabled={tutor.step === 0} onclick={() => goTo(() => tutor.previous())}>Previous</button>
      {#if !tutor.isLast}
        <button class={["small", { on: tutor.isDone }]} onclick={() => goTo(() => tutor.next())}>Next</button>
      {:else if tutor.isDone}
        <button class="small on" onclick={() => tutor.close()}>Finish</button>
      {/if}
    </div>
  </section>
{/if}

<style>
  .text {
    display: flex;
    flex-direction: column;
    gap: 0.625rem;
    max-height: none;
    padding-bottom: 0.5rem;
    font-size: 0.9375rem;
  }

  .heading {
    flex-wrap: nowrap;
  }

  .heading p {
    flex: none;
  }

  /* Nothing in a column gives up height for the rest. */
  .text > :global(*) {
    flex: none;
  }

  h3 {
    margin: 0.25rem 0 0;
    font-size: 1.0625rem;
    line-height: 1.3;
  }

  h3:focus-visible {
    outline-offset: 0;
  }

  .aside,
  .hint {
    display: grid;
    gap: 0.5rem;
    justify-items: start;
    padding: 0.5rem 0.625rem;
    border-radius: 7px;
    background: var(--sunken);
  }

  .aside .small {
    white-space: normal;
  }

  .after {
    display: grid;
    gap: 0.625rem;
    padding-top: 0.625rem;
    border-top: 1px solid var(--line);
  }

  .done {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    color: var(--ran);
    font-weight: 600;
  }

  path {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 2;
  }

  .ways {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    gap: 0.375rem;
    padding: 0.375rem 0;
  }

  .ways:not(.last) {
    border-top: 1px solid var(--line);
  }

  .last button {
    flex: 1;
  }

  .on {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
  }

  .on:hover {
    background: color-mix(in srgb, var(--accent) 88%, var(--text));
  }
</style>
