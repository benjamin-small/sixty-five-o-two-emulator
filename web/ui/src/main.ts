import init from "emu6502-wasm";
import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { Machine } from "./lib/machine.svelte";

const target = document.getElementById("app")!;

try {
  await init();
  const machine = new Machine();
  // For anyone curious: type `c64` in the browser's own console. It is the
  // machine on the page, and crates/wasm/README.md says what it can do.
  Object.defineProperty(window, "c64", { get: () => machine.c64 });
  target.replaceChildren();
  mount(App, { target, props: { machine } });
} catch (error) {
  const message = document.createElement("p");
  message.className = "starting";
  message.textContent = `The emulator couldn't start: ${error instanceof Error ? error.message : error}. It needs a browser with WebAssembly; try a current version of Firefox, Chrome, Edge or Safari.`;
  target.replaceChildren(message);
}
