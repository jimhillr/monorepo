import { defineConfig, devices } from '@playwright/test';

/**
 * Playwright tests for Bear Down's admin page, against the Dioxus dev
 * server. Sign-in and the live service are pretend, so nothing is asked of
 * Auth0 or production. The live page's own check is in ../web/tests.
 */
const PORT = 8081;

/** Says the run is synthetic (standards/docs/evals.md, EVL-005). */
const synthetic = (device: (typeof devices)[string]) => ({
  ...device,
  userAgent: `${device.userAgent} jimhillr-evals`,
});

export default defineConfig({
  testDir: './tests',
  globalSetup: './global-setup.ts',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  timeout: 60 * 1000,
  workers: process.env.CI ? 2 : 4,
  reporter: 'list',
  use: {
    baseURL: `http://localhost:${PORT}`,
    trace: 'on-first-retry',
    // A sandbox whose Chromium doesn't match this Playwright can point at it
    // (the e2e task in standards/tasks/dioxus-web.toml sets it).
    launchOptions: { executablePath: process.env.PLAYWRIGHT_CHROMIUM_PATH || undefined },
  },
  projects: [
    { name: 'chromium', use: { ...synthetic(devices['Desktop Chrome']) } },
    { name: 'Mobile Chrome', use: { ...synthetic(devices['Pixel 5']) } },
  ],
  webServer: {
    command: 'mise run dev',
    url: `http://localhost:${PORT}/admin`,
    reuseExistingServer: !process.env.CI,
    timeout: 600 * 1000,
    cwd: __dirname,
    stdout: 'pipe',
    stderr: 'pipe',
  },
});
