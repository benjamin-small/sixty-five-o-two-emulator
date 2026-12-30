<script lang="ts">
  import { colored } from "../lib/listing";

  /** An instruction, with names in it if there are any. */
  let { text }: { text: string } = $props();
</script>

<!-- On one line, as spaces show. -->
<span class="assembly">{#each colored(text) as part, index (index)}<span class={part.kind}>{part.text}</span>{/each}</span>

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
