import { availableParallelism } from 'node:os';
import { defineConfig, devices } from '@playwright/test';

/**
 * Playwright tests for the Blue Eel web app (sparkhill/blue_eel).
 *
 * By default they run against `mise run dev` (dx serve on
 * http://localhost:8080), which the webServer below starts, or reuses
 * outside CI.
 *
 * With BASE_URL set (the `smoke` task after blue_eel_manage_worker deploys, see
 * "After deploy" in standards/docs/evals.md), they run against that site
 * instead: no dev server, and only a failing test keeps its video, screenshot
 * and trace. Run the `@smoke` tests against production by hand with:
 *   BASE_URL=https://blue-eel.jimhillr.com npx playwright test --grep @smoke --project chromium
 *
 * @see https://playwright.dev/docs/test-configuration
 */
const liveURL = process.env.BASE_URL;

/* Every run says who it is in the user agent (standards/docs/evals.md,
   EVL-005). Blue Eel has no analytics (SPRK-006), so nothing drops them
   today; it keeps the runs recognizable in Cloudflare's logs, like every
   other project's, and the telemetry Worker drops their events. */
const SYNTHETIC_UA = 'jimhillr-evals/0.1 (synthetic check)';

/** A device preset, with the synthetic user agent added. */
function device(name: keyof typeof devices) {
  const preset = devices[name];
  return { ...preset, userAgent: `${preset.userAgent} ${SYNTHETIC_UA}` };
}

/* A machine too small for four tests at once sets PLAYWRIGHT_WORKERS, and
   gets CI's retry and time limit too (standards/docs/git-hooks.md). CI runs
   one test per core: 4 on GitHub's runner for a public repository, 2 on a
   private one's. */
const workers = Number(process.env.PLAYWRIGHT_WORKERS) || (process.env.CI ? Math.min(4, availableParallelism()) : 4);
const slow = !!process.env.CI || !!process.env.PLAYWRIGHT_WORKERS;

export default defineConfig({
  testDir: './e2e',

  /* Wait for the dev server's first build before running tests. A live
     site is already built. */
  globalSetup: liveURL ? undefined : './global-setup.ts',

  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: slow ? 1 : 0,

  /* The unoptimised dev build loads slowly on CI runners, and the level
     tests trace several letters. */
  timeout: slow ? 90 * 1000 : 60 * 1000,
  /* A page of the unoptimised dev build can take several seconds to draw
     while other tests keep the machine busy. A live site is the small
     release build, so it keeps the default 5 s. */
  expect: { timeout: liveURL ? 5_000 : 15_000 },
  workers,
  reporter: 'list',

  use: {
    baseURL: liveURL ?? 'http://localhost:8080',
    /* A live (smoke) run keeps the evidence of a failing test only: all
       of them, 223 MB a run, filled artifact storage (standards/docs/plans/2026-11-deploy-feedback.md, phase 3a). */
    trace: liveURL ? 'retain-on-failure' : 'on-first-retry',
    screenshot: liveURL ? 'only-on-failure' : 'off',
    video: liveURL ? 'retain-on-failure' : 'off',
    /* A sandbox whose Chromium doesn't match this Playwright can point at it
       (the e2e task in standards/tasks/dioxus-web.toml sets it). */
    launchOptions: { executablePath: process.env.PLAYWRIGHT_CHROMIUM_PATH || undefined },
  },

  projects: [
    { name: 'chromium', use: { ...device('Desktop Chrome') } },
    { name: 'Mobile Chrome', use: { ...device('Pixel 5') } },
  ],

  /* Start the dev server, unless the tests run against a live site. */
  webServer: liveURL
    ? undefined
    : {
        // `mise run dev` is the project's standard dev task (dx serve on port 8080).
        command: 'mise run dev',
        url: 'http://localhost:8080',
        reuseExistingServer: !process.env.CI,
        timeout: 600 * 1000, // first dx build in CI is slow
        cwd: __dirname,
        stdout: 'pipe',
        stderr: 'pipe',
      },
});
