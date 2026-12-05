import { test, expect } from '@playwright/test';

/**
 * The Super Bowl list also shows each pick's playoff swing. It is signed
 * for the team picked: in the committed week, a Seahawks win at San
 * Francisco helps the Bears' Super Bowl odds but costs them playoff odds.
 */
test('a Super Bowl pick that costs playoff odds says so', { tag: '@req:BEAR-002' }, async ({ page }) => {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  // Before the week's kickoffs, so the game still shows its pick.
  await page.clock.setFixedTime(new Date('2026-11-24T12:00:00-05:00'));
  await page.goto('/?arm=a');
  const card = page.locator('li.game', { hasText: 'Seahawks at 49ers' });
  await expect(card.locator('.root')).toHaveText('Root for the Seattle Seahawks');
  await expect(card.locator('.impact').first()).toHaveText(/^\+1\.5% Super Bowl odds$/);
  await expect(card.locator('.impact.secondary')).toHaveText('−1.4% playoff odds');

  // Every other pick helps both goals, so it keeps its plus sign.
  await expect(page.locator('li.game .impact.secondary', { hasText: '−' })).toHaveCount(1);
});
