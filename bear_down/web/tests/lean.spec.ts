import { test, expect } from '@playwright/test';

/**
 * BEAR-017: a pick whose direction didn't hold under every second opinion
 * is a lean, not a firm pick. In the committed week the Steelers pick turns
 * around if teams are further from their ratings than the model assumes, so
 * its card says "Probably" and its first reason says why; firm picks keep
 * "Root for".
 */
test('a lean says it is a lean and why', { tag: '@req:BEAR-017' }, async ({ page }) => {
  // Before the week's kickoffs, so every game still shows its pick.
  await page.clock.setFixedTime(new Date('2026-11-24T12:00:00-05:00'));
  await page.goto('/?arm=a');
  const lean = page.locator('li.game', { hasText: 'Broncos at Steelers' });
  await expect(lean.locator('.root')).toHaveText('Probably the Pittsburgh Steelers');
  await expect(lean.locator('.root')).toHaveClass(/\blean\b/);
  await expect(lean.locator('.why li').first()).toHaveText(
    'A lean, not a firm pick: the answer changes if teams are further from their ratings than we assume.',
  );

  const firm = page.locator('li.game', { hasText: 'Seahawks at 49ers' });
  await expect(firm.locator('.root')).toHaveText('Root for the Seattle Seahawks');
  await expect(firm.locator('.root')).not.toHaveClass(/\blean\b/);
});
