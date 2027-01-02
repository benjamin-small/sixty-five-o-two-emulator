<script lang="ts">
  import { colored as colored6502, type Part } from "../lib/listing";

  interface Props {
    /** An instruction, with names in it if there are any. */
    text: string;
    /** The address it names, for whoever wants to know what the mouse is at. */
    target?: number | null;
    /** Whether that is marked wherever it shows. */
    marked?: boolean;
    /** What a click on that does. */
    does?: string;
    /** Cuts it into parts that each have a color. */
    colored?: (text: string) => Part[];
  }

  let { text, target = null, marked = false, does, colored = colored6502 }: Props = $props();
  const NAMES = ["routine", "variable", "place"];
</script>

<!-- On one line, as spaces show. -->
<span class="assembly">{#each colored(text) as part, index (index)}{#if target !== null && NAMES.includes(part.kind)}<span class={[part.kind, { marked }]} data-name={target} data-explain="operand" data-does={does}>{part.text}</span>{:else}<span class={part.kind} data-explain={index === 0 ? "instruction" : part.kind ? "operand" : undefined}>{part.text}</span>{/if}{/each}</span>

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
