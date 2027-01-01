import { dosPrograms } from "emu6502-wasm-pc";
import { expect, test } from "vitest";
import { DOS_PROGRAMS } from "../src/lib/dos-programs";

test("what the page says before it has the PC is what the PC says", () => {
  expect(DOS_PROGRAMS).toEqual(dosPrograms().map(({ id, title, description, arguments: after }) => ({ id, title, description, arguments: after })));
});
