import { programs } from "emu6502-wasm";
import { beforeEach, expect, test } from "vitest";
import { hex4 } from "../src/lib/hex";
import { Machine } from "../src/lib/machine.svelte";
import { aboutWords, loadSource, offsetOf, placeAt, Source, wordsIn } from "../src/lib/source";
import { bundled } from "./bundled";

let machine: Machine;
beforeEach(() => {
  machine = new Machine();
  machine.refresh(0);
  machine.pause();
});

test("every bundled program has source, and each routine is on the line that names it", async () => {
  for (const program of programs()) {
    machine.start(program);
    machine.pause();
    const source = await loadSource(program.id);
    for (const { address, bank, name, code } of program.labels) {
      if (!code) continue;
      const line = source.lineAt(offsetOf(machine, address, bank ?? null)!);
      expect(line, name).not.toBeNull();
      const { lines } = source.files[line!.file];
      // Its label is on that line or just above, with nothing in between that makes something.
      let at = line!.line;
      // Several can name one place, and one of them may be where something else ends.
      const names = program.labels.filter((it) => it.address === address && it.bank === bank).map((it) => it.name);
      const found = () => new RegExp(`^(${names.join("|")})\\b`, "i").test(lines[at - 1]);
      while (at > 1 && !found() && (at === line!.line || source.madeBy({ file: line!.file, line: at }).length === 0)) at--;
      expect(found(), `${program.name}: ${name} at ${hex4(address)}`).toBe(true);
    }
  }
});

test("a place in the file and a place in memory lead to each other", () => {
  machine.start(bundled("turnip-patrol"));
  const start = machine.names.find("take_turnip")!;
  expect(placeAt(machine, offsetOf(machine, start)!)).toEqual({ address: start, bank: null });
  expect(offsetOf(machine, 0xe000)).toBeNull();
  expect(offsetOf(machine, 0x0010)).toBeNull();

  machine.start(bundled("deep-roots"));
  // The last bank always shows at C000. Others may not be there.
  expect(offsetOf(machine, 0xc000)).toBe(16 + 7 * 0x4000);
  expect(offsetOf(machine, 0x8123, 3)).toBe(16 + 3 * 0x4000 + 0x123);
  const showing = machine.nes!.bankAt(0x8000)!;
  const other = showing === 3 ? 4 : 3;
  expect(placeAt(machine, 16 + other * 0x4000 + 0x123)).toEqual({ address: 0x8123, bank: other });
  expect(placeAt(machine, 16 + showing * 0x4000 + 0x123)).toEqual({ address: 0x8123, bank: null });
  expect(offsetOf(machine, 0x0010)).toBeNull();
});

test("a label is about the line under it", () => {
  const source = new Source("a.s\nb.s\n\n0002+2 0:3\n0004+1 0:5\n0005+3 1:1\n", ["; Hello\nstart:\n  lda #1\n\n  rts\n", "  jmp start\n"]);
  expect(source.files.map(({ name, lines }) => [name, lines.length])).toEqual([["a.s", 5], ["b.s", 1]]);
  expect(source.makerFrom({ file: 0, line: 1 })).toEqual({ file: 0, line: 3 });
  expect(source.makerFrom({ file: 0, line: 4 })).toEqual({ file: 0, line: 5 });
  expect(source.makerFrom({ file: 1, line: 2 })).toBeNull();
  expect(source.lineAt(3)).toEqual({ file: 0, line: 3 });
  expect(source.lineAt(8)).toBeNull();
  expect(source.lineAt(0)).toBeNull();
  expect(source.madeBy({ file: 1, line: 1 })).toEqual([{ first: 5, size: 3 }]);
  expect(source.madeBy({ file: 0, line: 1 })).toEqual([]);
});

test("the parts of a line of source are told apart", () => {
  const kinds = (line: string) => wordsIn(line).filter(({ kind }) => kind).map(({ text, kind }) => `${kind} ${text}`);
  expect(kinds("@ok:    sta raider_x,x      ; Don't stop")).toEqual(["label @ok", "name sta", "name raider_x", "name x", "comment ; Don't stop"]);
  expect(kinds("        jsr take_turnip")).toEqual(["flow jsr", "name take_turnip"]);
  expect(kinds("  lda #$1F + 10")).toEqual(["name lda", "number $1F", "number 10"]);
  expect(kinds('  .byte "A; B", \'C\' ; Two')).toEqual(["directive .byte", 'text "A; B"', "text 'C'", "comment ; Two"]);
  for (const line of ["", "  .res 2, 0", ":       tay", "label: .byte %1010"]) {
    expect(wordsIn(line).map(({ text }) => text).join("")).toBe(line);
  }
});

test("each word of a line knows what it is about", () => {
  const about = (line: string, mnemonic = "", names: string[] = []) => {
    const words = wordsIn(line).map((word) => ({ ...word, address: names.includes(word.text) ? 0x1234 : null }));
    return aboutWords(words, mnemonic).flatMap((it, index) => (it ? [`${words[index].text.trim()} ${it}`] : []));
  };
  expect(about("@ok:  sta raider_x,x  ; Don't stop", "STA", ["raider_x"])).toEqual(["@ok debugger/name", "sta instruction", "raider_x name", "x operand"]);
  expect(about("  lda #SPEED + 1", "LDA")).toEqual(["lda instruction", "SPEED operand", "1 operand"]);
  expect(about("  lax (spot),y", "LAX", ["spot"])).toEqual(["lax instruction", "spot name", "y operand"]);
  // In a macro, a line has made nothing yet, or it has made something else.
  expect(about("  bne loop")).toEqual(["bne bne", "loop debugger/name"]);
  expect(about("  bne loop", "STA")).toEqual(["bne bne", "loop debugger/name"]);
  expect(about("  .byte $10, MOST")).toEqual([".byte debugger/directive", "MOST debugger/name"]);
  expect(about("SPEED = 3")).toEqual(["SPEED debugger/name"]);
  expect(about("; lda is a word here")).toEqual([]);
});
