// The NES in JavaScript. What it shares with the C64 comes from the same code,
// which api.test.mjs tests in depth, so this is about what differs.
//
//   wasm-pack build crates/wasm --target web
//   node --test crates/wasm/tests/

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { C64, Nes, initSync, palette, programs } from "../pkg/emu6502_wasm.js";

const pkg = new URL("../pkg/", import.meta.url);
const { memory } = initSync({ module: readFileSync(new URL("emu6502_wasm_bg.wasm", pkg)) });

const bundled = (id) => programs().find((program) => program.id === id);
const deepRoots = bundled("deep-roots");
const nightTrain = bundled("night-train");
const PARTS = [
  "cpu", "ram", "ppu", "apu", "copier", "controller1", "controller2", "cartridge",
  "bus", "instruction", "last_stores", "sound", "activity",
];
const everything = (nes) => Object.fromEntries(PARTS.map((name) => [name, nes[name]]));
const label = (program, name) => program.labels.find((it) => it.name === name);

/** An NES that has run for a number of frames. */
function after(program, frames) {
  const nes = new Nes(program.file);
  for (let frame = 0; frame < frames; frame++) nes.runFrame();
  return nes;
}

/** A cartridge that switches banks forever, with a board chosen by its number. */
function cartridge(mapper, { battery = false } = {}) {
  const file = new Uint8Array(16 + 0x20000);
  file.set([0x4e, 0x45, 0x53, 0x1a, 8, 0, (mapper & 15) << 4 | (battery ? 2 : 0), mapper & 0xf0]);
  const last = 16 + 0x1c000;
  // $C000: INX; TXA; AND #3; TAY; STA $C010,Y; JMP $C000, and the banks' numbers.
  file.set([0xe8, 0x8a, 0x29, 0x03, 0xa8, 0x99, 0x10, 0xc0, 0x4c, 0x00, 0xc0], last);
  file.set([0, 1, 2, 3], last + 0x10);
  file.set([0x00, 0xc0], last + 0x3ffc);
  for (let bank = 0; bank < 7; bank++) file[16 + bank * 0x4000] = 0xb0 + bank;
  return file;
}

const dxrom = new Nes(cartridge(206));
const punchBoard = new Nes(cartridge(9));

test("has every method the C64 has, but for what only a C64 can do", () => {
  const own = (type) => Object.getOwnPropertyNames(type.prototype);
  const missing = own(C64).filter((name) => !own(Nes).includes(name));
  assert.deepEqual(missing.sort(), [
    "cia1", "cia2", "color_memory", "filterEdge", "filterPasses", "joystick1", "joystick2", "keyboard", "loadProgram", "port",
    "press", "release", "releaseAllKeys", "roms", "sid", "spritesInPicture", "text", "vic", "waitForPrompt", "writeRam",
  ]);
});

test("says what a register was told, where a program can't read it", () => {
  const nes = after(nightTrain, 60);
  nes.busWrite(0x2001, 0x1e);
  nes.busWrite(0x4014, 0x02);
  assert.deepEqual(nes.registerAt(0x2001), { reads: null, answers: 0, stored: 0x1e });
  assert.deepEqual(nes.registerAt(0x3ff9), { reads: null, answers: 0, stored: 0x1e });
  assert.deepEqual(nes.registerAt(0x4014), { reads: null, answers: 0, stored: 0x02 });
  assert.deepEqual(nes.registerAt(0x2002), { reads: nes.peek(0x2002), answers: 0xe0, stored: null });
  nes.busWrite(0x4017, 0x40);
  assert.deepEqual(nes.registerAt(0x4017), { reads: nes.peek(0x4017), answers: 0x1f, stored: 0x40 });
  assert.equal(nes.registerAt(0x4018), undefined);
  assert.equal(nes.registerAt(0x8000), undefined);
});

test("a step waits for sprites to be copied, then runs an instruction", () => {
  const file = cartridge(1);
  // LDA #2, STA $4014, INX
  file.set([0xa9, 0x02, 0x8d, 0x14, 0x40, 0xe8], 16 + 0x1c000);
  const nes = new Nes(file);
  while (nes.cpu.pc !== 0xc005) nes.stepInstruction();
  const { x } = nes.cpu;
  const { cycles, stop } = nes.stepInstruction();
  assert.equal(stop, "instruction");
  assert.ok(cycles > 512 && cycles < 520, `${cycles}`);
  assert.deepEqual([nes.cpu.pc, nes.cpu.x], [0xc006, x + 1]);
});

