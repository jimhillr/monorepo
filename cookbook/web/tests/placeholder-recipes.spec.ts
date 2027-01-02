import { expect } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';

/**
 * Generated placeholder recipes say plainly that they aren't real (COOK-010,
 * Jim 2026-12-06: "This week's menu was not useable"), and the plan page
 * leaves them out of the shopping list. Draft recipes show as normal.
 *
 * Since weeks 27-39 were written (December 2026), every day has a real
 * recipe, so the placeholder cases retired with the last placeholder week.
 * These cases check that real draft recipes still show as normal.
 */
test.describe('Placeholder recipes', { tag: ['@req:COOK-010', '@smoke'] }, () => {
  test('a draft recipe page shows as normal', async ({ page }) => {
    await page.goto('/recipe/344');
    await pageReady(page);

    await expect(page.locator('#content h1')).toHaveText('Greek Lemon Chicken and Potatoes');
    await expect(page.locator('.placeholder-note')).toHaveCount(0);
  });

  test('a week of real recipes shows as normal', async ({ page }) => {
    await page.goto('/plan/50');
    await pageReady(page);

    await expect(page.locator('.placeholder-note')).toHaveCount(0);
    await expect(page.locator('.plan-recipes .recipe-item')).toHaveCount(7);
    await expect(page.locator('.plan-recipes .placeholder-badge')).toHaveCount(0);
    await expect(page.locator('.plan-shopping-list .shopping-item').first()).toBeVisible();
  });
});
