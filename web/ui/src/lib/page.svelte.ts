import { type Block, type ChipName, programs, type Use } from "emu6502-wasm";
import { type Place as Whereabouts, readAddress, writeAddress } from "./address";
import { cardAt, evened, folded, isPointless, moved, resized, titleOf, type Moved, type Place as PanePlace } from "./arrange";
import { keyOf, type Arrangements } from "./arrangements";
import { Machine } from "./machine.svelte";
import type { Names } from "./names";
import { DATA, START as CODE, type Layout } from "./listing";
import type { CodePlace, Listing, Shown } from "./panels";
import { loadSource, offsetOf, placeAt, type Source, type SourcePlace } from "./source";
import { cardsOf, TABS, VIEWS, viewOn, viewsOf, type Card, type Group, type PanelName, type Setting, type View, type ViewId } from "./views";

/** The byte panel starts at a multiple of this. */
const LINE = 16;
/** How many places to remember in the code. */
const MOST_PLACES = 100;
/** How many blocks of a routine to draw. Ours have fewer than 40, but what isn't really code can go on and on. */
export const MOST_BLOCKS = 200;

/** Where someone is in the code panel. */
interface Place {
  /** The chosen line. */
  line: number | null;
  /** Whether it keeps the processor in view. */
  following: boolean;
  /** The first line in view, and how many pixels of it are above the edge. If its name shows above it, less than 0. */
  first: number;
  above: number;
  /** The segment that is shown, for a computer that has those. */
  segment: number | null;
}

/** Each view's panes as someone has them, by `keyOf`. */
type Arranged = Record<string, Group | null | undefined>;

/** What people can say about an address. */
export type Field = "name" | "comment";

/** A place to name or write about, and which of the two to start with. */
export interface Noting {
  address: number;
  bank: number | null;
  field: Field;
}

/** Where someone is in the source. */
interface Reading {
  file: number;
  /** The first line in view, from 0, and how many pixels of it are above the edge. */
  first: number;
  above: number;
}

/** A routine for the graph. Without blocks, there is no code there. */
export interface Routine {
  start: number;
  blocks: Block[];
  /** The address of every instruction in it. */
  addresses: Set<number>;
}

/** Part of one of a cartridge's chips. */
export interface Piece {
  chip: ChipName;
  offset: number;
  size: number;
}

/** For a computer whose routines nothing finds yet. */
const NO_ROUTINE: Routine = { start: 0, blocks: [], addresses: new Set() };

const START: Place = { line: null, following: true, first: 0, above: 0, segment: null };

/**
 * What the page is showing: which view, and which part of memory. Kept apart
 * from the panels, so that it stays put when the view changes.
 */
export class Page {
  #view: ViewId = $state("play");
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
  /** The panel that is open in each card with tabs, by the card and the computer. */
  #open: Record<string, PanelName> = $state({});
  /** How many bytes the byte panel has room for. */
  showing = 0;
  /** Whether routines are listed by how busy they are, and not by the file they are in. */
  busiestFirst = $state(false);
  /** Whether there is room for the code and its source beside each other. */
  isWide = $state(false);
  /** Whether someone is taking a lesson, which then has a pane. */
  hasLesson = $state(false);
  /** Whether there is room for panes side by side. In one column they are always where they usually are. */
  hasRoom = $state(true);
  /** How someone has arranged the panes of each view, if they have. */
  #own: Arranged = $state.raw({});
  /** The same while the address asks for the usual panes, which is only for now. */
  #forNow: Arranged = $state.raw({});
  /** Whether the address asked for that. */
  usualPanes = $state(false);
  /** What each view was before its panes were put back, until something else changes. */
  #before: Arranged = $state.raw({});
  /** The card that someone made as large as the window, if it is still there. */
  #filling: string | null = $state(null);
  /** What just happened to the panes, for those who can't see it. */
  said = $state("");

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
  /** What someone is naming or writing about, or the list of all they did, or null. */
  noting: Noting | "all" | null = $state.raw(null);
  /** What should take the keyboard: the code, its graph, or the list of uses. */
  wantsFocus: "code" | "graph" | "uses" | null = $state(null);
  /** How large the graph is drawn, or null for as large as fits. */
  graphSize: number | null = $state(null);