test("every part survives a round trip", () => {
  for (const program of [deepRoots, nightTrain]) {
    const nes = after(program, 200);
    const before = everything(nes);
    for (const name of PARTS) nes.change({ [name]: before[name] });
    assert.deepEqual(everything(nes), before);
  }
});

test("the type definitions list every field", () => {
  const types = readFileSync(new URL("emu6502_wasm.d.ts", pkg), "utf8");
  const fields = (name) => {
    const body = types.match(new RegExp(`interface ${name} \\{([^}]*)\\}`))[1];
    return [...body.matchAll(/^\s*(\w+)\??:/gm)].map((match) => match[1]).sort();
  };
  const roots = after(deepRoots, 600);
  roots.busWrite(0x4015, 0);
  const { kind: _5, ...mmc5 } = new Nes(cartridge(5)).board;
  const { ppu, apu, copier, controller1, cartridge: inside, sound } = roots;
  const { kind: _1, ...mmc1 } = inside.board;
  const { kind: _2, ...mmc3 } = after(nightTrain, 60).board;
  const { kind: _3, ...namco108 } = dxrom.board;
  const { kind: _4, ...mmc2 } = punchBoard.board;
  const shapes = {
    PpuState: ppu, SpriteSearchState: ppu.search, LineSpriteState: ppu.loaded[0],
    BackgroundState: ppu.background, ApuState: apu, VoiceState: apu.voices[0],
    FadeState: apu.voices[0].fade, SlideState: apu.slides[0], RegisterWrite: apu.writes[0],
    SoundState: sound, FilterState: sound.filters[0], RecordingState: apu.recording, CopierState: copier, ControllerState: controller1,
    ButtonsState: controller1.buttons, CartridgeState: inside,
    Mmc1State: mmc1, Mmc3State: mmc3, Namco108State: namco108, Mmc2State: mmc2, Mmc5State: mmc5, BankWindow: roots.programWindows()[0],
    Switch: roots.switches[0], NesState: Object.fromEntries(PARTS.map((name) => [name, true])),
    OtherAccess: { address: 0, value: 0, is_write: false },
  };
  for (const [name, value] of Object.entries(shapes)) {
    assert.deepEqual(fields(name), Object.keys(value).sort(), name);
  }
});

test("sees a bank change", () => {
  const nes = new Nes(cartridge(2));
  assert.equal(nes.boardName, "UxROM");
  const before = nes.programWindows();
  assert.deepEqual(before.map(({ start, size, bank, fixed }) => [start, size, bank, fixed]), [
    [0x6000, 0x2000, 0, true], [0x8000, 0x4000, 0, false], [0xc000, 0x4000, 7, true],
  ]);
  while (nes.switches.length === 0) nes.stepInstruction();
  assert.equal(nes.programWindows()[1].bank, 1);
  assert.equal(nes.peek(0x8000), 0xb1);
  assert.equal(nes.bankAt(0x8000), 1);
  const [first] = nes.switches;
  assert.deepEqual(
    [first.instruction, first.instruction_bank, first.address, first.value, first.from, first.window.bank],
    [0xc005, 7, 0xc011, 1, 0, 1],
  );
});

test("reads and sets both choices of a board that switches everything", () => {
  const file = new Uint8Array(16 + 0x20000 + 0x8000);
  file.set([0x4e, 0x45, 0x53, 0x1a, 8, 4, 0x20, 0x40]);
  const nes = new Nes(file);
  assert.deepEqual([nes.boardName, nes.bankAt(0x8000)], ["GxROM", 0]);
  nes.busWrite(0x8000, 0x12);
  assert.deepEqual(nes.board, { kind: "Gxrom", program_bank: 1, picture_bank: 2 });
  nes.change({ cartridge: { ...nes.cartridge, board: { kind: "Gxrom", program_bank: 3, picture_bank: 0 } } });
  assert.deepEqual([nes.bankAt(0xffff), nes.pictureWindows()[0].bank], [3, 0]);
});

