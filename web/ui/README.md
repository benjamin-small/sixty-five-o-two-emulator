# The web page

A Svelte page around the emulated C64, online at
<https://benjamin-small.github.io/sixty-five-o-two-emulator/>. It has no server:
everything runs in the browser, and files people open stay there.

## Run it

You need Rust, [Node.js](https://nodejs.org) 24 or newer,
[pnpm](https://pnpm.io) and
[wasm-pack](https://github.com/wasm-bindgen/wasm-pack).

```sh
rustup target add wasm32-unknown-unknown
cd web/ui
pnpm run api        # build the emulator; again after changing any Rust
pnpm install
pnpm dev
```

## Check it

```sh
pnpm check          # types
pnpm test           # logic, without a browser
pnpm exec playwright install chromium firefox webkit    # once
pnpm test:browser   # the real page, in three browsers
```

## Find your way around

| Where | What |
|---|---|
| `src/lib/machine.svelte.ts` | The running C64, and everything about how it runs. Start here. |
| `src/lib/clock.ts` | How many cycles are due |
| `src/lib/input.ts` | Keys and touches into a joystick and C64 keys |
| `src/lib/names.ts` | Addresses into routine names |
| `src/lib/glow.ts` | What the memory strip lights up |
| `src/components` | One file for each part of the page |
| `src/app.css` | Colors and sizes, light and dark |
| `browser-tests` | Tests that drive the page as a person would |

Panels read from `Machine` and keep no emulator state of their own.

In the browser's developer console, `c64` is the running machine. Try
`c64.busWrite(0xD020, 2)` for a red border, or see
[what it can do](../../crates/wasm/README.md).

## Publishing

`.github/workflows/pages.yml` builds and publishes the page each time `main`
changes.