  /** What the page shows. */
  #machine: Shown = $state.raw(null!);
  #arrangements: Arrangements | null;
  #lastListing: Listing | undefined;
  /** What is code, what is data, and where each row of the code begins. The same object until something moves. */
  listing: Listing = $derived.by(() => {
    const machine = this.#machine;
    machine.steady;
    machine.names;
    const place = () => {
      // Someone who stays somewhere stays in its segment. Going anywhere else finds the one for that.
      if (this.wanted !== null) return { address: this.wanted, segment: null };
      const { following, first, segment } = this.code;
      return following ? { address: machine.look.at, segment: null } : { address: first, segment };
    };
    return (this.#lastListing = machine.panels.layOut(this.#lastListing, place));
  });
  #lastRoutine: (Routine & { launch: object; banks: string; text: string }) | undefined;
  /**
   * The routine that the graph is of: the one that the chosen line is in, or else the processor.
   * While a program runs it stays the same, as nobody could follow that. The same object until
   * something in it changes.
   */
  routine: Routine = $derived.by(() => {
    const machine = this.#six;
    if (!machine) return NO_ROUTINE;
    const { starts, kinds, names, banks } = this.listing as Layout;
    machine.steady;
    const { computer, running } = machine;
    const last = this.#lastRoutine?.launch === names.launch && this.#lastRoutine.banks === banks ? this.#lastRoutine : undefined;
    let start = last?.start ?? 0;
    // Data is nothing to stay at.
    if (!last || last.blocks.length === 0 || !running || this.code.line !== null) {
      const { place } = this;
      const row = starts[this.listing.rowOf(place)];
      const isCode = kinds[row] !== DATA;
      // Without names, one that is shown already counts for more than one that would start right here.
      const address = last?.addresses.has(place) ? place : row;
      const found = isCode ? computer.routineAt(address) : row;
      if (found !== address || !last?.addresses.has(address)) start = found;
      if (!isCode) return (this.#lastRoutine = { start, blocks: [], addresses: new Set(), launch: names.launch, banks, text: "" });
    }
    const blocks = computer.blocks(start, MOST_BLOCKS);
    const text = JSON.stringify(blocks.map(({ lines, ways }) => [lines.map(({ address, text }) => `${address} ${text}`), ways]));
    if (last?.start === start && last.text === text) return last;
    const addresses = new Set(blocks.flatMap(({ lines }) => lines.map(({ address }) => address)));
    return (this.#lastRoutine = { start, blocks, addresses, launch: names.launch, banks, text });
  });
  /** The instructions that name each address, lowest first. */
  uses: Map<number, Use[]> = $derived.by(() => {
    const uses = new Map<number, Use[]>();
    const machine = this.#six;
    if (!machine) return uses;
    // Laying it out finds the code.
    this.listing;
    machine.steady;
    for (const use of machine.computer.uses()) {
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
  #computer: Shown["kind"];
  /** The 6502 program that `watched` is about. */
  #watchedIn: Uint8Array;
  /** When and where the processor last stopped. */
  #stopped = "";

  constructor(machine: Shown, arrangements: Arrangements | null = null) {
    this.#machine = machine;
    this.#arrangements = arrangements;
    this.takeKept(null);
    this.#names = machine.names;
    this.#watchedIn = machine.names.program;
    this.#computer = machine.kind;
  }

  /** The machine, if that is a C64 or an NES, for what only they have here. */
  get #six(): Machine | null {
    return this.#machine instanceof Machine ? this.#machine : null;
  }

  /** Whether that is the machine which shows. */
  isOn(machine: Shown): boolean {
    return this.#machine === machine;
  }

  /** Show another machine. The view, and how its panes are arranged, stay as they are. */
  turnOn(machine: Shown): void {
    if (machine === this.#machine) return;
    this.#machine = machine;
    this.#filling = null;
    this.wanted = null;
    this.noting = null;
    this.keepUp();
  }

  get view(): ViewId {
    return this.#view;
  }

  set view(view: ViewId) {
    if (view !== this.#view) this.#filling = null;
    this.#view = view;
  }

  /** The view, with the panels that what runs has, as someone has arranged them. */
  get layout(): View {
    return this.#layoutOf(this.view);
  }

  #layoutOf(id: ViewId): View {
    return viewOn(id, this.#setting, (this.hasRoom && this.#mine[keyOf(id, this.#machine.kind)]) || undefined);
  }

  get #setting(): Setting {
    return { computer: this.#machine.kind, hasSource: Boolean(this.#six?.program), hasLesson: this.hasLesson, isWide: this.isWide };
  }

  // The code panel

  /** Keep the processor in view again. */
  follow(): void {
    this.code = { ...this.code, line: null, following: true };
  }

  /** Choose a line that is in view, and stay there. That also chooses what it names. */
  choose(line: number | null): void {
    this.code = { ...this.code, line, following: false, segment: this.listing.segment ?? null };
    if (line !== null) this.about = this.targetOf(line) ?? (this.#machine.names.at(line) ? line : null);
  }

  /** The address that the instruction on a line names, if it does. */
  targetOf(line: number): number | null {
    return this.placeNamedBy(line)?.address ?? null;
  }

  /** The same, with the segment that the instruction goes on in. */
  placeNamedBy(line: number): CodePlace | null {
    const { kinds, segment } = this.listing;
    const start = this.#startOf(line);
    return kinds[start] === DATA ? null : this.#machine.panels.targetOf(start, segment ?? null);
  }

  /**
   * Where the instruction that a line stands for starts. The graph has lines for some that are
   * inside another, where the code has only the one around them.
   */
  #startOf(line: number): number {
    const { kinds, starts } = this.listing;
    if (kinds[line] === CODE || !this.listing.has(line)) return line;
    if (kinds[line] !== DATA && this.#isShowing("graph") && this.routine.addresses.has(line)) return line;
    return starts[this.listing.rowOf(line)];
  }

  /**
   * The line that buttons and keys are about. While it runs, that must be chosen.
   * In a row of data it can be any byte, as that may turn out to be code once it runs.
   */
  get subject(): number | null {
    const { line, following } = this.code;
    if (line === null) return this.#machine.running || !following ? null : this.#machine.look.at;
    const start = this.#startOf(line);
    return this.listing.kinds[start] === DATA ? line : start;
  }

  /** The line that the source and the lists beside the code go by: that one, or wherever the processor is. */
  get place(): number {
    return this.code.line ?? this.#machine.look.at;
  }

  /**
   * Go to an address in the code, and remember the way back. If it is in a bank
   * that isn't showing, that pauses and shows it. On a PC it can be in a given segment.
   */
  goToCode(place: number, bank: number | null = null, segment: number | null = null): void {
    if (this.#machine.panels.whyNoCode(place)) return;
    const address = this.#bringIntoView(place, bank);
    this.#back = [...this.#back, this.code].slice(-MOST_PLACES);
    this.#forward = [];
    this.#machine.panels.visit(address, segment);
    this.wanted = address;
    this.choose(address);
    // That is of any code there is, and the code is for the rest.
    if (this.#isShowing("graph")) {
      const { kinds, starts } = this.listing;
      if (kinds[starts[this.listing.rowOf(address)]] === DATA) this.show("code");
      return;
    }
    // The source can't show what it didn't make.
    if (this.source && !this.lineOf(address)) this.show("code");
    // Neither might be in view, if someone has folded them.
    else if (this.view !== "play" && !this.#isShowing("code") && !this.#isShowing("source")) this.show("code");
  }

  /**
   * Show the bank that an address was in, and find the address there now. Some
   * cartridges can have the same bank in more than one place.
   */
  #bringIntoView(address: number, bank: number | null): number {
    if (bank === null || this.#machine.names.isShowing({ address, bank })) return address;
    const start = this.#six?.lookAtBank(bank) ?? null;
    // It just stopped, and would go to where the processor is.
    this.keepUp();
    const window = this.#six?.nes?.programWindows().find((it) => it.start === start);
    return window ? window.start + (address % window.size) : address;
  }

  /** Show the chosen line in the graph or in the code, and take the keyboard there. */
  turnTo(panel: "code" | "graph"): void {
    const { line } = this.code;
    if (panel === "code" && line !== null && this.listing.kinds[line] !== DATA) this.choose(this.listing.starts[this.listing.rowOf(line)]);
    this.wanted = this.code.line;
    this.show(panel);
    this.wantsFocus = panel;
  }

  /** Take the keyboard to the graph if that shows, or else to the code. */
  focusCode(): void {
    this.wantsFocus = this.#isShowing("graph") ? "graph" : "code";
  }

  /** Go to the start of one of the program's banks. */
  goToBank(bank: number): void {
    const address = this.#six?.lookAtBank(bank) ?? null;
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
    const program = this.#six?.program;
    if (!program || this.source) return;
    this.sourceFailed = false;
    try {
      const source = await loadSource(program.id);
      if (this.#six?.program === program) this.source = source;
    } catch {
      if (this.#six?.program === program) this.sourceFailed = true;
    }
  }

  /** The line of source that made what is at an address, if there is one. */
  lineOf(address: number, bank: number | null = null): SourcePlace | null {
    const machine = this.#six;
    const offset = machine && this.source && offsetOf(machine, address, bank);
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
    const machine = this.#six;
    if (!machine) return;
    const maker = source?.makerFrom(line);
    const spans = maker ? source!.madeBy(maker) : [];
    if (spans.length === 0) {
      this.#read = { ...line, address: this.code.line, isEmpty: true };
      return;
    }
    // What is repeated is in several places. Take one that shows, if there is one.
    const places = spans.map(({ first }) => placeAt(machine, first));
    const { address, bank } = places.find((it) => it.bank === null) ?? places[0];
    if (bank === null) {
      this.choose(address);
      this.wanted = address;
    } else this.goToCode(address, bank);
    this.#read = { file: line.file, line: line.line, address: this.code.line, isEmpty: false };
  }

  /**
   * Let someone name an address, or write about it. Without a bank, that is for the one that shows
   * now. A PC's programs can't have names yet.
   */
  note(address: number, field: Field, bank: number | null = null): void {
    if (!this.#six) return;
    this.noting = { address, bank: bank ?? this.#six.bankAt(address) ?? null, field };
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

  /** Take the keyboard from the uses back to the code, also if that is under them. */
  leaveUses(): void {
    const isUnder = cardsOf(this.layout.body).some(({ panels }) => panels.includes("uses") && panels.includes("code"));
    const showsAny = (["code", "graph", "source"] as const).some((panel) => this.#isShowing(panel));
    if (isUnder || !showsAny) this.show("code");
    this.focusCode();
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
    this.#keepInView();
  }

  goForward(): void {
    if (!this.canGoForward) return;
    this.#back = [...this.#back, this.code];
    this.code = this.#forward.at(-1)!;
    this.#forward = this.#forward.slice(0, -1);
    this.#keepInView();
  }

  /** What was chosen in the graph may never have been in view in the code, for when that shows again. */
  #keepInView(): void {
    if (this.#isShowing("graph")) this.wanted = this.code.line;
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
    const { names, running, look, panels, kind } = this.#machine;
    const before = this.#names;
    // Someone who names something is still looking at the same program.
    this.#names = names;
    if (names.launch !== before.launch) {
      if (kind !== "pc" && names.program !== this.#watchedIn) {
        this.watched = [];
        this.#watchedIn = names.program;
      }
      this.#back = this.#forward = [];
      this.code = START;
      this.shapes = null;
      this.sprite = null;
      this.source = null;
      this.sourceFailed = false;
      this.reading = { file: 0, first: 0, above: 0 };
      this.about = this.pointed = this.over = this.#read = null;
      if (kind !== this.#computer) this.selected = this.top = panels.firstByte;
      this.#computer = kind;
    }
    const stopped = running ? "" : `${panels.moment} ${look.at}`;
    if (stopped && stopped !== this.#stopped) this.follow();
    this.#stopped = stopped;
  }

  // Tabs

  /** Which of a card's tabs is open. */
  tab(card: Card): PanelName {
    const open = this.#open[this.#keyOf(card)];
    return open && card.panels.includes(open) ? open : card.panels[0];
  }

  /**
   * Bring a panel to the front, in every view that has it in a tab. In this view that also
   * opens its pane, and ends another one filling the window.
   */
  show(panel: PanelName): void {
    this.#openEverywhere(panel);
    const card = cardsOf(this.layout.body).find(({ panels }) => panels.includes(panel));
    if (!card) return;
    if (card.folded) this.fold(card, false);
    if (this.filling !== card.id) this.#filling = null;
  }

  /** Whether this view has a panel, be it behind a tab. */
  has(panel: PanelName): boolean {
    const { bar, top, body, foot } = this.layout;
    return [...bar, ...top, ...cardsOf(body), ...foot].some(({ panels }) => panels.includes(panel));
  }

  /** Open a tab. It is open in the other views too, if they have it in one. */
  openTab(card: Card, panel: PanelName): void {
    this.#open[this.#keyOf(card)] = panel;
    this.#openEverywhere(panel);
  }

  #openEverywhere(panel: PanelName): void {
    for (const id of Object.keys(VIEWS) as ViewId[]) {
      for (const card of cardsOf(this.#layoutOf(id).body)) {
        if (card.tabs && card.panels.includes(panel)) this.#open[this.#keyOf(card)] = panel;
      }
    }
  }

  // The first tab differs from computer to computer, so what is open does too.
  #keyOf(card: Card): string {
    return `${card.id} ${this.#setting.computer}`;
  }

  /** Whether a panel can be seen now, as far as tabs, folding and filling the window go. */
  #isShowing(panel: PanelName): boolean {
    const card = cardsOf(this.layout.body).find(({ panels }) => panels.includes(panel));
    return card !== undefined && !card.folded && this.tab(card) === panel && (this.filling ?? card.id) === card.id;
  }

  // Arranging the panes

  get #mine(): Arranged {
    return this.usualPanes ? this.#forNow : this.#own;
  }

  /** What this view's arrangement goes by. */
  get #key(): string {
    return keyOf(this.view, this.#machine.kind);
  }

  /** The whole arrangement of this view, with what doesn't show now. */
  get #body(): Group {
    return this.#mine[this.#key] ?? viewsOf(this.#machine.kind)[this.view].body;
  }

  /** `keep` is false while a boundary is on its way somewhere. */
  #arrange(body: Group | null, keep = true): void {
    const key = this.#key;
    const next = { ...this.#mine, [key]: body };
    if (this.usualPanes) this.#forNow = next;
    else this.#own = next;
    if (!keep) return;
    if (!this.usualPanes) this.#arrangements?.keep(this.view, body, this.#machine.kind);
    this.#before = { ...this.#before, [key]: undefined };
  }

  /** Whether someone has changed this view's panes, so that they can be put back. */
  get isArranged(): boolean {
    return Boolean(this.#mine[this.#key]);
  }

  /** Whether they were just put back, which can be undone. */
  get canUndo(): boolean {
    return Boolean(this.#before[this.#key]);
  }

  /** Whether someone has their own panes in this view, and the address asked for the usual ones. */
  get hasOwnPanes(): boolean {
    return this.usualPanes && Boolean(this.#own[this.#key]);
  }

  /** Put every pane of this view back where it usually is. */
  putBack(): void {
    const before = this.#mine[this.#key];
    this.#filling = null;
    this.#arrange(null);
    this.#before = { ...this.#before, [this.#key]: before ?? undefined };
    this.said = "Every pane is back where it usually is.";
  }

  undoPutBack(): void {
    const before = this.#before[this.#key];
    if (before) this.#arrange(before);
    this.said = "The panes are as you had them.";
  }

  /** Take what is kept under a key, as another of the browser's tabs may have changed it, or with null, all there is. */
  takeKept(key: string | null): void {
    for (const computer of ["c64", "pc"] as const) {
      for (const view of Object.keys(VIEWS) as ViewId[]) {
        const its = keyOf(view, computer);
        if (!this.#arrangements || !VIEWS[view].isWindow || (key !== null && key !== its)) continue;
        this.#own = { ...this.#own, [its]: this.#arrangements.load(view, computer) };
        if (!this.usualPanes) this.#before = { ...this.#before, [its]: undefined };
      }
    }
  }

  useOwnPanes(): void {
    this.usualPanes = false;
    this.#filling = null;
    this.said = "The panes are as you had them.";
  }

  /** Take new sizes for a row or column. `keep` is false until someone lets go. */
  resize(group: string, sizes: Parameters<typeof resized>[2], keep: boolean): void {
    this.#arrange(resized(this.#body, group, sizes), keep);
  }

  /** Put one boundary back where it usually is. */
  evenOut(group: string, boundary: number): void {
    const usual = viewOn(this.view, this.#setting).body;
    this.#arrange(evened(this.#body, this.layout.body, usual, group, boundary));
  }

  /** The state of this view's panes, to go back to with `restore`. */
  get arrangement(): Group | null {
    return this.#mine[this.#key] ?? null;
  }

  restore(arrangement: Group | null): void {
    // Nothing on the way there was kept, so what can be undone is still the same.
    this.#arrange(arrangement, false);
  }

  fold(card: Card, fold: boolean): void {
    if (fold && this.filling === card.id) this.#filling = null;
    this.#arrange(folded(this.#body, card.id!, fold, this.#setting));
    this.said = `${titleOf(card)}: ${fold ? "folded" : "open"}.`;
  }

  /** The id of the card that fills the window, or null. */
  get filling(): string | null {
    return this.#filling && this.hasRoom && cardAt(this.layout.body, this.#filling) ? this.#filling : null;
  }

  /** Have a card fill the window, or with null, have all of them again. */
  fill(card: Card | null): void {
    if (card?.folded) this.fold(card, false);
    this.#filling = card?.id ?? null;
    this.said = card ? `${titleOf(card)} fills the window.` : "All panes show again.";
  }

  canMove(what: Moved, place: PanePlace): boolean {
    return !isPointless(this.layout.body, what, place);
  }

  /** Move a panel or a card. A panel that moves is open where it gets to. */
  move(what: Moved, place: PanePlace): void {
    if (!this.canMove(what, place)) return;
    const { body } = this.layout;
    const from = cardsOf(body).find((card) => ("panel" in what ? card.panels.includes(what.panel) : card.id === what.card))!;
    const panel = "panel" in what ? what.panel : this.tab(from);
    const target = "into" in place ? place.into : place.beside;
    const to = target === null ? "everything" : titleOf(cardAt(body, target)!);
    this.#filling = null;
    this.#arrange(moved(this.#body, body, what, place, this.#setting));
    const card = cardsOf(this.layout.body).find(({ panels }) => panels.includes(panel))!;
    this.openTab(card, panel);
    const name = "panel" in what ? (TABS[panel] ?? "Screen") : titleOf(from);
    const where = "into" in place ? "is now in tabs with" : { left: "is now to the left of", right: "is now to the right of", above: "is now above", below: "is now below" }[place.side];
    this.said = from.id === target && "into" in place ? `${name} is now tab ${card.panels.indexOf(panel) + 1} of ${card.panels.length}.` : `${name} ${where} ${to}.`;
  }

  /** Choose a byte, with its line at the top if it wasn't in view. */
  goTo(place: number, bank: number | null = null): void {
    const address = this.#bringIntoView(place, bank);
    this.selected = address;
    if (address >= this.top && address < this.top + this.showing) return;
    this.top = Math.min(address - (address % LINE), this.#machine.panels.addresses.size - this.showing);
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
    this.usualPanes = place.usualPanes === true;
    this.#forNow = {};
    this.#filling = null;
    const program = programs().find(({ id }) => id === place.program);
    if (program && this.#six && program.id !== this.#six.program?.id) this.#six.start(program);
  }

  /** What to call what runs in an address, if it comes with the page. */
  get #programId(): string | null {
    return this.#machine instanceof Machine ? (this.#machine.program?.id ?? null) : this.#machine.id;
  }

  /** The address that brings someone back here. */
  get address(): string {
    return writeAddress(this.whereabouts);
  }

  /** The same, in parts. */
  get whereabouts(): Whereabouts {
    return { view: this.view, program: this.#programId, ...(this.usualPanes ? { usualPanes: true } : {}) };
  }
}
