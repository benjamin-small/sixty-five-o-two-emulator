<script lang="ts">
  import type { Machine } from "../lib/machine.svelte";
  import { rowsIn } from "../lib/rows";

  let { machine }: { machine: Machine } = $props();

  const FEWEST = 5;
  let height = $state(0);

  const busiest = $derived.by(() => {
    machine.steady;
    return machine.profile.busiest(rowsIn(height, FEWEST));
  });
</script>

<section class="panel" aria-label="Busiest routines">
  <div class="heading">
    <h2>Busiest routines</h2>
    <p title="Of the last few seconds">Share of time</p>
  </div>
  <ol class="rows" style:--rows={FEWEST} bind:clientHeight={height}>
    {#each busiest as { name, share }, row (row)}
      <li>
        <span class="name">{name}</span>
        <span class="track"><span class="bar" style:width="{share * 100}%"></span></span>
        <span class="share">{share < 0.01 ? "<1" : Math.round(share * 100)}%</span>
      </li>
    {:else}
      <li class="none">Nothing has run yet.</li>
    {/each}
  </ol>
</section>

<style>
  .panel {
    container-type: inline-size;
  }

  .heading {
    flex-wrap: nowrap;
  }

  .heading h2 {
    flex: none;
  }

  .heading p {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 11rem) 1fr 3.5ch;
    align-items: center;
    gap: 0.75rem;
    height: var(--row);
    white-space: nowrap;
  }

  .name {
    overflow: hidden;
    font-family: var(--mono);
    text-overflow: ellipsis;
  }

  .track {
    height: 0.5rem;
    border-radius: 3px;
    background: var(--sunken);
  }

  .bar {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--ran);
  }

  .share {
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .none {
    display: block;
    color: var(--muted);
  }

  @container (max-width: 16rem) {
    .heading p {
      display: none;
    }
  }
</style>