test("reads and sets every board's registers", () => {
  // The original format only has one number for both of mapper 34's boards.
  const nina = new Uint8Array(16 + 0x10000 + 0x10000);
  nina.set([0x4e, 0x45, 0x53, 0x1a, 4, 8, 0x20, 0x20]);
  for (const [file, mapper, board] of [
    [cartridge(11), 11, { kind: "ColorDreams", program_bank: 1, picture_bank: 3 }],
    [cartridge(34), 34, { kind: "Bnrom", bank: 2 }],
    [nina, 34, { kind: "Nina001", program_bank: 1, picture_banks: [2, 5] }],
    [cartridge(71), 71, { kind: "Camerica", bank: 2, second_screen: true }],
    ...[[9, "Mmc2"], [10, "Mmc4"]].map(([mapper, kind]) => [cartridge(mapper), mapper, {
      kind, program_bank: 1, picture_banks: [[1, 2], [3, 4]], second: [true, false], mirroring: "Horizontal",
    }]),
    ...[[118, "Txsrom"], [119, "Tqrom"]].map(([mapper, kind]) => {
      const { kind: _, ...chip } = new Nes(cartridge(4)).board;
      return [cartridge(mapper), mapper, { kind, ...chip, banks: [1, 2, 3, 4, 5, 6, 7, 1] }];
    }),
    [cartridge(206), 206, { kind: "Dxrom", select: 3, banks: [1, 2, 3, 4, 5, 6, 7, 1] }],
  ]) {
    const nes = new Nes(file);
    assert.deepEqual([nes.mapper, nes.board.kind], [mapper, board.kind]);
    nes.change({ cartridge: { ...nes.cartridge, board } });
    assert.deepEqual(nes.board, board);
  }
  // Until a program has said, its wires decide.
  assert.equal(new Nes(cartridge(71)).board.second_screen, null);
});

test("says what an MMC5 does, and lets a script change it", () => {
  const nes = new Nes(cartridge(5));
  const { kind, ...chip } = nes.board;
  const board = {
    kind, ...chip, program_mode: 1, protect: [2, 1], extra_mode: 2, screens: 0b11_01_10_00, program_banks: [1, 0x82, 3, 4, 5],
    picture_banks: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0x3ff], tall: true, line: 77, factors: [12, 30],
  };
  nes.change({ cartridge: { ...nes.cartridge, board } });
  assert.deepEqual(nes.board, board);
  assert.deepEqual([nes.screens, nes.mirroring], [[0, 2, 1, 4], "Chosen"]);
  assert.deepEqual([nes.peek(0x5205), nes.peek(0x5206)], [360 & 0xff, 360 >> 8]);
  assert.deepEqual(nes.registerAt(0x5205), { reads: 360 & 0xff, answers: 0xff, stored: 12 });
  // Sprites and the background each have their own.
  nes.busWrite(0x5120, 5);
  nes.busWrite(0x5128, 6);
  const first = (windows) => windows[0].bank;
  assert.deepEqual([first(nes.pictureWindows()), first(nes.backgroundWindows())], [5, 6]);
  nes.busWrite(0x2000, 0);
  assert.deepEqual(nes.backgroundWindows(), nes.pictureWindows());
  // Its memory can hold a program's data.
  nes.busWrite(0x5c00, 0x42);
  assert.deepEqual([nes.peek(0x5c00), nes.cartridge.extra_screens[0]], [0x42, 0x42]);
});

test("gives some of a cartridge's chip, in view or not", () => {
  const nes = new Nes(cartridge(2));
  const { prg_rom } = nes.cartridge;
  assert.deepEqual(nes.peekChip("ProgramRom", 0x14000, 64), prg_rom.slice(0x14000, 0x14040));
  assert.equal(nes.peekChip("ProgramRom", prg_rom.length - 3, 10).length, 3);
  assert.equal(nes.peekChip("PictureRom", 0xffffffff, 10).length, 0);
  assert.throws(() => nes.peekChip("Disk", 0, 1), /no chip called "Disk"/);
});

