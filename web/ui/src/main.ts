import init from "emu6502-wasm";
import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { Arrangements } from "./lib/arrangements";
import { Machine } from "./lib/machine.svelte";
import { Page } from "./lib/page.svelte";

/** Where to keep what cartridges save and how the panes are, unless this browser refuses. */
function storage(): Storage | null {
  try {
    return localStorage;
  } catch {
    return null;
  }
}

const target = document.getElementById("app")!;

try {
  await init();
  const store = storage();
  const machine = new Machine(undefined, store);
  const page = new Page(machine, new Arrangements(store));
  page.open(location.hash);
  // For anyone curious: type `c64` or `nes` in the browser's own console. It is
  // the machine on the page, and crates/wasm/README.md says what it can do.
  Object.defineProperty(window, "c64", { get: () => (machine.is("c64") ? machine.c64 : undefined) });
  Object.defineProperty(window, "nes", { get: () => machine.nes ?? undefined });
  target.replaceChildren();
  mount(App, { target, props: { machine, page } });
} catch (error) {
  const message = document.createElement("p");
  message.className = "starting";
  message.textContent = `The emulator couldn't start: ${error instanceof Error ? error.message : error}. It needs a browser with WebAssembly; try a current version of Firefox, Chrome, Edge or Safari.`;
  target.replaceChildren(message);
}
