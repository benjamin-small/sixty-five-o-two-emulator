import { readFileSync } from "node:fs";
import { initSync } from "emu6502-wasm";
import { initSync as initPc } from "emu6502-wasm-pc";

// The page downloads the emulators. Here they come straight from the disk.
initSync({ module: readFileSync("../../crates/wasm/pkg/emu6502_wasm_bg.wasm") });
initPc({ module: readFileSync("../../crates/wasm-pc/pkg/emu6502_wasm_pc_bg.wasm") });