test("says which screen is where", () => {
  assert.deepEqual(after(nightTrain, 60).screens, [0, 1, 0, 1]);
  const nes = new Nes(cartridge(118));
  // The small windows come first, and each bank's highest bit picks a screen.
  nes.change({ cartridge: { ...nes.cartridge, board: { ...nes.board, select: 0x80, banks: [0, 0, 0, 0x80, 0x80, 0, 0, 1] } } });
  assert.deepEqual([nes.screens, nes.mirroring], [[0, 1, 1, 0], "Chosen"]);
});

test("changing a register of an MMC2 shows the new bank", () => {
  const nes = new Nes(cartridge(9));
  const banks = () => nes.pictureWindows().map(({ bank }) => bank);
  assert.deepEqual(banks(), [0, 0]);
  nes.change({ cartridge: { ...nes.cartridge, board: { ...nes.board, picture_banks: [[0, 1], [0, 0]] } } });
  assert.deepEqual(banks(), [1, 0]);
});

test("pauses only when a chosen bank is there", () => {
  const nes = new Nes(cartridge(2));
  nes.breakpoints = [{ address: 0xc000, bank: 3 }];
  assert.equal(nes.run(10_000).stop, "cycles", "bank 3 is never at $C000");
  nes.breakpoints = [{ address: 0xc000, bank: 7 }];
  assert.equal(nes.run(10_000).stop, "breakpoint");
});

test("shows a bank when asked", () => {
  const nes = after(deepRoots, 30);
  for (const [bank, start] of [[2, 0x8000], [7, 0xc000]]) {
    assert.equal(nes.showBank(bank), start);
    assert.ok(nes.programWindows().some((window) => window.start === start && window.bank === bank));
  }
  assert.equal(nes.showBank(99), undefined);
});

test("the cartridge's parts can be changed", () => {
  const nes = new Nes(cartridge(2));
  nes.change({ cartridge: { board: { bank: 5 } } });
  assert.equal(nes.peek(0x8000), 0xb5);
  assert.throws(() => nes.change({ cartridge: { board: { banks: 5 } } }), /no "banks"/);
  assert.throws(() => nes.change({ vic: {} }), /the NES has no "vic"/);
});

test("copies share the cartridge's chips, even after changes", () => {
  const nes = after(deepRoots, 10);
  nes.cyclesPerCopy = 5000;
  const before = memory.buffer.byteLength;
  for (let change = 0; change < 130; change++) {
    nes.change({ cartridge: { most_switches: change % 2 ? 64 : 63 } });
    nes.run(5000);
  }
  assert.equal(nes.copies.length, 120);
  const each = (memory.buffer.byteLength - before) / 120;
  assert.ok(each < 130_000, `${each} bytes for each copy`);
});

test("goes back past a switch", () => {
  const nes = new Nes(cartridge(2));
  nes.run(100);
  const before = nes.programWindows();
  const { cycles } = nes.cpu;
  let steps = 0;
  while (nes.programWindows()[1].bank === before[1].bank) {
    nes.stepInstruction();
    steps++;
  }
  while (nes.cpu.cycles > cycles) nes.back();
  assert.ok(steps > 0);
  assert.deepEqual(nes.programWindows(), before);
});

test("keeps a game when switched off, and in a file", () => {
  const nes = new Nes(cartridge(1, { battery: true }));
  nes.poke(0x6123, 42);
  nes.poke(0x0010, 7);
  nes.switchOffAndOn();
  assert.equal(nes.peek(0x6123), 42);
  assert.equal(nes.peek(0x0010), 0);
  assert.equal(nes.canGoBack, false);

  const saved = nes.savedMemory();
  assert.equal(saved.length, 0x2000);
  const next = new Nes(cartridge(1, { battery: true }));
  assert.equal(next.restoreMemory(saved), true);
  assert.equal(next.peek(0x6123), 42);
  assert.equal(next.restoreMemory(new Uint8Array(3)), false);
  assert.equal(new Nes(cartridge(1)).savedMemory(), undefined);
});

test("plays by controller", () => {
  const nes = after(deepRoots, 200);
  const at = (name) => nes.peek(label(deepRoots, name).address);
  const hold = (button, frames) => {
    nes.change({ controller1: { buttons: { [button]: true } } });
    for (let frame = 0; frame < frames; frame++) nes.runFrame();
    nes.change({ controller1: { buttons: { [button]: false } } });
    for (let frame = 0; frame < 60; frame++) nes.runFrame();
  };
  hold("start", 5);
  const start = [at("mole_x"), at("mole_y")];
  for (const button of ["up", "left", "right", "down"]) hold(button, 9);
  assert.notDeepEqual([at("mole_x"), at("mole_y")], start);
  assert.equal(nes.controller1.buttons.start, false);
});

