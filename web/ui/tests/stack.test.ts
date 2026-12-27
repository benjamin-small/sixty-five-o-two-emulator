import { C64 } from "emu6502-wasm";
import { expect, test } from "vitest";
import { Names } from "../src/lib/names";
import { stackEntries } from "../src/lib/stack";

test("lists the stack from the top, and spots return addresses", () => {
  const c64 = new C64({ kernal: null, basic: null, characters: null });
  // main: JSR draw / RTS, then draw: PHA
  const code = [0x20, 0x04, 0xc0, 0x60, 0x48];
  c64.writeRam(0xc000, new Uint8Array(code));
  const names = new Names(
    [{ address: 0xc000, name: "main" }, { address: 0xc004, name: "draw" }],
    new Uint8Array([0x00, 0xc0, ...code]),
  );
  c64.change({ cpu: { a: 0x77, sp: 0xff } });
  c64.jumpTo(0xc000);
  expect(stackEntries(c64, names, 9)).toEqual([]);
  c64.stepInstruction();
  c64.stepInstruction();
  expect(stackEntries(c64, names, 9)).toEqual([
    { address: 0x01fd, value: 0x77, returnsTo: null },
    { address: 0x01fe, value: 0x02, returnsTo: { address: 0xc003, where: "main" } },
    { address: 0x01ff, value: 0xc0, returnsTo: null },
  ]);
  expect(stackEntries(c64, names, 1)).toHaveLength(1);
});
