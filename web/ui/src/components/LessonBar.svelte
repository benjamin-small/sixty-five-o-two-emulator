<!-- Where things are under each other, the way back to the lesson while it is out of view. -->
<script lang="ts">
  import type { Tutor } from "../lib/tutor.svelte";

  let { tutor, onback }: { tutor: Tutor; onback: () => void } = $props();

  /** What the browser says of the lesson's pane. It may not be there at all, behind a tab. */
  let isInView = $state(true);
  const LESSON = '[aria-label^="Lesson:"]';

  $effect(() => {
    void tutor.step;
    let watched: Element | null = null;
    const observer = new IntersectionObserver(([entry]) => (isInView = entry.isIntersecting), { rootMargin: "-48px 0px -96px" });
    const look = () => {
      const lesson = document.querySelector(LESSON);
      if (lesson === watched) return;
      observer.disconnect();
      watched = lesson;
      if (lesson) observer.observe(lesson);
      else isInView = false;
    };
    look();
    const timer = setInterval(look, 250);
    return () => {
      clearInterval(timer);
      observer.disconnect();
    };
  });
</script>

{#if tutor.lesson && !isInView}
  <button onclick={onback}>
    <span class="step">{tutor.isDone ? "Done: " : `Step ${tutor.step + 1}: `}{tutor.lesson.steps[tutor.step].title}</span>
    <span class="back">Back to the lesson</span>
  </button>
{/if}

<style>
  button {
    gap: 1rem;
    justify-content: space-between;
    width: min(100%, 30rem);
    margin-top: 0.5rem;
    border-color: var(--accent);
    box-shadow: var(--shadow);
    pointer-events: auto;
  }

  .step {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .back {
    flex: none;
    color: var(--accent);
    font-weight: 600;
  }
</style>