test("draws a picture in the NES's colors", () => {
  const nes = after(deepRoots, 120);
  assert.deepEqual([nes.width, nes.height], [256, 240]);
  assert.equal(nes.cyclesPerSecond, 1_789_773);
  const picture = nes.wholePicture();
  assert.equal(picture.length, 256 * 240 * 4);
  const colors = palette("nes");
  assert.equal(colors.length, 64);
  assert.equal(palette("c64").length, 16);
  assert.throws(() => palette("spectrum"), /no computer called "spectrum"/);
  const [first] = nes.ppu.picture;
  assert.deepEqual([...nes.livePicture().slice(0, 4)], [...colors[first], 255]);
});

test("sees what the video chip sees", () => {
  const nes = after(deepRoots, 120);
  assert.deepEqual(nes.peekPictureRange(0x3f00, 32), nes.ppu.palette.map((color, at) =>
    at % 4 === 0 && at >= 16 ? nes.ppu.palette[at - 16] : color));
  assert.deepEqual(nes.peekPictureRange(0, 0x2000), nes.cartridge.chr_ram);
  nes.pokePicture(5, 99);
  assert.equal(nes.peekPictureRange(5, 1)[0], 99);
  assert.equal(after(nightTrain, 60).mirroring, "Vertical");
  assert.deepEqual(nes.chipSizes, {
    ProgramRom: 0x20000, ProgramRam: 0x2000, PictureRom: 0, PictureRam: 0x2000,
  });
});

test("nothing is missing, sound included", () => {
  const nes = after(deepRoots, 10);
  nes.busWrite(0x4015, 1);
  nes.busWrite(0x4003, 0);
  assert.deepEqual(nes.missingHardware(), []);
});

test("collects sound when asked, and going back leaves it alone", () => {
  const nes = after(deepRoots, 10);
  assert.equal(nes.sound.samples.length, 0);
  nes.change({ sound: { enabled: true, rate: 44_100 } });
  for (const [address, value] of [[0x4015, 1], [0x4000, 0xbf], [0x4002, 253], [0x4003, 0]]) {
    nes.busWrite(address, value);
  }
  assert.deepEqual(nes.apu.writes.slice(-1).map(({ address, value, instruction }) => [address, value, instruction]), [[0x4003, 0, null]]);
  nes.runFrame();
  nes.runFrame();
  const { samples, recent } = nes.sound;
  assert.ok(samples instanceof Int16Array);
  assert.ok(samples.length > 1_000 && samples.length < 1_500, `${samples.length}`);
  assert.ok(samples.some((sample) => sample !== 0));
  assert.equal(recent.at(-1).length, 8);
  nes.back(20);
  assert.deepEqual(nes.sound.samples, samples);
  assert.equal(nes.sound.rate, 44_100);
});

/** An NES holding a note of 440 waves a second on its first voice. */
function holdingANote() {
  const nes = new Nes(cartridge(1));
  for (const [address, value] of [[0x4015, 1], [0x4000, 0xbf], [0x4002, 253], [0x4003, 0]]) {
    nes.busWrite(address, value);
  }
  return nes;
}

/** How many times a wave climbs past its middle. */
const waves = (samples) => samples.filter((sample, at) => sample >= 0 && samples[at - 1] < 0).length;

test("gives samples in the form browsers play, once", () => {
  const nes = holdingANote();
  nes.runFrame();
  assert.equal(nes.takeSamples().length, 0, "nobody asked for any yet");
  nes.soundRate = 48_000;
  assert.equal(nes.soundRate, 48_000);
  nes.runFrame();
  const samples = nes.takeSamples();
  assert.ok(samples instanceof Float32Array);
  assert.ok(Math.abs(samples.length - 48_000 / 60) < 5, `${samples.length}`);
  assert.ok(samples.every((sample) => sample >= -1 && sample <= 1));
  assert.ok(Math.max(...samples) > 0.05, "something can be heard");
  assert.equal(nes.takeSamples().length, 0);
  nes.soundRate = 0;
  nes.runFrame();
  assert.equal(nes.takeSamples().length, 0);
});

