import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * "How accurate is this?" (BEAR-016): the published record scored, the
 * 2005 to 2025 backtest and what the model uses and can't see. The deploy
 * writes record.json from the bear-down-record branch; the committed one is
 * a sample, and these tests stub it for the empty and broken cases.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'record.json'), 'utf8'));

const section = (page: import('@playwright/test').Page) => page.locator('section#accuracy');

test.describe('How accurate is this @req:BEAR-016', () => {
  test('shows the record, the past seasons and the model\'s limits', { tag: '@smoke' }, async ({ page }) => {
    await page.goto('/?arm=a');
    await expect(page.locator('li.game').first()).toBeVisible();
    const accuracy = section(page);
    await expect(accuracy.getByRole('heading', { name: 'How accurate is this?' })).toBeVisible();
    await expect(accuracy).toContainText('a chance, not a promise');
    await expect(accuracy.getByRole('heading', { name: 'What the model uses' })).toBeVisible();
    await expect(accuracy.getByRole('heading', { name: "What it can't see" })).toBeVisible();
    await expect(accuracy).toContainText('three times in ten');
    // The 2005 to 2025 backtest, as a table with a row per range.
    await expect(accuracy.getByRole('heading', { name: /^Tested on 2005 to \d{4}$/ })).toBeVisible();
    const playoffs = accuracy.getByRole('table', { name: /^Playoff odds, 2005 to/ });
    await expect(playoffs.getByRole('columnheader', { name: 'Made it' })).toBeVisible();
    expect(await playoffs.locator('tbody tr').count()).toBeGreaterThanOrEqual(5);
    await expect(accuracy.locator('.model-version')).toContainText(/Model version \d{4}-\d\d-\d\d\./);
    // The footer's simulated-seasons line links to the section.
    const link = page.locator('main footer').getByRole('link', { name: 'How accurate is this?' }).first();
    await expect(link).toHaveAttribute('href', '#accuracy');
  });

  test('scores this season\'s record and says when it is too small to judge', async ({ page }) => {
    await page.route('**/record.json', (route) => route.fulfill({ json: sample }));
    await page.goto('/?arm=a');
    const accuracy = section(page);
    await expect(accuracy).toContainText('Since December 13, 2026, every build of this page has been saved exactly as published');
    const games = accuracy.getByRole('table', { name: /^Our game picks: 12 played, 4 still to play\.$/ });
    await expect(games.getByRole('row', { name: /^70 to 80% 3 74% 100%$/ })).toBeVisible();
    await expect(accuracy).toContainText("That's too few games to judge by");
    await expect(accuracy).toContainText('playoff odds when the playoff field is set (64 waiting)');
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
    await page.goto('/?arm=a');
    const accuracy = section(page);
    await expect(accuracy).toContainText('starting now');
    await expect(accuracy.getByRole('table', { name: /^Our game picks/ })).toHaveCount(0);
    await expect(accuracy.getByRole('heading', { name: /^Tested on 2005/ })).toBeVisible();
  });

  test('says so when the record can\'t be loaded, and still explains the model', async ({ page }) => {
    await page.route('**/record.json', (route) => route.fulfill({ status: 404, body: '' }));
    await page.goto('/?arm=a');
    const accuracy = section(page);
    await expect(accuracy).toContainText("The record of past predictions couldn't be loaded.");
    await expect(accuracy.getByRole('heading', { name: 'What the model uses' })).toBeVisible();
  });
});
