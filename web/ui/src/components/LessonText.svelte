<!--
  Some paragraphs of a lesson. Words in bold are buttons that show where that is on the page, and
  names from the program are buttons that show those. All of it is shown as plain text.
-->
<script lang="ts">
  import type { LessonSpan } from "emu6502-wasm";
  import { thingCalled } from "../lib/things";
  import type { Tutor } from "../lib/tutor.svelte";

  let { tutor, text }: { tutor: Tutor; text: LessonSpan[][] } = $props();

  const id = $props.id();

  /** Where a lesson's links start from: the folder that it is in. */
  const FOLDER = "https://github.com/benjamin-small/sixty-five-o-two-emulator/blob/main/crates/lessons/text/";
  const link = (to: string) => {
    const { href } = new URL(to, FOLDER);
    return href.startsWith("https://") ? href : FOLDER;
  };
</script>

<span id="{id}-thing" hidden>Shows where that is</span>
<span id="{id}-name" hidden>Shows it in the program</span>
{#each text as paragraph, index (index)}
  <p>
    {#each paragraph as span, index (index)}
      {#if span.kind === "bold"}
        {#if thingCalled(span.text)}<button class="word" aria-describedby="{id}-thing" onclick={() => tutor.point(thingCalled(span.text)!)}>{span.text}</button>{:else}<b>{span.text}</b>{/if}
      {:else if span.kind === "code"}
        {#if tutor.isHere && tutor.locate(span.text)}<button class="word code" aria-describedby="{id}-name" onclick={() => tutor.showName(span.text)}>{span.text}</button>{:else}<code>{span.text}</code>{/if}
      {:else if span.kind === "link"}
        <a href={link(span.to)} target="_blank" rel="noopener">{span.text}</a>
      {:else}{span.text}{/if}
    {/each}
  </p>
{/each}

<style>
  p {
    overflow-wrap: break-word;
  }

  .word {
    display: inline;
    min-height: 0;
    padding: 0 0.125rem;
    border: 0;
    border-bottom: 1.5px solid var(--accent);
    border-radius: 3px 3px 0 0;
    background: none;
    font-weight: 600;
  }

  .word:hover {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }

  code,
  .code {
    font-family: var(--mono);
    font-size: 0.9375em;
  }

  code {
    white-space: nowrap;
  }

  /* Big enough for a finger, without moving the lines apart. */
  @media (any-pointer: coarse) {
    .word {
      position: relative;
    }

    .word::after {
      position: absolute;
      inset: -0.5rem -0.25rem;
      content: "";
    }
  }
</style>
