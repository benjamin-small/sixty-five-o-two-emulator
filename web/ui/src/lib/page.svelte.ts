import { type ChipName, programs } from "emu6502-wasm";
import { readAddress, writeAddress } from "./address";
import type { Machine } from "./machine.svelte";
import type { Names } from "./names";
import { nameOf, type ComputerName } from "./computers";
import { layOut, type Layout } from "./listing";
import { cardsOf, VIEWS, viewOn, type Card, type PanelName, type View, type ViewId } from "./views";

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
  /** The first line in view, and how many pixels of it are above the edge. If its name shows above it, less than 0. */
  first: number;
  above: number;
}

/** Part of one of a cartridge's chips. */
export interface Piece {
  chip: ChipName;
  offset: number;
  size: number;
}

/** A place with something in it from the start: the C64's screen, or the NES's variables. */
const FIRST_BYTE = { c64: 0x0400, nes: 0x0000 };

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
  /** The shapes to show, or null for those the video chip can see. */
  shapes: Piece | null = $state.raw(null);
  /** The C64 sprite to outline on the screen, from 0 to 7, or null for none. */
  sprite: number | null = $state(null);
  /** Addresses people added to the variables. */
  watched: number[] = $state.raw([]);
  /** The panel that is open in each card with tabs, by the first one there. */
  #open: Partial<Record<PanelName, PanelName>> = $state({});
  /** How many bytes the byte panel has room for. */
  showing = 0;

  #machine: Machine;
  #lastListing: Layout | undefined;
  /** What is code, what is data, and where each row of the code begins. The same object until something moves. */
  listing: Layout = $derived.by(() => {
    this.#machine.steady;
    return (this.#lastListing = layOut(this.#machine.computer, this.#machine.names, this.#lastListing));
  });
  #back: Place[] = $state.raw([]);
  #forward: Place[] = $state.raw([]);
  /** Which program all that is about. */
  #names: Names;
  #computer: ComputerName;
  /** When and where the processor last stopped. */
  #stopped = "";

  constructor(machine: Machine) {
    this.#machine = machine;
    this.#names = machine.names;
    this.#computer = nameOf(machine.computer);
  }

  /** The view, with the panels that the running computer has. */
  get layout(): View {
    return viewOn(this.view, nameOf(this.#machine.computer));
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

  /**
   * Go to an address in the code, and remember the way back. If it is in a bank
   * that isn't showing, that pauses and shows it.
   */
  goToCode(place: number, bank: number | null = null): void {
    const address = this.#bringIntoView(place, bank);
    this.#back = [...this.#back, this.code].slice(-MOST_PLACES);
    this.#forward = [];
    this.choose(address);
    this.wanted = address;
  }

  /**
   * Show the bank that an address was in, and find the address there now. Some
   * cartridges can have the same bank in more than one place.
   */
  #bringIntoView(address: number, bank: number | null): number {
    if (bank === null || this.#machine.names.isShowing({ address, bank })) return address;
    const start = this.#machine.lookAtBank(bank);
    // It just stopped, and would go to where the processor is.
    this.keepUp();
    const window = this.#machine.nes?.programWindows().find((it) => it.start === start);
    return window ? window.start + (address % window.size) : address;
  }

  /** Go to the start of one of the program's banks. */
  goToBank(bank: number): void {
    const address = this.#machine.lookAtBank(bank);
    if (address === null) return;
    this.keepUp();
    this.goToCode(address);
  }

  /** Show the shapes in a bank, in view or not. */
  showShapes(piece: Piece): void {
    this.shapes = piece;
    this.show("tiles");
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
      this.shapes = null;
      this.sprite = null;
      const computer = nameOf(this.#machine.computer);
      if (computer !== this.#computer) this.selected = this.top = FIRST_BYTE[computer];
      this.#computer = computer;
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
    for (const id of Object.keys(VIEWS) as ViewId[]) {
      for (const card of cardsOf(viewOn(id, nameOf(this.#machine.computer)).body)) {
        if (card.tabs && card.panels.includes(panel)) this.openTab(card, panel);
      }
    }
  }

  openTab({ panels }: Card, panel: PanelName): void {
    this.#open[panels[0]] = panel;
  }

  /** Choose a byte, with its line at the top if it wasn't in view. */
  goTo(place: number, bank: number | null = null): void {
    const address = this.#bringIntoView(place, bank);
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
