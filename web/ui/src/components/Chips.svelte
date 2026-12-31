<script lang="ts">
  import { palette } from "emu6502-wasm";
  import { describeChips } from "../lib/chips";
  import { nameOf } from "../lib/computers";
  import type { Machine } from "../lib/machine.svelte";
  import Named from "./Named.svelte";

  let { machine }: { machine: Machine } = $props();

  const colors = $derived(palette(nameOf(machine.computer)).map((parts) => `rgb(${parts.join(" ")})`));

  const chips = $derived.by(() => {
    machine.steady;
    return describeChips(machine.computer);
  });
</script>

<section class="panel" aria-label="Chips">
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="scrolls" role="group" aria-label="What each chip is doing" tabindex="0">
    {#each chips as { name, about, facts } (name)}
      <h3><Named {name} {about} /></h3>
      <dl>
        {#each facts as { name, about, text, color } (name)}
          <dt><Named {name} {about} /></dt>
          <dd>
            {#if color !== undefined}
              <span class="swatch" style:background={colors[color]}></span>
            {/if}
            {text}
          </dd>
        {/each}
      </dl>
    {/each}
  </div>
</section>

<style>
  h3 {
    margin: 0;
    font-size: inherit;
    font-weight: 600;
  }

  h3 + dl {
    margin-bottom: 0.625rem;
  }

  dl {
    display: grid;
    grid-template-columns: 5.5rem 1fr;
    gap: 0 0.75rem;
  }

  dt {
    color: var(--muted);
  }

  dd {
    font-variant-numeric: tabular-nums;
  }

  .swatch {
    display: inline-block;
    width: 0.875rem;
    height: 0.875rem;
    margin-right: 0.25rem;
    border: 1px solid var(--line);
    border-radius: 3px;
    vertical-align: -0.125rem;
  }
</style>
