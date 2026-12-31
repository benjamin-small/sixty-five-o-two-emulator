<script lang="ts">
  import type { About } from "../lib/chips";

  /** A name, and what it is about if that can be explained. */
  let { name, about }: { name: string; about?: About } = $props();
</script>

{#if about}<button class="explains" data-explain={about.id} data-at={about.at} data-opens>{name}</button>{:else}{name}{/if}
