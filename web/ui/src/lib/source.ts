import type { Machine } from "./machine.svelte";
import type { Place } from "./names";

// Each of these is a file of its own on the site, fetched when it is first needed.
const LINES = import.meta.glob<string>("../../../../crates/roms/*/*.lines", { query: "?raw", import: "default" });
const TEXTS = import.meta.glob<string>("../../../../roms/*/*.{s,inc}", { query: "?raw", import: "default" });
const ROOT = "../../../../";

/** How many bytes a `.prg` and a `.nes` have before the program. */
const PRG_HEADER = 2;
const NES_HEADER = 16;
const CARTRIDGE = 0x8000;

export interface SourceFile {
  /** Where it is in this project: `roms/turnip-patrol/raiders.s`. */
  path: string;
  /** Just its name: `raiders.s`. */
  name: string;
  lines: string[];
}

/** A line of source. The first in a file is 1. */
export interface SourcePlace {
  file: number;
  line: number;
}

/** Bytes of the program's file. */
export interface Span {
  first: number;
  size: number;
}

/** A program's source, and which of its lines made which bytes of its file. */
export class Source {
  readonly files: SourceFile[];
  #spans: (Span & SourcePlace)[];
  /** Which spans each line made, by file and line. */
  #made = new Map<string, Span[]>();
  /** The lines of each file that made something, lowest first. */
  #makers: number[][];

