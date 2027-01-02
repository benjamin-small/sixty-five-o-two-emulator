<!--
  A frame around what a lesson points to, with a word on it. It is drawn over the page and not in
  it, so that no pane cuts it off and nothing makes room for it. Clicks go through.
-->
<script lang="ts">
  import { tick } from "svelte";
  import type { Tutor } from "../lib/tutor.svelte";

  let { tutor, scrolls, calm }: { tutor: Tutor; /** Whether the page does, as things are under each other. */ scrolls: boolean; calm: boolean } = $props();

  const WORD = "Here";
  /** How far outside the thing the frame is, in pixels. Around a button there is room for more. */
  const [NEAR, FAR] = [2, 5];
  /** How high the word is, which goes above the frame if there is room. */
  const HIGH = 20;

  let frame: HTMLDivElement | undefined = $state();

  const find = () => tutor.pointed && document.querySelector<HTMLElement>(tutor.pointed.at);

  // It follows the thing as that moves, in whatever way it does.
  $effect(() => {
    if (!tutor.pointed || !frame) return;
    const box = frame;
    let last = "";
    let request = requestAnimationFrame(function follow() {
      request = requestAnimationFrame(follow);
      const at = find()?.getBoundingClientRect();
      const now = at && at.width > 0 ? [at.left, at.top, at.width, at.height].join() : "";
      if (now === last) return;
      last = now;
      box.hidden = !now;
      if (!at) return;
      const gap = at.height > 60 ? NEAR : FAR;
      // What fills the window to its edge keeps its frame inside.
      const left = Math.max(NEAR, at.left - gap);
      const top = at.top - gap;
      box.style.transform = `translate(${left}px, ${top}px)`;
      box.style.width = `${Math.min(innerWidth - NEAR, at.right + gap) - left}px`;
      box.style.height = `${at.height + 2 * gap}px`;
      box.toggleAttribute("data-under", top < HIGH);
    });
    return () => cancelAnimationFrame(request);
  });

  // Someone asked where it is. In a window everything is in view already.
  $effect(() => {
    if (tutor.asked === 0) return;
    tick().then(() => {
      const thing = find();
      if (!thing || !scrolls) return;
      const isTall = thing.offsetHeight > innerHeight * 0.6;
      thing.scrollIntoView({ block: isTall ? "start" : "center", behavior: calm ? "auto" : "smooth" });
    });
  });
</script>

{#if tutor.pointed}
  <div class="frame" bind:this={frame} aria-hidden="true" data-testid="mark" hidden><span>{WORD}</span></div>
{/if}

<style>
  .frame {
    position: fixed;
    z-index: 2;
    top: 0;
    left: 0;
    border: 3px solid var(--accent);
    border-radius: 9px;
    pointer-events: none;
  }

  span {
    position: absolute;
    bottom: 100%;
    left: 0.5rem;
    padding: 0 0.5rem;
    border-radius: 6px 6px 0 0;
    background: var(--accent);
    color: var(--on-accent);
    font-size: 0.75rem;
    font-weight: 600;
    line-height: 1.125rem;
  }

  .frame:global([data-under]) span {
    top: 100%;
    bottom: auto;
    border-radius: 0 0 6px 6px;
  }
</style>
