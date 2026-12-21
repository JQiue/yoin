import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { defineConfig } from "@playwright/test";

const uiDir = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(uiDir, "..");
const port = Number(process.env.E2E_PORT ?? 7420);
const baseURL = `http://127.0.0.1:${port}`;
const browserChannel = process.env.E2E_BROWSER_CHANNEL?.trim();

export default defineConfig({
  testDir: "./e2e",
  fullyParallel: false,
  workers: 1,
  forbidOnly: Boolean(process.env.CI),
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI
    ? [["list"], ["html", { open: "never" }]]
    : [["list"]],
  timeout: 30_000,
  expect: {
    timeout: 10_000,
  },
  use: {
    baseURL,
    locale: "en-US",
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
    ...(browserChannel ? { channel: browserChannel } : {}),
  },
  webServer: {
    // Run outside the repository so an existing `.env` cannot override the
    // isolated in-memory test database environment below.
    command: `cargo run --quiet --manifest-path "${path.join(repoRoot, "Cargo.toml")}"`,
    cwd: os.tmpdir(),
    url: `${baseURL}/api/health`,
    timeout: 180_000,
    reuseExistingServer: false,
    env: {
      YOIN_SKIP_UI_BUILD: "1",
      DATABASE_URL: "sqlite::memory:",
      HOST: "127.0.0.1",
      PORT: String(port),
      JWT_KEY: "e2e_jwt_key_123456789012345678901234567890",
      RUST_LOG: "warn",
    },
  },
});
