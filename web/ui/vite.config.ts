import { svelte } from "@sveltejs/vite-plugin-svelte";
import type { Plugin } from "vite";
import { defineConfig } from "vitest/config";

/** Has the browser refuse anything from another site, as the page promises. */
const onlyThisSite: Plugin = {
  name: "only-this-site",
  apply: "build",
  transformIndexHtml: () => [
    {
      tag: "meta",
      injectTo: "head-prepend",
      attrs: {
        "http-equiv": "Content-Security-Policy",
        content:
          "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'",
      },
    },
  ],
};

export default defineConfig({
  // GitHub Pages serves the site from a folder named after the repository.
  base: process.env.VITE_BASE ?? "/",
  plugins: [svelte(), onlyThisSite],
  build: { license: { fileName: "licenses.md" } },
  server: { fs: { allow: ["../.."] } },
  test: {
    environment: "node",
    include: ["tests/**/*.test.ts"],
    setupFiles: "tests/setup.ts",
    // Some run a computer for many seconds of its own time, and CI's machines can take twice as
    // long as usual.
    testTimeout: 20_000,
  },
});
