<script lang="ts">
  interface Props {
    name: string;
    /** How big a circle it is, if it isn't an ordinary button. */
    size?: "round" | "fire";
    onpush: () => void;
    onletgo: () => void;
  }

  let { name, size, onpush, onletgo }: Props = $props();

  /** Whether a finger pressed it, whose click has had its effect already. */
  let touched = false;

  function byKey(down: boolean) {
    return (event: KeyboardEvent) => {
      if (event.key !== "Enter" && event.key !== " ") return;
      event.preventDefault();
      if (event.repeat) return;
      if (down) onpush();
      else onletgo();
    };
  }
</script>

<button
  class={size}
  onpointerdown={(event) => {
    event.currentTarget.setPointerCapture(event.pointerId);
    touched = true;
    onpush();
  }}
  onclick={() => {
    // Screen readers press a button by sending only this.
    if (!touched) {
      onpush();
      onletgo();
    }
    touched = false;
  }}
  onpointerup={onletgo}
  onpointercancel={() => {
    touched = false;
    onletgo();
  }}
  onkeydown={byKey(true)}
  onkeyup={byKey(false)}
>
  {name}
</button>

<style>
  button {
    padding: 0 0.625rem;
    font-size: var(--small);
    touch-action: none;
  }

  button:active {
    background: var(--accent);
    color: var(--on-accent);
  }

  .round,
  .fire {
    width: 4.5rem;
    height: 4.5rem;
    padding: 0;
    border-radius: 50%;
    font-size: inherit;
  }

  .fire {
    width: 6rem;
    height: 6rem;
  }
</style>
