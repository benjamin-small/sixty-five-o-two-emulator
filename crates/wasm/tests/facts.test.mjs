// What the library knows about the processor, from JavaScript. Build it first:
//
//   wasm-pack build crates/wasm --target web
//   node --test crates/wasm/tests/facts.test.mjs

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { C64, describeNow, Facts, forms, initSync, measure, spans } from "../pkg/emu6502_wasm.js";

initSync({ module: readFileSync(new URL("../pkg/emu6502_wasm_bg.wasm", import.meta.url)) });

const folder = new URL("../../facts/text/", import.meta.url);
const text = readdirSync(folder).map((name) => readFileSync(new URL(name, folder), "utf8")).join("\n");

test("reads entries as plain values", () => {
  const facts = new Facts(text);
  assert.ok(facts.entries.length > 118);
  const zero = facts.entry("flag/z");
  assert.equal(zero.name, "Z");
  assert.equal(zero.meaning, "the zero flag");
  assert.equal(zero.subject, "Flags");
  assert.ok(zero.short.length > 0 && zero.more.length > 1);
  assert.deepEqual(zero.see, ["beq", "flag/c", "lda"]);
  assert.deepEqual(JSON.parse(JSON.stringify(zero)), zero);
  assert.equal(facts.entry("zebra"), null);
  const [first] = facts.entry("$D011").bits;
  assert.deepEqual([first.high, first.low], [7, 7]);
});

test("finds entries by words, and by opcode", () => {
  const facts = new Facts(text);
  assert.equal(facts.search("carry")[0].id, "flag/c");
  assert.deepEqual(facts.search("zebra"), []);
  const { instruction, mode } = facts.forOpcode(0xbd);
  assert.deepEqual([instruction.id, mode.id], ["lda", "mode/absolute-x"]);
});

test("describes an entry in lines, or names others", () => {
  const facts = new Facts(text);
  assert.deepEqual(facts.describe("lda").slice(0, 2), ["LDA: load A", ""]);
  assert.throws(() => facts.describe("carry"), /^Error: Nothing is called "carry"\. Try flag\/c, /);
});

test("finds what is at an address, by the name of what is there", () => {
  const facts = new Facts(text);
  const c64 = new C64({ kernal: null, basic: null, characters: null });
  const at = (address) => {
    const { name } = c64.regions().find(({ start, end }) => start <= address && address <= end);
    return facts.at("c64", name, address)?.id;
  };
  assert.equal(at(0x0400), "c64/screen-memory");
  assert.equal(at(0xd051), "c64/d011");
  assert.equal(at(0xd412), "c64/d404");
  assert.equal(facts.part("c64", "Video chip", 0xd012).id, "c64/d012");
  assert.equal(facts.part("c64", "BASIC ROM", 0xa000), null);
  assert.equal(facts.part("nes", "MMC3", 0x9fff).id, "mmc3/bank");
  assert.equal(facts.at("nes", "Bakery", 0), null);
  assert.deepEqual(facts.describeValue("c64/d011", 0x1b).at(-1), "Bits 0-2, Down: 3");
  assert.deepEqual(facts.describeValue("lda", 0x1b), []);
});

test("works with entries of someone's own, and names the line of a mistake", () => {
  const own = "# Mine\n\n## Pea: a small one\n```fact\nid: pea\n```\nIt is `green`.\n";
  assert.deepEqual(new Facts(own).entries, [{
    id: "pea", subject: "Mine", name: "Pea", meaning: "a small one", short: "It is `green`.",
    more: [], bits: [], see: [], guide: "", checks: [], quicker: [], places: [],
  }]);
  assert.throws(() => new Facts(own.replace("id: pea", "id pea")), /^Error: line 5: /);
});

test("measures an instruction by running it", () => {
  assert.deepEqual(measure(0xbd), {
    bytes: 3, fewest: 4, most: 5, jumps: null, flags: ["N", "Z"],
    cost: "3 bytes. 4 cycles, or 5 into the next page.", changes: "Can change N and Z.",
  });
  assert.equal(measure(0xf0).jumps, 3);
  assert.equal(measure(0x02), null);
  assert.deepEqual(forms("ldx").map(({ example }) => example), ["LDX #$12", "LDX $12", "LDX $12,Y", "LDX $1234", "LDX $1234,Y"]);
  assert.deepEqual(forms("flag/z"), []);
});

test("says what is so in a processor now", () => {
  const c64 = new C64({ kernal: null, basic: null, characters: null });
  c64.change({ cpu: { a: 0x2c, flags: { zero: true } } });
  assert.equal(describeNow("flag/z", c64.cpu), "Z is 1, so BEQ would jump");
  assert.equal(describeNow("register/a", c64.cpu), "A holds 2C, which is 44 in decimal");
  assert.equal(describeNow("lda", c64.cpu), null);
});

test("the type definitions list every field", () => {
  const types = readFileSync(new URL("../pkg/emu6502_wasm.d.ts", import.meta.url), "utf8");
  const entry = new Facts(text).entry("d011");
  const [form] = forms("lda");
  const shapes = { Entry: entry, Place: entry.places[0], Bits: entry.bits[0], Form: form, Measured: form.measured, TextSpan: spans("a")[0] };
  for (const [name, value] of Object.entries(shapes)) {
    const body = types.match(new RegExp(`interface ${name} \\{([^}]*)\\}`))[1];
    const fields = [...body.matchAll(/^\s*(\w+)\??:/gm)].map((match) => match[1]);
    assert.deepEqual(fields.sort(), Object.keys(value).sort(), name);
  }
});

test("cuts text at its marks", () => {
  assert.deepEqual(spans("Use `LDA`, as *Zelda* does."), [
    { kind: "words", text: "Use " }, { kind: "code", text: "LDA" }, { kind: "words", text: ", as " },
    { kind: "title", text: "Zelda" }, { kind: "words", text: " does." },
  ]);
});
