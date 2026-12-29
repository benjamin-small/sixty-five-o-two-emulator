import { programs } from "emu6502-wasm";

/** One of the page's own programs, by its id. */
export const bundled = (id: "turnip-patrol" | "pellet-eater" | "basic") => programs().find((program) => program.id === id)!;
