<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    label: string;
    /** Its width as a share of its height. */
    shape: number;
    /** Leave room around the picture, for one that uses its corners. */
    bezel?: boolean;
    /** Fill the space given, instead of the window. */
    fit?: boolean;
    onkeydown: (event: KeyboardEvent) => void;
    onkeyup: (event: KeyboardEvent) => void;
    onleave: () => void;
    /** A finger pressed it. */
    ontouch?: () => void;
    focused?: boolean;
    /** What to show over the picture. */
    children?: Snippet;
  }

  let { label, shape, bezel = false, fit = false, onkeydown, onkeyup, onleave, ontouch, focused = $bindable(false), children }: Props = $props();

  /** More dots across than this are more than some windows have room for. */
  const FINE = 400;

  let frame: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let context: CanvasRenderingContext2D | undefined;
  /** Whether the picture has so many dots that it may have to shrink. Without smoothing, letters would lose some. */
  let fine = $state(false);

  /** What last pressed on the screen. Safari doesn't say so with the click. */
  let pressedWith = "";

  export function focus() {
    frame.focus({ preventScroll: true });
  }

  export function bringIntoView() {
    frame.scrollIntoView({ block: "start" });
  }

  /** Show a picture, in red, green, blue and a fourth byte for each dot. */
  export function paint(picture: Uint8ClampedArray, width: number) {
    const image = new ImageData(picture as ImageDataArray, width);
    // Setting either clears the canvas, so only when that changed.
    if (canvas.width !== image.width) canvas.width = image.width;
    if (canvas.height !== image.height) canvas.height = image.height;
    fine = image.width > FINE;
    context ??= canvas.getContext("2d")!;
    context.putImageData(image, 0, 0);
  }
</script>

<div class={["space", { fit }]} style:--shape={shape}>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    class={["frame", { bezel }]}
    bind:this={frame}
    tabindex="0"
    role="application"
    aria-label={label}
    aria-describedby="controls"
    onpointerdown={(event) => (pressedWith = event.pointerType)}
    onclick={() => pressedWith === "touch" && ontouch?.()}
    {onkeydown}
    {onkeyup}
    onfocus={() => (focused = true)}
    onblur={() => {
      focused = false;
      onleave();
    }}
  >
    <canvas class={{ fine }} bind:this={canvas}></canvas>
    {@render children?.()}
  </div>
</div>

<style>
  .frame {
    /* The most that shows all of it, over the console if that is open */
    --whole: calc((100vh - var(--above) - var(--console)) * var(--shape));
    position: relative;
    /* As large as fits with the controls above and the deck below still in view. */
    width: max(min(100%, 20rem, var(--whole)), min(100%, (100vh - 26.1rem - var(--console)) * var(--shape)));
    margin: 0 auto;
    overflow: hidden;
    border-radius: var(--panel-radius);
    background: var(--bezel);
    line-height: 0;
  }

  .bezel {
    padding: 0.5rem;
  }

  .frame:focus {
    outline: 3px solid var(--accent);
    outline-offset: 2px;
  }

  .fit {
    display: grid;
    flex: 1 1 0;
    min-height: 7rem;
    background: var(--bezel);
    place-items: center;
    container-type: size;
  }

  .fit .frame {
    width: min(100cqw, 100cqh * var(--shape));
    border-radius: 0;
  }

  .fit .frame:focus {
    outline-offset: -3px;
  }

  canvas {
    display: block;
    width: 100%;
    /* A PC's dots aren't square, so its shape isn't that of the picture. */
    aspect-ratio: var(--shape);
    image-rendering: pixelated;
  }

  .fine {
    image-rendering: auto;
  }

  /* A phone on its side: the controls go either side of the screen. */
  @media (any-pointer: coarse) and (max-height: 30rem) and (orientation: landscape) {
    .space {
      grid-row: 1;
      grid-column: 2;
    }

    .frame {
      width: min(100%, (100vh - var(--under, 5rem)) * var(--shape));
    }
  }
</style>
