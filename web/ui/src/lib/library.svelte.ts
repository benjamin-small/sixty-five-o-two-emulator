import { type Entry, Facts, type Form, forms, measure as run, type Measured } from "emu6502-wasm";

// Each file is one of its own on the site. They are fetched once the page has started.
const TEXTS = import.meta.glob<string>("../../../../crates/facts/text/*.md", { query: "?raw", import: "default" });

/** Which file's subject the list has first, and so on. One that isn't here comes last. */
const ORDER = [
  "ideas", "registers", "flags", "instructions", "modes", "memory",
  "c64-memory", "c64-video", "c64-sound", "c64-timers", "nes-memory", "nes-video", "nes-sound", "boards", "undocumented", "debugger",
];

const placeOf = (path: string) => {
  const at = ORDER.findIndex((name) => path.endsWith(`/${name}.md`));
  return at < 0 ? ORDER.length : at;
};

/** Everything there is to explain, by name. */
export class Library {
  readonly facts: Facts;
  readonly entries: Entry[];
  /** The same under what they are about. */
  readonly subjects: { title: string; entries: Entry[] }[];
  #byId: Map<string, Entry>;

  constructor(text: string) {
    this.facts = new Facts(text);
    this.entries = this.facts.entries;
    this.#byId = new Map(this.entries.map((entry) => [entry.id, entry]));
    const titles = [...new Set(this.entries.map(({ subject }) => subject))];
    this.subjects = titles.map((title) => ({ title, entries: this.entries.filter(({ subject }) => subject === title) }));
  }

  entry(id: string): Entry | null {
    return this.#byId.get(id) ?? null;
  }
}

let library: Library | null = $state.raw(null);
let loading: Promise<Library> | null = null;

/** The entries, or null until they have arrived. */
export const theLibrary = (): Library | null => library;

/** Fetch the entries, unless they are here or on their way. */
export function loadLibrary(): Promise<Library> {
  // No second try: browsers remember that a file didn't come, until the page is loaded again.
  loading ??= Promise.all(
    Object.entries(TEXTS).sort(([one], [other]) => placeOf(one) - placeOf(other)).map(([, fetch]) => fetch()),
  ).then(
    (texts) => (library = new Library(texts.join("\n"))),
  );
  return loading;
}

const measured = new Map<number, Measured | null>();

/** What an instruction costs. It is always the same, and finding out takes many runs. */
export function measure(opcode: number): Measured | null {
  let known = measured.get(opcode);
  if (known === undefined) measured.set(opcode, (known = run(opcode)));
  return known;
}

const written = new Map<string, Form[]>();

/** Every way to write an instruction, with what each costs. None for anything else. */
export function waysToWrite(name: string): Form[] {
  let known = written.get(name);
  if (known === undefined) written.set(name, (known = forms(name)));
  return known;
}
