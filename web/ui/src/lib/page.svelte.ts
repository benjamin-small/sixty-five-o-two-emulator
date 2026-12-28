import { programs } from "emu6502-wasm";
import { readAddress, writeAddress } from "./address";
import type { Machine } from "./machine.svelte";
import type { Card, PanelName, ViewId } from "./views";

/** The byte panel starts at a multiple of this. */
const LINE = 16;
const ALL = 0x10000;

/**
 * What the page is showing: which view, and which part of memory. Kept apart
 * from the panels, so that it stays put when the view changes.
 */
export class Page {
  view: ViewId = $state("play");
  /** The chosen byte of memory. */
  selected = $state(0x0400);
  /** The first byte in the byte panel. */
  top = $state(0x0400);
  /** The chosen line of code, which the code panel stays at. Without one, it
   * follows the processor. */
  line: number | null = $state(null);
  /** The panel that is open in each card with tabs, by the first one there. */
  #open: Partial<Record<PanelName, PanelName>> = $state({});
  /** How many bytes the byte panel has room for. */
  showing = 0;

  #machine: Machine;

  constructor(machine: Machine) {
    this.#machine = machine;
  }

  /** Which of a card's tabs is open. */
  tab({ panels }: Card): PanelName {
    return this.#open[panels[0]] ?? panels[0];
  }

  openTab({ panels }: Card, panel: PanelName): void {
    this.#open[panels[0]] = panel;
  }

  /** Choose a byte, with its line at the top if it wasn't in view. */
  goTo(address: number): void {
    this.selected = address;
    if (address >= this.top && address < this.top + this.showing) return;
    this.top = Math.min(address - (address % LINE), ALL - this.showing);
  }

  /** Show what an address such as `#view=split` asks for. */
  open(hash: string): void {
    const place = readAddress(hash);
    this.view = place.view;
    const program = programs().find(({ id }) => id === place.program);
    if (program && program.id !== this.#machine.program?.id) this.#machine.start(program);
  }

  /** The address that brings someone back here. */
  get address(): string {
    return writeAddress({ view: this.view, program: this.#machine.program?.id ?? null });
  }
}