test("twice the samples from the same time sound an octave lower", () => {
  const heard = [48_000, 96_000].map((rate) => {
    const nes = holdingANote();
    nes.soundRate = rate;
    nes.run(nes.cyclesPerSecond / 2);
    return waves(nes.takeSamples().slice(-20_000));
  });
  // 20,000 samples are 0.417 of a second to someone listening.
  assert.deepEqual(heard.map((count) => Math.round(count / 0.417 / 10)), [44, 22]);
});

test("names the voices, and mutes them one by one", () => {
  const nes = holdingANote();
  assert.deepEqual(nes.voices.map((voice) => voice.name), ["Pulse 1", "Pulse 2", "Triangle", "Noise", "Recording"]);
  assert.deepEqual(nes.voices.map((voice) => voice.highest), [15, 15, 15, 15, 127]);
  nes.soundRate = 48_000;
  nes.mute(0, true);
  assert.deepEqual(nes.sound.muted.slice(0, 5), [true, false, false, false, false]);
  nes.run(50_000);
  nes.takeSamples();
  nes.run(50_000);
  assert.ok(nes.takeSamples().every((sample) => Math.abs(sample) < 0.01));
  assert.ok(nes.sound.recent.some((levels) => levels[0] > 0), "its wave can still be drawn");
  nes.mute(0, false);
  nes.run(50_000);
  assert.ok(nes.takeSamples().some((sample) => Math.abs(sample) > 0.05));
  assert.throws(() => nes.mute(5, true), /no voice 5/);
});

test("says which voices are muted", () => {
  const nes = holdingANote();
  assert.deepEqual(nes.muted, [false, false, false, false, false]);
  nes.mute(2, true);
  assert.deepEqual(nes.muted, [false, false, true, false, false]);
});

test("says what each voice plays, or why it is silent", () => {
  const nes = holdingANote();
  nes.run(1);
  const [pulse1, ...others] = nes.notes;
  assert.ok(Math.abs(pulse1.hertz - 440.4) < 0.1, `${pulse1.hertz}`);
  assert.deepEqual({ ...pulse1, hertz: 440 }, { hertz: 440, volume: 15, holds: true, slides_to: null, silent: null });
  assert.deepEqual(others.map(({ silent }) => silent), ["Off", "Off", "Off"]);
  assert.deepEqual(others[0], { hertz: null, volume: 0, holds: false, slides_to: null, silent: "Off" });
});

test("plays the voices an MMC5 adds, and says what they play", () => {
  const nes = new Nes(cartridge(5));
  assert.deepEqual(nes.voices.map(({ name }) => name), [
    "Pulse 1", "Pulse 2", "Triangle", "Noise", "Recording", "Pulse 3", "Pulse 4", "Recording 2",
  ]);
  for (const [address, value] of [[0x5015, 3], [0x5000, 0xbf], [0x5002, 253], [0x5003, 0], [0x5011, 200]]) nes.busWrite(address, value);
  nes.run(1);
  const [pulse3, pulse4, ...others] = nes.cartridgeNotes;
  assert.deepEqual({ ...pulse3, hertz: Math.round(pulse3.hertz) }, { hertz: 440, volume: 15, holds: true, slides_to: null, silent: null });
  assert.deepEqual([pulse4.silent, others], ["Over", []]);
  assert.deepEqual(nes.notes.map(({ silent }) => silent), ["Off", "Off", "Off", "Off"]);
  const ahead = nes.wavesAhead(10, 1_000);
  assert.deepEqual(ahead.map((wave) => Math.max(...wave)).slice(5), [15, 0, 200]);
  assert.deepEqual(nes.muted.length, 8);
  assert.deepEqual(nes.apu.writes.map(({ address }) => address), [0x5015, 0x5000, 0x5002, 0x5003, 0x5011]);
  assert.equal(nes.registerAt(0x5010).answers, 0x81);
  const { listens, level, voices } = nes.board;
  assert.deepEqual([listens, level, voices.length], [false, 200, 2]);
  assert.deepEqual(holdingANote().cartridgeNotes, []);
});

