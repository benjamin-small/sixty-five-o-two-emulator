// A sample. The real one would be read by a library crate, which the command line would share.
import text from "../../../../openspec/changes/add-explanations/sample.md?raw";

/** Some of a register's bits. */
export interface Bits {
  /** The highest and the lowest of them. */
  high: number;
  low: number;
  name: string;
  does: string;
}

/** What an entry says about one thing. */
export interface Entry {
  id: string;
  /** `LDA`, or `The stack`. */
  name: string;
  /** What the name is short for, or nothing. */
  meaning: string;
  /** What it is, in a sentence or two. */
  short: string;
  /** The rest, a paragraph each. */
  more: string[];
  bits: Bits[];
  /** Other entries. */
  see: string[];
  /** Part of a guide in `docs`, or nothing. */
  guide: string;
  /** Things to run, and what has to come of them. */
  checks: string[];
  /** Two instructions, the first of which takes less time. */
  quicker: [string, string][];
}

/** Read a file of entries: a heading each, a block with its facts, then what it says. */
export function readEntries(text: string): Entry[] {
  return text.split(/^## /m).slice(1).map((part) => {
    const [, heading, block, body] = /^(.*)\n+```fact\n([\s\S]*?)```\n([\s\S]*)$/.exec(part)!;
    const lines = block.trim().split("\n").map((line) => /^(\w+): (.*)$/.exec(line)!.slice(1));
    const all = (key: string) => lines.filter(([name]) => name === key).map(([, value]) => value);
    const parts = body.trim().split(/\n{2,}/);
    const [short, ...more] = parts.filter((it) => !it.startsWith("|")).map((it) => it.replace(/\s+/g, " "));
    const table = parts.find((it) => it.startsWith("|"));
    const [name, meaning = ""] = heading.split(": ");
    return {
      id: all("id")[0], name, meaning, short, more,
      bits: table ? table.split("\n").slice(2).map(readBits) : [],
      see: all("see").flatMap((it) => it.split(", ")),
      guide: all("guide")[0] ?? "",
      checks: all("check"),
      quicker: all("quicker").map((it) => it.split(" than ") as [string, string]),
    };
  });
}

function readBits(row: string): Bits {
  const [which, name, does] = row.split("|").slice(1).map((cell) => cell.trim());
  const [one, other = one] = which.split("-").map(Number);
  return { high: Math.max(one, other), low: Math.min(one, other), name, does };
}

export const ENTRIES = readEntries(text);
const byId = new Map(ENTRIES.map((entry) => [entry.id, entry]));

export const entryOf = (id: string): Entry | null => byId.get(id) ?? null;

/** Text cut at what is in `backquotes` or *asterisks*. */
export function spans(text: string): { text: string; kind: "" | "code" | "title" }[] {
  return text.split(/(`[^`]+`|\*[^*]+\*)/).filter(Boolean).map((part) =>
    part[0] === "`" ? { text: part.slice(1, -1), kind: "code" } : part[0] === "*" ? { text: part.slice(1, -1), kind: "title" } : { text: part, kind: "" },
  );
}
