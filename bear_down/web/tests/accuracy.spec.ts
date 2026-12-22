import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * "How it works" (BEAR-016, decision 0021): what the model uses and can't
 * see, the published record scored and the 2005 to 2025 backtest, on its
 * own place in the menu (`/how-it-works`). The deploy
 * writes record.json from the live Worker's record; the committed one is
 * a sample, and these tests stub it for the empty and broken cases.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'record.json'), 'utf8'));

const section = (page: import('@playwright/test').Page) => page.locator('section#accuracy');

test.describe('How accurate is this @req:BEAR-016', () => {
  test('shows the record, the past seasons and the model\'s limits', { tag: '@smoke' }, async ({ page }) => {
    await page.goto('/how-it-works?arm=a');
    // Its own place in the menu (decision 0021), not under the games.
    await expect(page.locator('li.game')).toHaveCount(0);
    const accuracy = section(page);
    await expect(accuracy.getByRole('heading', { name: 'How it works' })).toBeVisible();
    await expect(accuracy.getByRole('heading', { name: 'How accurate is it?' })).toBeVisible();
    await expect(accuracy).toContainText('A chance, not a promise');
    await expect(accuracy.getByRole('heading', { name: 'What the model uses' })).toBeVisible();
    await expect(accuracy.getByRole('heading', { name: "What it can't see" })).toBeVisible();
    await expect(accuracy).toContainText('three times in ten');
    // One sentence and the record's headline number lead (decision 0021, part 4).
    await expect(accuracy.locator('.accuracy-headline')).toContainText('Brier score');
    // The 2005 to 2025 backtest, as a table with a row per range.
    await expect(accuracy.getByRole('heading', { name: /^Tested on 2005 to \d{4}$/ })).toBeVisible();
    await accuracy.getByText(/^Tested on 2005/).click();
    const playoffs = accuracy.getByRole('table', { name: /^Playoff odds, 2005 to/ });
    await expect(playoffs.getByRole('columnheader', { name: 'Made it' })).toBeVisible();
    expect(await playoffs.locator('tbody tr').count()).toBeGreaterThanOrEqual(5);
    await expect(accuracy.locator('.model-version')).toContainText(/Model version \d{4}-\d\d-\d\d\./);
  });

  test('the guide\'s simulated-seasons line and the menu both open it', async ({ page }) => {
    await page.goto('/?arm=a');
    await expect(page.locator('section#accuracy')).toHaveCount(0);
    const link = page.locator('main footer').getByRole('link', { name: 'How it works' }).first();
    await expect(link).toHaveAttribute('href', '/how-it-works?arm=a');
    await link.click();
    await expect(page).toHaveURL(/\/how-it-works\?arm=a$/);
    await expect(section(page).getByRole('heading', { name: 'How it works' })).toBeVisible();
    // Back goes to the games again.
    await page.goBack();
    await expect(page.locator('li.game').first()).toBeVisible();
    await expect(page.locator('section#accuracy')).toHaveCount(0);
  });

  test('scores this season\'s record and says when it is too small to judge', async ({ page }) => {
    await page.route('**/record.json', (route) => route.fulfill({ json: sample }));
    await page.goto('/how-it-works?arm=a');
    const accuracy = section(page);
    await accuracy.getByText("This season's record").click();
    await expect(accuracy).toContainText('Since December 13, 2026, every build is saved as published');
    const games = accuracy.getByRole('table', { name: /^Our game picks: 12 played, 4 still to play\.$/ });
    await expect(games.getByRole('row', { name: /^70 to 80% 3 74% 100%$/ })).toBeVisible();
    await expect(accuracy).toContainText('Too few games to judge yet');
    await expect(accuracy).toContainText('playoffs when the field is set (64 waiting)');
  });

  test('splits the game picks into the betting line and Elo once Elo has 30 scored', async ({ page }) => {
    const games = (scored: number, pending: number) => ({ ...sample.games, scored, pending });
    const split = {
      ...sample,
      games: games(42, 4),
      by_source: [
        { source: 'line', games: games(10, 3) },
        { source: 'elo', games: games(30, 1) },
        { source: 'unknown', games: games(2, 0) },
      ],
    };
    await page.route('**/record.json', (route) => route.fulfill({ json: split }));
    await page.goto('/how-it-works?arm=a');
    const accuracy = section(page);
    await accuracy.getByText("This season's record").click();
    await expect(accuracy.getByRole('table', { name: /^Our game picks: / })).toHaveCount(0);
    await expect(accuracy.getByRole('table', { name: 'Our game picks from the betting line: 10 played, 3 still to play.' })).toBeVisible();
    await expect(accuracy.getByRole('table', { name: 'Our game picks from Elo ratings, before a line was posted: 30 played, 1 still to play.' })).toBeVisible();
    await expect(accuracy).toContainText('2 played games are in neither table');
  });

  test('says the record is starting when there is none yet', async ({ page }) => {
    const empty = {
      ...sample,
      started: null,
      builds: 0,
      models: [],
      games: { scored: 0, pending: 0, brier: null, base_rate_brier: null, bins: [] },
      playoffs: { scored: 0, pending: 0, brier: null, base_rate_brier: null, bins: [] },
      champion: { scored: 0, pending: 0, brier: null, base_rate_brier: null, bins: [] },
    };
    await page.route('**/record.json', (route) => route.fulfill({ json: empty }));
    await page.goto('/how-it-works?arm=a');
    const accuracy = section(page);
    await expect(accuracy).toContainText('starting now');
    await expect(accuracy.getByRole('table', { name: /^Our game picks/ })).toHaveCount(0);
    await expect(accuracy.getByRole('heading', { name: /^Tested on 2005/ })).toBeVisible();
  });

  test('says so when the record can\'t be loaded, and still explains the model', async ({ page }) => {
    await page.route('**/record.json', (route) => route.fulfill({ status: 404, body: '' }));
    await page.goto('/how-it-works?arm=a');
    const accuracy = section(page);
    await expect(accuracy).toContainText("The record of past predictions couldn't be loaded.");
    await expect(accuracy.getByRole('heading', { name: 'What the model uses' })).toBeVisible();
  });
});
