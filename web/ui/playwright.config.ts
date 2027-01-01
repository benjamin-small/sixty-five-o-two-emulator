import { defineConfig, devices } from "@playwright/test";

// Serve the page from the folder it will have online, to catch wrong paths.
const base = "/sixty-five-o-two-emulator/";
const url = `http://localhost:4179${base}`;

export default defineConfig({
  testDir: "browser-tests",
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? "github" : "list",
  use: { baseURL: url },
  projects: [
    { name: "chromium", testIgnore: /speed|phone/, use: devices["Desktop Chrome"] },
    { name: "firefox", testIgnore: /speed|phone/, use: devices["Desktop Firefox"] },
    { name: "webkit", testIgnore: /speed|phone/, use: devices["Desktop Safari"] },
    { name: "phone", testMatch: /phone/, use: { ...devices["Pixel 7"], viewport: { width: 375, height: 812 } } },
    { name: "iphone", testMatch: /phone/, use: { ...devices["iPhone 15"], viewport: { width: 375, height: 812 } } },
    // By itself and last, so that other tests don't slow it down.
    {
      name: "speed",
      testMatch: /speed/,
      use: devices["Desktop Chrome"],
      dependencies: ["chromium", "firefox", "webkit", "phone", "iphone"],
      workers: 1,
    },
    {
      name: "speed in firefox",
      testMatch: /(panels|pc)\.speed/,
      use: devices["Desktop Firefox"],
      dependencies: ["speed"],
      workers: 1,
    },
    {
      name: "speed in webkit",
      testMatch: /(panels|pc)\.speed/,
      use: devices["Desktop Safari"],
      dependencies: ["speed in firefox"],
      workers: 1,
    },
  ],
  webServer: {
    // Start Vite itself, not through pnpm, or it keeps running afterwards.
    command: "pnpm build && exec node node_modules/vite/bin/vite.js preview --port 4179 --strictPort",
    env: { VITE_BASE: base },
    url,
  },
});
