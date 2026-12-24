import { defineConfig, devices } from '@playwright/test';

/**
 * A device with `jimhillr-evals` added to its user agent. Every test run
 * says it is synthetic, so the PostHog snippet doesn't load and the
 * telemetry Worker drops its events (standards/docs/evals.md, EVL-005).
 */
const synthetic = (device: (typeof devices)[string]) => ({
  ...device,
  userAgent: `${device.userAgent} jimhillr-evals`,
});

/**
 * Playwright tests for the bear_down page.
 *
 * By default the tests start the Dioxus dev server (`mise run dev`) and run
 * against http://localhost:8080, stubbing the telemetry Worker so no test ever
 * posts a real vote.
 *
 * With BASE_URL set (the `smoke` task of bear_down/cloudflare after a deploy,
 * see standards/docs/evals.md), they run against that site instead: no dev
 * server, and only a failing test keeps its video, screenshot and trace. Run the
 * `@smoke` tests against production by hand with:
 *   BASE_URL=https://bear-down.jimhillr.com npx playwright test --grep @smoke --project chromium
 */
const liveURL = process.env.BASE_URL;

export default defineConfig({
  testDir: './tests',
  // Wait for the dev server's first build before running tests. A live site is already built.
  globalSetup: liveURL ? undefined : './global-setup.ts',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  timeout: process.env.CI ? 60 * 1000 : 30 * 1000,
  workers: process.env.CI ? 2 : 4,
  reporter: 'list',
  use: {
    baseURL: liveURL ?? 'http://localhost:8080',
    // A live (smoke) run keeps the evidence of a failing test only: all of
    // them, 85 MB a run, filled artifact storage.
    trace: liveURL ? 'retain-on-failure' : 'on-first-retry',
    screenshot: liveURL ? 'only-on-failure' : 'off',
    video: liveURL ? 'retain-on-failure' : 'off',
    // A sandbox whose Chromium doesn't match this Playwright can point at it
    // (the e2e task in standards/tasks/dioxus-web.toml sets it).
    launchOptions: { executablePath: process.env.PLAYWRIGHT_CHROMIUM_PATH || undefined },
  },
  projects: [
    { name: 'chromium', use: { ...synthetic(devices['Desktop Chrome']) } },
    { name: 'Mobile Chrome', use: { ...synthetic(devices['Pixel 5']) } },
  ],
  webServer: liveURL ? undefined : {
    command: 'mise run dev',
    url: 'http://localhost:8080',
    reuseExistingServer: !process.env.CI,
    timeout: 600 * 1000,
    cwd: __dirname,
    stdout: 'pipe',
    stderr: 'pipe',
  },
});
