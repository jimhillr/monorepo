import { test, expect, type Page } from './app';

/**
 * Game times read like a TV listing, and a game that has kicked off says
 * so: "In progress" for four hours, then "Played" without a pick, so a fan
 * isn't told whom to root for in a finished game. The sample guide is 2026
 * week 12, with nflverse's kickoff times (US Eastern).
 * What the page shows in the other cases is checked on the pretend device
 * (`src/screens.rs`, E2E-001); these need the browser.
 */
async function stubTelemetry(page: Page): Promise<void> {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
}

/** "Sun, Dec 6 · 1:00 PM ET · ", or "Sun, Dec 6 · " when nflverse has no time yet. */
const kickoff =
  /^(Sun|Mon|Tue|Wed|Thu|Fri|Sat), (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) \d{1,2}( · \d{1,2}:\d{2} (AM|PM) ET)? · /;

test('every game on the page shows its kickoff in Eastern time', { tag: '@smoke' }, async ({ page }) => {
  // Runs against whatever week the deployed guide lists, so it names no game.
  await stubTelemetry(page);
  await page.goto('/');
  const metas = page.locator('li.game .meta');
  await expect(metas.first()).toBeVisible();
  for (const meta of await metas.all()) {
    await expect(meta).toHaveText(kickoff);
  }
});
