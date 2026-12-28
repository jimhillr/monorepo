import { test, expect, type Page } from './app';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * Bear Down shows facts, not betting lines or our own guesses (decision
 * 0028): no card names a favorite or a chance of winning, closed or open.
 * What the page shows in the other cases is checked on the pretend device
 * (`src/screens.rs`, E2E-001); these need the browser.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

async function serve(page: Page, json: unknown): Promise<void> {
  await page.route('**/api/{feedback,exposure,visit}', (route) =>
    route.fulfill({ status: 202 }),
  );
  await page.route('**/rooting.json', (route) => route.fulfill({ json }));
}

test('no game shows a betting line, a favorite or a win chance', { tag: ['@req:BEAR-007', '@smoke'] }, async ({ page }) => {
  // Before the week, while its games still have picks and their numbers.
  await page.clock.setFixedTime(new Date('2026-11-24T12:00:00-05:00'));
  await serve(page, sample);
  await page.goto('/');
  const cards = page.locator('li.game');
  await expect(cards).toHaveCount(sample.games.length);
  const card = cards.first();
  await expect(card.locator('.numbers').first()).toBeHidden();
  await card.locator('.why-disclosure > summary').click();
  await expect(card.locator('.numbers').first()).toBeVisible();
  // textContent reads what is still behind a tap too.
  for (const words of await cards.allTextContents()) {
    expect(words).not.toMatch(/favored|No favorite|to win \(|no line yet/);
  }
});
