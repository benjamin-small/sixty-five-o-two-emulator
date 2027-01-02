<script lang="ts">
  import type { Shown } from "../lib/panels";

  interface Props {
    machine: Shown;
    /** Say 0 or 1 beside each. */
    numbered?: boolean;
  }

  let { machine, numbered = false }: Props = $props();

  const flags = $derived.by(() => {
    machine.look;
    return machine.panels.flags();
  });
</script>

<ul class={{ numbered }} aria-label="Flags">
  {#each flags as { id, letter, name, on, changed } (id)}
    <li>
      <button
        class={{ on, changed }}
        data-explain="flag/{letter.toLowerCase()}"
        data-does="Click to switch it"
        aria-label={name}
        aria-pressed={on}
        onclick={() => machine.panels.flipFlag(id)}
      >{letter}{#if numbered}<span>{Number(on)}</span>{/if}</button>
    </li>
  {/each}
</ul>

<style>
  ul {
    display: flex;
    gap: 0.25rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    width: 1.625rem;
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: var(--sunken);
    color: var(--muted);
    font: 600 var(--small)/1.625rem var(--mono);
    /* These change too often to fade. */
    transition: none;
  }

  button:hover {
    box-shadow: inset 0 0 0 1px var(--accent);
  }

  .on {
    background: var(--accent);
    color: var(--on-accent);
  }

  .numbered li {
    flex: 1;
  }

  .numbered button {
    gap: 0.3em;
    width: 100%;
    min-width: 1.875rem;
    line-height: 1.375rem;
  }

  .numbered span {
    font-weight: 400;
  }

  .numbered .changed {
    box-shadow: inset 0 -3px 0 var(--written);
  }

  .numbered .on.changed {
    box-shadow: inset 0 -3px 0 var(--on-accent);
  }

  @media (any-pointer: coarse) {
    .numbered button {
      line-height: 2rem;
    }
  }
</style>
