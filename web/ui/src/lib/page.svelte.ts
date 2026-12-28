import { programs } from "emu6502-wasm";
import { readAddress, writeAddress } from "./address";
import type { Machine } from "./machine.svelte";
import type { Names } from "./names";
import { VIEWS, type Card, type PanelName, type ViewId } from "./views";

/** The byte panel starts at a multiple of this. */
const LINE = 16;
const ALL = 0x10000;
/** How many places to remember in the code. */
const MOST_PLACES = 100;

/** Where someone is in the code panel. */
interface Place {
  /** The chosen line. */
  line: number | null;
  /** Whether it keeps the processor in view. */
  following: boolean;
  /** The first line in view, and how many pixels of it are above the edge. */
  first: number;
  above: number;
}

const START: Place = { line: null, following: true, first: 0, above: 0 };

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
  /** Where the code panel is. */
  code: Place = $state.raw(START);
  /** An address the code panel should bring into view, once it can. */
  wanted: number | null = $state(null);
  /** Addresses people added to the variables. */
  watched: number[] = $state.raw([]);
  /** The panel that is open in each card with tabs, by the first one there. */
  #open: Partial<Record<PanelName, PanelName>> = $state({});
  /** How many bytes the byte panel has room for. */
  showing = 0;

  #machine: Machine;
  #back: Place[] = $state.raw([]);
  #forward: Place[] = $state.raw([]);
  /** Which program all that is about. */
  #names: Names;
  /** When and where the processor last stopped. */
  #stopped = "";

  constructor(machine: Machine) {
    this.#machine = machine;
    this.#names = machine.names;
  }

  // The code panel

  /** Keep the processor in view again. */
  follow(): void {
    this.code = { ...this.code, line: null, following: true };
  }

  /** Choose a line that is in view, and stay there. */
  choose(line: number | null): void {
    this.code = { ...this.code, line, following: false };
  }

  /** Go to an address in the code, and remember the way back. */
  goToCode(address: number): void {
    this.#back = [...this.#back, this.code].slice(-MOST_PLACES);
    this.#forward = [];
    this.choose(address);
    this.wanted = address;
  }

  get canGoBack(): boolean {
    return this.#back.length > 0;
  }

  get canGoForward(): boolean {
    return this.#forward.length > 0;
  }

  goBack(): void {
    if (!this.canGoBack) return;
    this.#forward = [...this.#forward, this.code];
    this.code = this.#back.at(-1)!;
    this.#back = this.#back.slice(0, -1);
  }

  goForward(): void {
    if (!this.canGoForward) return;
    this.#back = [...this.#back, this.code];
    this.code = this.#forward.at(-1)!;
    this.#forward = this.#forward.slice(0, -1);
  }

  /**
   * Go to the processor whenever it has stopped somewhere, and start again for
   * another program, whose addresses mean something else.
   */
  keepUp(): void {
    const { names, running, look } = this.#machine;
    if (names !== this.#names) {
      if (names.program !== this.#names.program) this.watched = [];
      this.#names = names;
      this.#back = this.#forward = [];
      this.code = START;
    }
    const stopped = running ? "" : `${look.cpu.cycles} ${look.at}`;
    if (stopped && stopped !== this.#stopped) this.follow();
    this.#stopped = stopped;
  }

  // Tabs

  /** Which of a card's tabs is open. */
  tab({ panels }: Card): PanelName {
    const open = this.#open[panels[0]];
    return open && panels.includes(open) ? open : panels[0];
  }

  /** Bring a panel to the front, in every view that has it in a tab. */
  show(panel: PanelName): void {
    for (const { columns } of Object.values(VIEWS)) {
      for (const card of columns.flatMap(({ cards }) => cards)) {
        if (card.tabs && card.panels.includes(panel)) this.openTab(card, panel);
      }
    }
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

  /** Choose a byte from somewhere else on the page, and show it. */
  showByte(address: number): void {
    this.goTo(address);
    this.show("bytes");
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
