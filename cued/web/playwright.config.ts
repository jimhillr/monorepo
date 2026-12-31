import { defineConfig, devices } from '@playwright/test';

/**
 * Cued in a browser against its real Worker and database, both on this
 * machine (../worker/examples/local.rs), with a stand-in tenant and stand-in
 * title sources. Nothing leaves the machine.
 *
 * `mise run e2e` builds the app first (standards/tasks/dioxus-web.toml).
 */
const PORT = 8787;
const APP = '../web/target/dx/cued_web/debug/web/public';

/** Every test run says it is synthetic (standards/docs/evals.md, EVL-005). */
const synthetic = (device: (typeof devices)[string]) => ({
  ...device,
  userAgent: `${device.userAgent} jimhillr-evals`,
});

export default defineConfig({
  testDir: './tests',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  workers: 2,
  timeout: 60 * 1000,
  expect: { timeout: 15 * 1000 },
  reporter: 'list',
  use: {
    baseURL: `http://127.0.0.1:${PORT}`,
    trace: 'on-first-retry',
    // A sandbox whose Chromium isn't Playwright's own (the e2e task sets it).
    launchOptions: { executablePath: process.env.PLAYWRIGHT_CHROMIUM_PATH || undefined },
  },
  projects: [
    { name: 'desktop', use: { ...synthetic(devices['Desktop Chrome']) } },
    { name: 'phone', use: { ...synthetic(devices['Pixel 5']) } },
  ],
  webServer: {
    command: `cargo run --quiet --example local ${PORT} ${APP}`,
    cwd: '../worker',
    url: `http://127.0.0.1:${PORT}/readyz`,
    reuseExistingServer: false,
    timeout: 600 * 1000, // The Worker's first build in CI is slow.
    stdout: 'pipe',
    stderr: 'pipe',
  },
});
