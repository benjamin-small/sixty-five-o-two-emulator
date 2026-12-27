import { readFileSync } from "node:fs";
import { initSync } from "emu6502-wasm";

// The page downloads the emulator. Here it comes straight from the disk.
initSync({ module: readFileSync("../../crates/wasm/pkg/emu6502_wasm_bg.wasm") });
