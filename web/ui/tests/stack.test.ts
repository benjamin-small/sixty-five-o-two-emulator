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
    { address: 0x01fd, value: 0x77, returnsTo: null, isFlags: false },
    { address: 0x01fe, value: 0x02, returnsTo: { address: 0xc003, where: "main" }, isFlags: false },
    { address: 0x01ff, value: 0xc0, returnsTo: null, isFlags: false },
  ]);
  expect(stackEntries(c64, names, 1)).toHaveLength(1);
});

test("two bytes that only look like a return address aren't one", () => {
  const c64 = new C64({ kernal: null, basic: null, characters: null });
  // LDA #$C0 / PHA / LDA #$07 / PHA, and at C005 a JSR, whose last byte is C007
  c64.writeRam(0xc000, new Uint8Array([0xa9, 0xc0, 0x48, 0xa9, 0x07, 0x48]));
  c64.poke(0xc005, 0x20);
  c64.change({ cpu: { sp: 0xff } });
  c64.poke(0x01ff, 0xc0);
  c64.poke(0x01fe, 0x07);
  c64.change({ cpu: { sp: 0xfd } });
  const entries = stackEntries(c64, new Names([], new Uint8Array(2)), 9);
  expect(entries.map(({ returnsTo }) => returnsTo)).toEqual([null, null]);
});

test("knows the flags that an interrupt left", () => {
  const c64 = new C64({ kernal: null, basic: null, characters: null });
  c64.change({ cpu: { sp: 0xff } });
  // BRK, by way of a vector to C100
  c64.poke(0xc000, 0x00);
  c64.poke(0xffff, 0xc1);
  c64.jumpTo(0xc000);
  c64.stepInstruction();
  const [flags, back] = stackEntries(c64, new Names([], new Uint8Array(2)), 9);
  expect([flags.isFlags, flags.returnsTo]).toEqual([true, null]);
  expect([back.isFlags, back.returnsTo?.address]).toEqual([false, 0xc002]);
});