test("splits the picture as an MMC5 is told, and keeps that in a saved state", () => {
  const nes = busyMmc5();
  for (const [address, value] of [[0x5104, 1], [0x5200, 0xca], [0x5201, 100], [0x5202, 1]]) nes.busWrite(address, value);
  // The next picture takes it from its first line.
  nes.runFrame();
  nes.run(9000);
  const { split, split_scroll: scroll, split_bank: bank, split_line: line, line: counted } = nes.board;
  assert.deepEqual([split, scroll, bank, line], [0xca, 100, 1, (100 + counted) % 240]);
  const later = nes.clone();
  later.change({ cartridge: nes.cartridge });
  assert.deepEqual(later.board, nes.board);
  // The program can't read the chip's memory now, but anyone may look.
  assert.deepEqual(nes.extraScreens, nes.cartridge.extra_screens);
  assert.deepEqual([nes.extraScreens.length, holdingANote().extraScreens.length], [1024, 0]);
});

test("shows each voice's wave with sound off, and stays where it is", () => {
  const nes = holdingANote();
  nes.run(1);
  const before = nes.cpu.cycles;
  const ahead = nes.wavesAhead(10, 1_000);
  assert.equal(nes.soundRate, 0);
  assert.equal(nes.cpu.cycles, before);
  assert.equal(ahead.length, 5);
  assert.ok(ahead.every((wave) => wave instanceof Uint8Array && wave.length === 1_000));
  // 10,000 cycles are two waves and a half, each high for half its time.
  const rises = ahead[0].filter((level, at) => level > 0 && ahead[0][at - 1] === 0).length;
  assert.ok(rises === 2 || rises === 3, `${rises}`);
  assert.deepEqual([...new Set(ahead[0])].sort((a, b) => a - b), [0, 15]);
  assert.ok(ahead[1].every((level) => level === 0));
});

/** Changes made by hand while paused, at every point of a note, by each way there is. */
test("the sound chip goes on whenever it is changed by hand", () => {
  const start = after(deepRoots, 40);
  for (let moment = 0; moment < 60; moment++) {
    start.run(997);
    for (const change of [
      (nes) => nes.busWrite(0x4015, 0),
      (nes) => nes.busWrite(0x4003, 0xff),
      (nes) => nes.busWrite(0x4017, 0xc0),
      (nes) => nes.poke(0x4000, 0x30),
      (nes) => nes.poke(0x4003, 0x07),
      (nes) => nes.change({ apu: { triangle_left: 0, noise: 0x7fff, frame_cycle: 29_829 } }),
      (nes) => nes.change({ apu: { voices: nes.apu.voices.map((voice) => ({ ...voice, length: 0, holds: true })) } }),
    ]) {
      const nes = start.clone();
      change(nes);
      nes.run(2);
      nes.notes.forEach(({ silent, volume }, voice) => {
        // Before the next fade, a voice is as loud as it says or as silent.
        const wave = nes.wavesAhead(1, 200)[voice];
        assert.ok(Math.max(...wave) <= 15);
        if (silent && silent !== "Starting") assert.equal(new Set(wave).size, 1, `${change} at ${moment}, voice ${voice}: ${silent}`);
        assert.equal(volume > 0, silent === null);
      });
      nes.run(30_000);
      // Whatever it was, a new note is heard.
      for (const [address, value] of [[0x4015, 1], [0x4000, 0xbf], [0x4001, 0x08], [0x4002, 253], [0x4003, 0]]) {
        nes.busWrite(address, value);
      }
      nes.run(1);
      assert.equal(Math.round(nes.notes[0].hertz), 440);
      nes.free();
    }
  }
});

test("listening leaves the machine and its past alone", () => {
  const [quiet, heard] = [after(deepRoots, 30), after(deepRoots, 30)];
  const copies = heard.copies.length;
  for (let frame = 0; frame < 20; frame++) {
    quiet.runFrame();
    heard.soundRate = 48_000 + frame;
    heard.mute(1, frame % 2 === 0);
    heard.runFrame();
    heard.takeSamples();
  }
  assert.equal(heard.copies.length, copies, "no copy for each change of rate");
  assert.deepEqual([heard.cpu, heard.apu, heard.ram], [quiet.cpu, quiet.apu, quiet.ram]);
});

