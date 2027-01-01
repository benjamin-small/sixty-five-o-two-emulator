<script lang="ts">
  import type { Desk } from "../lib/desk.svelte";
  import Dialog from "./Dialog.svelte";

  let { desk, onstart }: { desk: Desk; onstart: () => void } = $props();

  let which: Dialog;
  let losing: Dialog;

  $effect(() => {
    if (desk.question) which.open();
    else which.close();
  });
  $effect(() => {
    if (desk.losing) losing.open();
    else losing.close();
  });

  async function choose(name: string) {
    if (await desk.choose(name)) onstart();
  }

  function goOn() {
    const then = desk.losing?.then;
    desk.losing = null;
    then?.();
  }
</script>

<Dialog bind:this={which} title="Which program starts?" onclose={() => (desk.question = null)}>
  <p>There are several. A game's own name is a good guess, and one called SETUP or INSTALL usually prepares it.</p>
  <ul>
    {#each desk.question?.programs ?? [] as name (name)}
      <li><button onclick={() => choose(name)}>{name}</button></li>
    {/each}
  </ul>
  {#if desk.problem}<p class="problem" role="alert">{desk.problem}</p>{/if}
  {#if desk.question?.note}<p class="note">{desk.question.note}</p>{/if}
</Dialog>

<Dialog bind:this={losing} title="Files you would lose" onclose={() => (desk.losing = null)}>
  <p>
    {desk.pc?.title} saved something in {desk.losing?.files.join(", ")}. That is gone once something else starts. To keep it, go back and
    download it from Files, under the screen.
  </p>
  <div class="answers">
    <button onclick={() => (desk.losing = null)}>Go back</button>
    <button onclick={goOn}>Start without keeping</button>
  </div>
</Dialog>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9rem, 1fr));
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li button {
    width: 100%;
    font-family: var(--mono);
  }

  .problem {
    color: var(--accent);
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .note {
    color: var(--muted);
    font-size: var(--small);
    overflow-wrap: anywhere;
  }

  .answers {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
</style>
