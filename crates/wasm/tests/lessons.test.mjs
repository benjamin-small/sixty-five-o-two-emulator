// Lessons, from JavaScript. Build it first:
//
//   wasm-pack build crates/wasm --target web
//   node --test crates/wasm/tests/lessons.test.mjs

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { Attempt, C64, initSync, lessons, Nes, programs, readLesson } from "../pkg/emu6502_wasm.js";

initSync({ module: readFileSync(new URL("../pkg/emu6502_wasm_bg.wasm", import.meta.url)) });

const PAUSED = { running: false, speed: 985248, realSpeed: 985248 };
const nowhere = () => null;

/** A C64 that adds 1 to $0400 forever. */
function counter() {
  const c64 = new C64();
  [0xee, 0x00, 0x04, 0x4c, 0x00, 0xc0].forEach((byte, index) => c64.poke(0xc000 + index, byte));
  c64.jumpTo(0xc000);
  c64.poke(0x0400, 0);
  return c64;
}

test("our lessons are plain values, in the order to take them", () => {
  const [first] = lessons();
  assert.equal(first.id, "stop-a-game");
  assert.equal(first.startsPaused, false);
  assert.ok(programs().some(({ id }) => id === first.program));
  assert.deepEqual(first.steps[1].done, ["paused"]);
  assert.deepEqual(first.steps[1].task[0][1], { kind: "bold", text: "Pause" });
  assert.deepEqual(JSON.parse(JSON.stringify(first)), first);
  const files = readdirSync(new URL("../../lessons/text/", import.meta.url));
  assert.deepEqual(lessons().map(({ id }) => `${id}.md`).sort(), files.sort());
});

test("reads someone's own lesson, and a mistake names its line", () => {
  const text = (check) =>
    `# Mine\n\`\`\`lesson\nid: mine\nprogram: my game\nview: inside\n\`\`\`\n## Do it\nSee [this](there.md).\n\`\`\`step\ndo: step\ndone: ${check}\n\`\`\`\n`;
  const { title, minutes, steps } = readLesson(text("stepped 1"));
  assert.deepEqual([title, minutes, steps.length], ["Mine", 0, 1]);
  assert.deepEqual(steps[0].task[0][1], { kind: "link", text: "this", to: "there.md" });
  assert.throws(() => readLesson(text("jumped")), /^Error: line 11: there is no check "jumped"$/);
});

test("judges a step on either computer", () => {
  const c64 = counter();
  const attempt = new Attempt(["stepped 2"]);
  assert.equal(c64.judge(attempt, PAUSED, nowhere), false);
  c64.stepInstruction();
  assert.equal(c64.judge(attempt, PAUSED, nowhere), false);
  c64.stepInstruction();
  assert.equal(c64.judge(attempt, PAUSED, nowhere), true);
  assert.deepEqual([attempt.done, attempt.steps, attempt.ticks, attempt.wentBack], [true, 2, 0, false]);

  const nes = new Nes(readFileSync(new URL("../../../examples/note.nes", import.meta.url)));
  const ticked = new Attempt(["ticked 1", "paused"]);
  nes.judge(ticked, PAUSED, nowhere);
  nes.tick();
  assert.equal(nes.judge(ticked, PAUSED, nowhere), true);
  assert.throws(() => new Attempt(["hopped"]), /there is no check "hopped"/);
});

test("asks the page where a name is, and tells a person's change from the program's", () => {
  const c64 = counter();
  const attempt = new Attempt(["by hand score = 3", "paused in loop"]);
  const asked = new Set();
  const find = (name) => {
    asked.add(name);
    return { score: { first: 0x0400, last: 0x0400 }, loop: { first: 0xc000, last: 0xc003, bank: null } }[name];
  };
  const judge = () => c64.judge(attempt, PAUSED, find);
  judge();
  while (c64.peek(0x0400) < 3) {
    c64.stepInstruction();
    assert.equal(judge(), false);
  }
  c64.poke(0x0400, 2);
  assert.equal(judge(), false);
  c64.poke(0x0400, 3);
  assert.equal(judge(), true);
  assert.deepEqual([...asked].sort(), ["loop", "score"]);
  const broken = () => c64.judge(new Attempt(["score = 3"]), PAUSED, () => { throw new Error("no names"); });
  assert.throws(broken, /no names/);
});
