import { existsSync } from "node:fs";
import path from "node:path";
import process from "node:process";

import { defineConfig, devices } from "@playwright/test";

// Cloud sandboxes may ship their own Chromium, whose version rarely matches Playwright's.
const preinstalled = path.join(process.env["PLAYWRIGHT_BROWSERS_PATH"] ?? "", "chromium");
// The full browser crashes in the sandbox on macOS. docs/sandbox.md says why.
const isFencedMac = process.platform === "darwin" && process.env["FENCE_SANDBOX"] !== undefined;
// Otherwise use the full browser for notifications and app installation.
const launchOptions = existsSync(preinstalled)
  ? { executablePath: preinstalled }
  : { channel: isFencedMac ? "chromium-headless-shell" : "chromium" };

const isCI = process.env["CI"] !== undefined;

/** Browser tests. They do not need Tauri. */
export default defineConfig({
  testDir: "e2e",
  outputDir: ".playwright",
  forbidOnly: isCI,
  reporter: "list",
  use: { ...devices["Desktop Chrome"], launchOptions, screenshot: "only-on-failure" },
  projects: [
    {
      name: "app",
      testIgnore: "build.spec.ts",
      use: { baseURL: "http://localhost:5218", permissions: ["notifications"] },
    },
    {
      name: "build",
      testMatch: "build.spec.ts",
      use: { baseURL: "http://localhost:4173/Tymeit2/" },
    },
  ],
  webServer: [
    { command: "vp dev --port 5218", url: "http://localhost:5218", reuseExistingServer: !isCI },
    // The production build, because offline support does not exist during development.
    {
      command: "vp build --base /Tymeit2/ && vp preview --base /Tymeit2/ --port 4173 --strictPort",
      url: "http://localhost:4173/Tymeit2/",
      reuseExistingServer: false,
    },
  ],
});