  /**
   * `map` is what `scripts/build-games.sh` writes: the names of the files, an empty
   * line, then `0002+3 6:17` for 3 bytes that came from line 17 of file 6.
   */
  constructor(map: string, texts: string[]) {
    const [names, spans] = map.split("\n\n");
    this.files = names.split("\n").map((path, index) => {
      return { path, name: path.split("/").at(-1)!, lines: texts[index].trimEnd().split("\n") };
    });
    this.#spans = spans.trim().split("\n").map((text) => {
      const [, first, size, file, line] = /^(\w+)\+(\d+) (\d+):(\d+)$/.exec(text)!;
      return { first: parseInt(first, 16), size: Number(size), file: Number(file), line: Number(line) };
    });
    for (const { first, size, file, line } of this.#spans) {
      const key = `${file}:${line}`;
      this.#made.set(key, [...(this.#made.get(key) ?? []), { first, size }]);
    }
    this.#makers = this.files.map(() => []);
    for (const key of this.#made.keys()) {
      const [file, line] = key.split(":").map(Number);
      this.#makers[file].push(line);
    }
    this.#makers.forEach((lines) => lines.sort((one, other) => one - other));
  }

  /** The line that made a byte of the program's file, if one did. */
  lineAt(offset: number): SourcePlace | null {
    let [low, high] = [0, this.#spans.length];
    while (low < high) {
      const middle = (low + high) >> 1;
      if (this.#spans[middle].first <= offset) low = middle + 1;
      else high = middle;
    }
    const span = this.#spans[low - 1];
    return span && offset < span.first + span.size ? { file: span.file, line: span.line } : null;
  }

  /** What a line made. A line that is repeated made several things, and most of a file nothing. */
  madeBy({ file, line }: SourcePlace): Span[] {
    return this.#made.get(`${file}:${line}`) ?? [];
  }

  /** This line if it made something, or else the next one that did: a label is about what is under it. */
  makerFrom({ file, line }: SourcePlace): SourcePlace | null {
    const found = this.#makers[file].find((it) => it >= line);
    return found === undefined ? null : { file, line: found };
  }
}

const loaded = new Map<string, Promise<Source>>();

/** Fetch the source of a bundled program. If that fails, the next call tries again. */
export function loadSource(id: string): Promise<Source> {
  const known = loaded.get(id);
  if (known) return known;
  const loading = fetchSource(id);
  loaded.set(id, loading);
  loading.catch(() => loaded.delete(id));
  return loading;
}

async function fetchSource(id: string): Promise<Source> {
  const map = await LINES[`${ROOT}crates/roms/${id}/${id}.lines`]();
  const paths = map.split("\n\n")[0].split("\n");
  return new Source(map, await Promise.all(paths.map((path) => TEXTS[ROOT + path]())));
}

/**
 * Where a program's file has the byte that it put at an address. Without a bank, it goes
 * by the one that shows.
 */
export function offsetOf({ nes, names }: Machine, address: number, bank: number | null = null): number | null {
  if (!nes) {
    const { program } = names;
    const offset = address - (program[0] | (program[1] << 8)) + PRG_HEADER;
    return offset >= PRG_HEADER && offset < program.length ? offset : null;
  }
  const windows = nes.programWindows().filter(({ chip }) => chip === "ProgramRom");
  if (bank !== null) {
    const { size } = windows.at(-1)!;
    return NES_HEADER + bank * size + (address % size);
  }
  const window = windows.find(({ start, size }) => start <= address && address < start + size);
  return window ? NES_HEADER + window.offset + address - window.start : null;
}

/** Where in memory a byte of the program's file is. If its bank isn't showing, where it could be. */
export function placeAt({ nes, names }: Machine, offset: number): Place {
  if (!nes) return { address: (names.program[0] | (names.program[1] << 8)) + offset - PRG_HEADER, bank: null };
  const inRom = offset - NES_HEADER;
  const windows = nes.programWindows().filter(({ chip }) => chip === "ProgramRom");
  const window = windows.find((it) => it.offset <= inRom && inRom < it.offset + it.size);
  if (window) return { address: window.start + inRom - window.offset, bank: null };
  const { size } = windows.at(-1)!;
  return { address: CARTRIDGE + (inRom % size), bank: Math.floor(inRom / size) };
}

/** What part of a line of source is, for its color. */
export type Word = "" | "comment" | "text" | "number" | "flow" | "name" | "label" | "directive";

/** A comment, something in quotes, a number, a word, or anything else. */
const PARTS = /(;.*$)|("[^"]*"?|'[^']'?)|(\$[0-9a-f]+|%[01]+|\b\d+\b)|([@.]?[a-z_]\w*)|(\s+|.)/gi;
const FLOWS = /^(jmp|jsr|rts|rti|brk|bpl|bmi|bvc|bvs|bcc|bcs|bne|beq)$/i;

/** Cut a line of source into words that each have one color. */
export function wordsIn(line: string): { text: string; kind: Word }[] {
  const words: { text: string; kind: Word }[] = [];
  for (const [text, comment, quoted, number, word] of line.matchAll(PARTS)) {
    const end = words.reduce((sum, it) => sum + it.text.length, 0) + text.length;
    const kind: Word = comment ? "comment"
      : quoted ? "text"
      : number ? "number"
      : !word ? ""
      : word.startsWith(".") ? "directive"
      : FLOWS.test(word) ? "flow"
      : /^\s*$/.test(line.slice(0, end - text.length)) && line[end] === ":" ? "label"
      : "name";
    const last = words.at(-1);
    if (last && kind === "" && last.kind === "") last.text += text;
    else words.push({ text, kind });
  }
  return words;
}

/** The instructions of the 6502, which a macro has before any of them is in memory. */
const MNEMONICS = new Set((
  "adc and asl bcc bcs beq bit bmi bne bpl brk bvc bvs clc cld cli clv cmp cpx cpy dec dex dey eor inc inx iny jmp " +
  "jsr lda ldx ldy lsr nop ora pha php pla plp rol ror rti rts sbc sec sed sei sta stx sty tax tay tsx txa txs tya"
).split(" "));

/**
 * What each word of a line is about: `name` if it stands for an address, `instruction` or `operand` for parts of the
 * instruction that the line made, or else an entry's id. `mnemonic` is that of the instruction, if it made one.
 */
export function aboutWords(words: { text: string; kind: Word | "routine" | "variable"; address: number | null }[], mnemonic: string): (string | undefined)[] {
  let isInstruction = false;
  return words.map(({ text, kind, address }) => {
    if (kind === "" || kind === "comment") return undefined;
    if (address !== null) return "name";
    const word = text.toLowerCase();
    if (!isInstruction && word === mnemonic.toLowerCase()) {
      isInstruction = true;
      return "instruction";
    }
    if (isInstruction) return "operand";
    if (kind === "directive") return "debugger/directive";
    if (kind === "text" || kind === "number") return undefined;
    if (MNEMONICS.has(word)) return word;
    return text.length > 1 ? "debugger/name" : undefined;
  });
}
