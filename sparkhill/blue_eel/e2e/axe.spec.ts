import AxeBuilder from '@axe-core/playwright';
import { openLeftBar, openSettings, settingsPage } from './settings-panel';
import { expect, test, type Page } from '@playwright/test';

/**
 * axe finds no serious or critical accessibility problem on any screen
 * (WEB-204 in standards/docs/web.md): home, each practice level before and
 * after Start, the menu, the settings panel, congratulations, privacy and the wrong
 * page.
 */

/** Runs axe on the page as it is now and fails on serious or critical results. */
async function expectAccessible(page: Page, screen: string): Promise<void> {
  const results = await new AxeBuilder({ page })
    // SPRK-007 turns pinch zoom off on purpose, so tracing on a phone draws
    // instead of zooming, as on the live app.
    .disableRules(['meta-viewport'])
    .analyze();
  const bad = results.violations
    .filter((v) => v.impact === 'serious' || v.impact === 'critical')
    .map((v) => `${v.id}: ${v.nodes.map((n) => `${n.target.join(' ')} (${n.failureSummary ?? ''})`).join(', ')}`);
  expect(bad, screen).toEqual([]);
}

test('no serious accessibility problem on any screen @smoke @req:SPRK-007 @eval:no-serious-axe-findings', async ({ page }) => {
  await page.goto('/');
  await expectAccessible(page, 'home');

  // The left bar: a drawer behind the menu button on a phone, a rail on a
  // wide screen (sparkhill decision 0007).
  await openLeftBar(page);
  await expectAccessible(page, 'left bar');
  if (await page.getByRole('dialog', { name: 'Menu' }).isVisible()) await page.keyboard.press('Escape');

  await openSettings(page);
  await expect(settingsPage(page)).toBeVisible();
  await expectAccessible(page, 'practice settings');

  await page.getByRole('button', { name: /This device\s*Guest/ }).click();
  await expectAccessible(page, 'actor menu');

  for (const level of ['letter', 'word', 'capital']) {
    await page.goto(`/${level}`);
    await expectAccessible(page, `${level} before Start`);
    await page.getByRole('button', { name: 'Start' }).click();
    await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
    await expectAccessible(page, `${level} after Start`);
  }

  await page.goto('/congratulations');
  await expectAccessible(page, 'congratulations');
  await page.goto('/privacy');
  await expectAccessible(page, 'privacy');
  await page.goto('/no-such-page');
  await expectAccessible(page, 'wrong page');
});
