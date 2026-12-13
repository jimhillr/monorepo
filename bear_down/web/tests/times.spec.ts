import { test, expect, type Page } from '@playwright/test';

/**
 * Game times read like a TV listing, and a game that has kicked off says
 * so: "In progress" for four hours, then "Played" without a pick, so a fan
 * isn't told whom to root for in a finished game. The sample guide is 2026
 * week 12, with nflverse's kickoff times (US Eastern).
 */
async function stubTelemetry(page: Page): Promise<void> {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
}

const game = (page: Page, matchup: string) => page.locator('li.game', { hasText: matchup });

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

test('games show their kickoff in Eastern time', async ({ page }) => {
  // The committed sample guide only: these games aren't on the live site.
  // Before the week starts: nothing has kicked off.
  await page.clock.setFixedTime(new Date('2026-11-24T12:00:00-05:00'));
  await stubTelemetry(page);
  await page.goto('/');
  await expect(game(page, 'Seahawks at 49ers').locator('.meta')).toHaveText(/^Sun, Nov 29 · 4:25 PM ET · /);
  await expect(game(page, 'Chiefs at Bills').locator('.meta')).toHaveText(/^Thu, Nov 26 · 8:20 PM ET · /);
  await expect(page.locator('.live')).toHaveCount(0);
  await expect(page.locator('li.game.played')).toHaveCount(0);
});

test('a game under way says so, and a finished one drops its pick', async ({ page }) => {
  // Sunday 6:00 PM ET: the 1:00 games are over, the 4:05 and 4:25 games are on.
  await page.clock.setFixedTime(new Date('2026-11-29T18:00:00-05:00'));
  await stubTelemetry(page);
  await page.goto('/');
  await expect(game(page, 'Seahawks at 49ers').locator('.live')).toHaveText('In progress');
  await expect(game(page, 'Seahawks at 49ers')).not.toHaveClass(/played/);
  const over = game(page, 'Saints at Bengals');
  await expect(over).toHaveClass(/played/);
  await expect(over.locator('.root')).toHaveText('Played: the guide updates soon');
  await expect(over.locator('.impact')).toHaveCount(0);
  // Sunday night's game hasn't started.
  await expect(game(page, 'Raiders at Browns').locator('.live')).toHaveCount(0);
  await expect(game(page, 'Raiders at Browns')).not.toHaveClass(/played/);
});
