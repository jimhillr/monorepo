import { expect, test } from '@playwright/test';

/**
 * "How it works" (BEAR-016, decision 0021): what the model uses and can't
 * see, the published record scored and the 2005 to 2025 backtest, on its
 * own place in the menu (`/how-it-works`). The deploy
 * writes record.json from the live Worker's record; the committed one is
 * a sample. How the record reads when scored, split, empty or missing is
 * a Rust test of the screen (`src/screens.rs`, E2E-001).
 */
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
});
