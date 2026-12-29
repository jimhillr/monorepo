import { test as base, expect, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * The page's guide is prerendered into index.html in the app's own markup
 * (`bear_down page`), and the app keeps it until its own guide has loaded
 * (the 2026-12-13 load flicker fix). Until then the page holds two
 * mastheads and two lists of games, one hidden, so with JavaScript on,
 * `page.goto` and `page.reload` here wait for the app to take over before
 * a test looks at the page. prerender.spec.ts uses `rawGoto` to look at
 * the page before that.
 */
export async function appReady(page: Page) {
  await page.waitForFunction(() => !document.getElementById('prerender'), null, { timeout: 30_000 });
}

export const test = base.extend<{ rawGoto: Page['goto']; freshVisit: boolean }>({
  // Every test but the consent banner's own starts as a visitor who has
  // already said no to everything, so the banner, which floats over the
  // foot of the screen, never covers what a test clicks. `consent()` and
  // `test.use({ freshVisit: true })` override it.
  freshVisit: [false, { option: true }],
  page: async ({ page, javaScriptEnabled, freshVisit }, use) => {
    if (!freshVisit) {
      const refusal = JSON.stringify({ hash: consentHash(), at: Date.now(), granted: [] });
      await page.addInitScript((value) => {
        if (!localStorage.getItem('jimhillr.consent.v1')) localStorage.setItem('jimhillr.consent.v1', value);
      }, refusal);
    }
    if (javaScriptEnabled !== false) {
      const goto = page.goto.bind(page);
      const reload = page.reload.bind(page);
      page.goto = async (url, options) => {
        const response = await goto(url, options);
        await appReady(page);
        return response;
      };
      page.reload = async (options) => {
        const response = await reload(options);
        await appReady(page);
        return response;
      };
    }
    await use(page);
  },
  rawGoto: async ({ page }, use) => {
    await use((url, options) => Object.getPrototypeOf(page).goto.call(page, url, options));
  },
});

export { expect, type Page };

/**
 * The fingerprint of `docs/privacy.toml`'s consent-needing entries, as the
 * page knows it (`CONSENT_HASH` in `src/feedback.rs`).
 */
function consentHash(): string {
  const source = readFileSync(join(__dirname, '../src/feedback.rs'), 'utf8');
  const hash = /pub const CONSENT_HASH: &str = "([0-9a-f]{16})";/.exec(source)?.[1];
  if (!hash) throw new Error('CONSENT_HASH not found in src/feedback.rs');
  return hash;
}

/**
 * Saves a consent answer granting `granted` (`experiment`, `measurement`),
 * as the design system's consent banner does (design_system decision 0001),
 * before the page loads.
 */
export async function consent(page: Page, granted: string[]): Promise<void> {
  const answer = JSON.stringify({ hash: consentHash(), at: Date.now(), granted });
  await page.addInitScript((value) => localStorage.setItem('jimhillr.consent.v1', value), answer);
}

/**
 * How long to wait for a count (an exposure or a visit) the app sends. The app
 * holds it until the scores first answer, for up to `LONGEST_MS`
 * (`src/quiet.rs`, PERF-304), so Playwright's usual 5 seconds is too short
 * whenever live scores are slow. Read from there, so the two can't drift apart.
 */
export const COUNTED = { timeout: longestHeldMs() + 5_000 };

function longestHeldMs(): number {
  const source = readFileSync(join(__dirname, '../src/quiet.rs'), 'utf8');
  const ms = /const LONGEST_MS: u32 = ([0-9_]+);/.exec(source)?.[1];
  if (!ms) throw new Error('LONGEST_MS not found in src/quiet.rs');
  return Number(ms.replaceAll('_', ''));
}

/**
 * Answers what fans send, feedback and exposures, as the live Worker does
 * on the site's own origin (`live/src/fans.rs`), so no test reaches it. Each
 * body sent is kept with its route as `kind` (`feedback` or `exposure`). A visit
 * (visits.spec.ts) is answered but not kept.
 */
export async function stubFans(page: Page): Promise<Record<string, unknown>[]> {
  const sent: Record<string, unknown>[] = [];
  await page.route('**/api/visit', (route) => route.fulfill({ status: 202 }));
  await page.route('**/api/{feedback,exposure}', async (route) => {
    const kind = new URL(route.request().url()).pathname.split('/').pop();
    sent.push({ kind, ...JSON.parse(route.request().postData() ?? '{}') });
    await route.fulfill({ status: 202 });
  });
  return sent;
}
