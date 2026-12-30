<script lang="ts">
  import { colored } from "../lib/listing";

  interface Props {
    /** An instruction, with names in it if there are any. */
    text: string;
    /** The address it names, for whoever wants to know what the mouse is at. */
    target?: number | null;
    /** Whether that is marked wherever it shows. */
    marked?: boolean;
  }

  let { text, target = null, marked = false }: Props = $props();
  const NAMES = ["routine", "variable", "place"];
</script>

<!-- On one line, as spaces show. -->
<span class="assembly">{#each colored(text) as part, index (index)}{#if target !== null && NAMES.includes(part.kind)}<span class={[part.kind, { marked }]} data-name={target}>{part.text}</span>{:else}<span class={part.kind}>{part.text}</span>{/if}{/each}</span>

<style>
  .assembly {
    white-space: pre;
  }

  .flow {
    color: var(--written);
  }

  .number,
  .place {
    color: var(--read);
  }

  .routine {
    color: var(--ran);
    font-weight: 600;
  }

  .variable {
    color: var(--variable);
  }
</style>
