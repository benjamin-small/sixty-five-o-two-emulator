/** A DOS program that comes with the page, as the list of programs shows it. */
export interface Listed {
  id: string;
  title: string;
  description: string;
  /** What to type after its name, such as `<file>`. Empty if it needs nothing. */
  arguments: string;
}

/**
 * The DOS programs that come with the PC. They are in the PC's own download, which the page doesn't fetch before someone
 * picks one of them. So the list is here too, and a test keeps both the same.
 */
export const DOS_PROGRAMS: Listed[] = [
  { id: "keepers-light", title: "Keeper's Light", description: "Light the way home for boats at night.", arguments: "" },
  { id: "count", title: "Count", description: "Counts the lines, words and bytes of a file.", arguments: "<file>" },
  { id: "sort", title: "Sort", description: "Prints the lines that it reads in order.", arguments: "[/R] [/+column]" },
  { id: "find", title: "Find", description: "Prints the lines that have some text in them.", arguments: '[/V] [/C] [/N] "text" [file...]' },
  { id: "debug", title: "Debug", description: "Looks at memory, and assembles and runs small programs.", arguments: "" },
  { id: "masm", title: "Macro Assembler", description: "Turns assembly into an object file.", arguments: "<file>;" },
  { id: "link", title: "Linker", description: "Turns object files into a program.", arguments: "<file>;" },
];
