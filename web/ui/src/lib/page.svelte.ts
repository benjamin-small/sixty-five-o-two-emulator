import { type ChipName, programs, type Use } from "emu6502-wasm";
import { readAddress, writeAddress } from "./address";
import type { Machine } from "./machine.svelte";
import type { Names } from "./names";
import { nameOf, type ComputerName } from "./computers";
import { DATA, layOut, type Layout } from "./listing";
import { loadSource, offsetOf, placeAt, type Source, type SourcePlace } from "./source";
import { cardsOf, VIEWS, viewOn, type Card, type PanelName, type Setting, type View, type ViewId } from "./views";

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

/** Where someone is in the source. */
interface Reading {
  file: number;
  /** The first line in view, from 0, and how many pixels of it are above the edge. */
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
  /** Whether routines are listed by how busy they are, and not by the file they are in. */
  busiestFirst = $state(false);
  /** Whether there is room for the code and its source beside each other. */
  isWide = $state(false);

  /** The source of what runs, once it has come. */
  source: Source | null = $state.raw(null);
  /** Whether it couldn't be fetched. */
  sourceFailed = $state(false);
  /** Where the source panel is. */
  reading: Reading = $state.raw({ file: 0, first: 0, above: 0 });
  /** The line that was chosen in the source, and the line of code that chose. */
  #read: (SourcePlace & { address: number | null; isEmpty: boolean }) | null = $state.raw(null);

  /** The address of the routine, variable or place that someone chose, wherever that was. */
  about: number | null = $state(null);
  /** The same for the one that the mouse or the keyboard is at. */
  pointed: number | null = $state(null);
  /** The address of the line of code or source that the mouse is at. */
  over: number | null = $state(null);
  /** Whether the code should take the keyboard, or the list of uses. */
  wantsFocus: "code" | "uses" | null = $state(null);

  #machine: Machine;
  #lastListing: Layout | undefined;
  /** What is code, what is data, and where each row of the code begins. The same object until something moves. */
  listing: Layout = $derived.by(() => {
    this.#machine.steady;
    return (this.#lastListing = layOut(this.#machine.computer, this.#machine.names, this.#lastListing));
  });
  /** The instructions that name each address, lowest first. */
  uses: Map<number, Use[]> = $derived.by(() => {
    // Laying it out finds the code.
    this.listing;
    this.#machine.steady;
    const uses = new Map<number, Use[]>();
    for (const use of this.#machine.computer.uses()) {
      const same = uses.get(use.address);
      if (same) same.push(use);
      else uses.set(use.address, [use]);
    }
    return uses;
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

  /** The view, with the panels that what runs has. */
  get layout(): View {
    return viewOn(this.view, this.#setting);
  }

  get #setting(): Setting {
    const { computer, program } = this.#machine;
    return { computer: nameOf(computer), hasSource: program !== null, isWide: this.isWide };
  }

  // The code panel

  /** Keep the processor in view again. */
  follow(): void {
    this.code = { ...this.code, line: null, following: true };
  }

  /** Choose a line that is in view, and stay there. That also chooses what it names. */
  choose(line: number | null): void {
    this.code = { ...this.code, line, following: false };
    if (line !== null) this.about = this.targetOf(line) ?? (this.#machine.names.at(line) ? line : null);
  }

  /** The address that the instruction on a line names, if it does. */
  targetOf(line: number): number | null {
    return this.listing.read(this.#machine.computer, this.listing.rowOf(line)).target;
  }

  /**
   * The line that buttons and keys are about. While it runs, that must be chosen.
   * In a row of data it can be any byte, as that may turn out to be code once it runs.
   */
  get subject(): number | null {
    const { line, following } = this.code;
    if (line === null) return this.#machine.running || !following ? null : this.#machine.look.at;
    const start = this.listing.starts[this.listing.rowOf(line)];
    return this.listing.kinds[start] === DATA ? line : start;
  }

  /** The line that the source and the lists beside the code go by: that one, or wherever the processor is. */
  get place(): number {
    return this.code.line ?? this.#machine.look.at;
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
    // The source can't show what it didn't make.
    if (this.source && !this.lineOf(address)) this.show("code");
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

  // Source

  /** Fetch the source of what runs, if it has any and it isn't here yet. */
  async fetchSource(): Promise<void> {
    const { program } = this.#machine;
    if (!program || this.source) return;
    this.sourceFailed = false;
    try {
      const source = await loadSource(program.id);
      if (this.#machine.program === program) this.source = source;
    } catch {
      if (this.#machine.program === program) this.sourceFailed = true;
    }
  }

  /** The line of source that made what is at an address, if there is one. */
  lineOf(address: number, bank: number | null = null): SourcePlace | null {
    const offset = this.source && offsetOf(this.#machine, address, bank);
    return offset === null ? null : this.source!.lineAt(offset);
  }

  /** The line of source to mark as chosen: the one someone chose there, unless they have moved on. */
  get sourceLine(): SourcePlace | null {
    const { line } = this.code;
    if (this.#read && this.#read.address === line) return this.#read;
    return line === null ? null : this.lineOf(line);
  }

  /** Whether the chosen line of source made nothing, and nor did any under it. The code then stays where it was. */
  get madeNothing(): boolean {
    return this.#read !== null && this.#read.address === this.code.line && this.#read.isEmpty;
  }

  /** Choose a line of source, and the code it made. A label or a comment is about what is under it. */
  chooseSource(line: SourcePlace): void {
    const { source } = this;
    const maker = source?.makerFrom(line);
    const spans = maker ? source!.madeBy(maker) : [];
    if (spans.length === 0) {
      this.#read = { ...line, address: this.code.line, isEmpty: true };
      return;
    }
    // What is repeated is in several places. Take one that shows, if there is one.
    const places = spans.map(({ first }) => placeAt(this.#machine, first));
    const { address, bank } = places.find((it) => it.bank === null) ?? places[0];
    if (bank === null) {
      this.choose(address);
      this.wanted = address;
    } else this.goToCode(address, bank);
    this.#read = { file: line.file, line: line.line, address: this.code.line, isEmpty: false };
  }

  // What uses what

  /** The first and last byte of what is marked everywhere: what the mouse is at, or else what was chosen. */
  get marked(): { first: number; last: number } | null {
    const first = this.pointed ?? this.about;
    return first === null ? null : { first, last: first + this.#machine.names.extent(first) - 1 };
  }

  isMarked(address: number | null): boolean {
    const { marked } = this;
    return address !== null && marked !== null && marked.first <= address && address <= marked.last;
  }

  /** The instructions that name something, or any of its bytes. */
  usesOf(address: number): Use[] {
    const extent = this.#machine.names.extent(address);
    const found = Array.from({ length: extent }, (_, index) => this.uses.get(address + index) ?? []).flat();
    return found.sort((one, other) => one.by - other.by);
  }

  /**
   * Show what uses an address, and take the keyboard there. If it is in a bank that
   * isn't showing, that pauses and shows it.
   */
  askUses(address: number, bank: number | null = null): void {
    this.about = this.#bringIntoView(address, bank);
    this.show("uses");
    this.wantsFocus = "uses";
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

  /** Go back to where someone was before their last jump, or if there was none, to the processor. */
  leave(): void {
    if (this.canGoBack) return this.goBack();
    this.about = null;
    this.follow();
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
      this.source = null;
      this.sourceFailed = false;
      this.reading = { file: 0, first: 0, above: 0 };
      this.about = this.pointed = this.over = this.#read = null;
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
      for (const card of cardsOf(viewOn(id, this.#setting).body)) {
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
