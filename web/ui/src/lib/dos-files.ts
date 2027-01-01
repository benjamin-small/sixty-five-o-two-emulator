/** A file that someone chose or dropped. */
export interface Chosen {
  /** Where it was, such as `game/maps/one.map`. For a single file, just its name. */
  path: string;
  file: File;
}

export interface Sorted {
  /** The DOS names of those that can be started, in order. */
  programs: string[];
  files: { name: string; file: File }[];
  /** What DOS can't have, as it was called. */
  others: string[];
  /** Files that would have the same DOS name, and where they were. None of them is in `files`. */
  clashes: { name: string; paths: string[] }[];
}

/** What computers put in folders by themselves. */
const CLUTTER = /^(\..*|thumbs\.db|desktop\.ini)$/i;
const PROGRAM = /\.(COM|EXE)$/;
/** How many of the files that were left out to name. */
const NAMED = 4;

/** Whether the page should take a file for a DOS program, by its name. */
export const isDosProgram = (name: string) => PROGRAM.test(name.toUpperCase());

/** Find out what someone's files are. `dosName` gives a file's name as DOS has it, or nothing. */
export function sortOut(chosen: Chosen[], dosName: (name: string) => string | undefined): Sorted {
  const sorted: Sorted = { programs: [], files: [], others: [], clashes: [] };
  const byName = new Map<string, Chosen[]>();
  for (const { path, file } of chosen) {
    if (CLUTTER.test(file.name)) continue;
    // The first folder is the one that was chosen.
    const inside = path.split("/").slice(1).join("/") || path;
    const name = inside.includes("/") ? undefined : dosName(file.name);
    if (!name) sorted.others.push(inside);
    else byName.set(name, [...(byName.get(name) ?? []), { path, file }]);
  }
  for (const [name, same] of byName) {
    if (same.length > 1) sorted.clashes.push({ name, paths: same.map(({ path }) => path) });
    else {
      sorted.files.push({ name, file: same[0].file });
      if (isDosProgram(name)) sorted.programs.push(name);
    }
  }
  sorted.programs.sort();
  return sorted;
}

/** Say which files DOS couldn't tell apart, or nothing if it can. */
export function clashing(clashes: Sorted["clashes"]): string {
  return clashes.map(({ name, paths }) => `In DOS, ${paths.join(" and ")} would have the same name, ${name}. Choose only one of them.`).join(" ");
}

/** Say which files were left out, or nothing if none were. */
export function leftOut(others: string[]): string {
  if (others.length === 0) return "";
  const named = others.slice(0, others.length > NAMED + 1 ? NAMED : others.length);
  const rest = others.length - named.length;
  const list = rest > 0 ? `${named.join(", ")} and ${rest} more` : named.join(", ");
  return `Left out: ${list}. DOS names have up to 8 letters and 3 after a dot, and folders inside a folder don't work here yet.`;
}

/** All files in what someone dropped, folders included. Call it at once, as the browser forgets them afterwards. */
export async function dropped(data: DataTransfer): Promise<Chosen[]> {
  const entries = Array.from(data.items, (item) => item.webkitGetAsEntry?.() ?? null);
  const files = Array.from(data.files, (file) => ({ path: file.name, file }));
  // Without a folder among them, the files are all there is.
  if (!entries.some((entry) => entry?.isDirectory)) return files;
  return (await Promise.all(entries.map((entry) => (entry ? read(entry) : [])))).flat();
}

async function read(entry: FileSystemEntry): Promise<Chosen[]> {
  if (entry.isFile) {
    const file = await new Promise<File>((done, failed) => (entry as FileSystemFileEntry).file(done, failed));
    return [{ path: entry.fullPath.replace(/^\//, ""), file }];
  }
  const reader = (entry as FileSystemDirectoryEntry).createReader();
  const inside: FileSystemEntry[] = [];
  // It gives some at a time, and none once that was all.
  for (;;) {
    const some = await new Promise<FileSystemEntry[]>((done, failed) => reader.readEntries(done, failed));
    if (some.length === 0) break;
    inside.push(...some);
  }
  return (await Promise.all(inside.map(read))).flat();
}
