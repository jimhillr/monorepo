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
 * Playwright smoke tests for the sparkhill website's static export.
 *
 * They load dist/exported (from `mise run release`, the files ../cloudflare
 * deploys) through e2e/serve.mjs, which serves them as Cloudflare Pages
 * does. `mise run e2e` makes the export first.
 *
 * With BASE_URL set (the `smoke` task after ../cloudflare deploys, see
 * "After deploy" in standards/docs/evals.md), they run against that site
 * instead: no local server, and only a failing test keeps its video,
 * screenshot and trace. Run the `@smoke` tests against production by hand with:
 *   BASE_URL=https://sparkhill.jimhillr.com npx playwright test --grep @smoke --project desktop
 *
 * @see https://playwright.dev/docs/test-configuration
 */
const liveURL = process.env.BASE_URL;

export default defineConfig({
  testDir: './e2e',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  reporter: 'list',

  use: {
    baseURL: liveURL ?? 'http://localhost:8090',
    // A live (smoke) run keeps the evidence of a failing test only, so
    // artifact storage stays small (standards/docs/plans/2026-11-deploy-feedback.md, phase 3a).
    trace: liveURL ? 'retain-on-failure' : 'on-first-retry',
    screenshot: liveURL ? 'only-on-failure' : 'off',
    video: liveURL ? 'retain-on-failure' : 'off',
    // A sandbox whose Chromium doesn't match this Playwright can point at it.
    launchOptions: { executablePath: process.env.PLAYWRIGHT_CHROMIUM_PATH || undefined },
  },

  projects: [
    { name: 'desktop', use: { ...synthetic(devices['Desktop Chrome']) } },
    { name: 'phone', use: { ...synthetic(devices['Pixel 5']) } },
  ],

  // Serve the export locally, unless the tests run against a live site.
  webServer: liveURL
    ? undefined
    : {
        command: 'node e2e/serve.mjs 8090',
        url: 'http://localhost:8090/',
        reuseExistingServer: !process.env.CI,
        cwd: __dirname,
      },
});