test("refuses a file it can't run, and says why", () => {
  assert.throws(() => new Nes(new Uint8Array(5)), /not an NES cartridge/);
  assert.throws(() => new Nes(cartridge(13)), /13/);
  assert.throws(() => new Nes(cartridge(2).slice(0, 5000)), /cut short/);
});

/** One with an MMC5 that uses all it has: memory among the program, tall sprites, and each kind of screen. */
function busyMmc5() {
  const nes = new Nes(cartridge(5));
  nes.run(60_000);
  const orders = [[0x5102, 2], [0x5103, 1], [0x5104, 2], [0x5105, 0xe4], [0x5114, 1], [0x5128, 9], [0x5203, 100], [0x5204, 0x80],
    [0x5015, 3], [0x5000, 0x8f], [0x5003, 1], [0x5010, 0x81], [0x2000, 0x20], [0x2001, 0x1e]];
  for (const [address, value] of orders) nes.busWrite(address, value);
  nes.runFrame();
  nes.run(9000);
  assert.ok(nes.board.drawing);
  return nes;
}

test("no single edit can crash the machine", () => {
  for (const start of [after(nightTrain, 60), busyMmc5()]) tryEdits(start);
});

function tryEdits(start) {
  start.run(9000);
  start.change({ sound: { enabled: true } });
  function* edits(object, value) {
    for (const [name, old] of Object.entries(object)) {
      if (typeof old === "number") yield { [name]: value };
      else if (old instanceof Uint8Array) {
        yield { [name]: new Uint8Array(old.length).fill(value) };
        yield { [name]: new Uint8Array(0) };
      } else if (Array.isArray(old) && typeof old[0] === "number") yield { [name]: old.map(() => value) };
      else if (old && Object.getPrototypeOf(old) === Object.prototype) {
        for (const inner of edits(old, value)) yield { [name]: inner };
      }
    }
  }
  let tried = 0;
  for (const part of ["cpu", "ppu", "apu", "copier", "controller1", "cartridge", "sound"]) {
    const { switches: _, ...now } = { ...start[part] };
    for (const value of [0, 41, 200, 255, 511, 65535, 4294967295]) {
      for (const edit of edits(now, value)) {
        const nes = start.clone();
        try {
          nes.change({ [part]: edit });
        } catch (error) {
          assert.match(error.message, /invalid value|invalid length|expected \d+ bytes/);
          nes.free();
          continue;
        }
        const name = JSON.stringify({ [part]: Object.keys(edit) }) + ` = ${value}`;
        assert.doesNotThrow(() => nes.run(31_000), name);
        assert.doesNotThrow(
          () => [nes.beam(), nes.livePicture(), nes.programWindows(), nes.pictureWindows(), nes.backgroundWindows()],
          name,
        );
        nes.free();
        tried++;
      }
    }
  }
  assert.ok(tried > 200, `${tried} edits tried`);
}

test("runs far faster than the real one", () => {
  const nes = after(nightTrain, 60);
  const start = performance.now();
  nes.run(nes.cyclesPerSecond);
  const taken = performance.now() - start;
  assert.ok(taken < 500, `a second took ${taken} ms`);
  console.log(`# a second of NES time took ${taken.toFixed(0)} ms`);
});

test("says what the next instruction will do, waiting included", () => {
  const nes = after(nightTrain, 60);
  let waited = 0;
  for (let i = 0; i < 20_000 && waited < 3; i++) {
    const { cycles, cpu } = nes.lookAhead();
    nes.stepInstruction();
    if (!cycles.some(({ stalled }) => stalled)) continue;
    waited++;
    assert.deepEqual(nes.cpu, cpu);
    assert.deepEqual(nes.recentCycles(1), cycles.slice(-1));
  }
  assert.equal(waited, 3);
});

test("says what a board's registers hold, which a program can't read", () => {
  const nes = new Nes(cartridge(206));
  assert.equal(nes.boardRegister(0x0200), undefined);
  nes.busWrite(0x8000, 6);
  nes.busWrite(0x8001, 3);
  assert.equal(nes.boardRegister(0x9ffe), 6);
  assert.equal(nes.boardRegister(0x9fff), 3);
  assert.equal(nes.boardRegister(0xa000), undefined);
});
