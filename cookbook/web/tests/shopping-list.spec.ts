import { test, expect } from '@playwright/test';
import { pageReady } from './nav';

/**
 * The plan page's shopping list adds up (COOK-003): each ingredient appears
 * once with its quantities summed, and staples are left to the plan's
 * Kitchen Staples list.
 *
 * Week 50 has seven real recipes that share olive oil, garlic and spices.
 * (Placeholder recipes are left out of the list, so the week must be real.)
 */
test.describe('Shopping list', { tag: '@req:COOK-003' }, () => {
  test('sums repeated ingredients and leaves staples to Kitchen Staples', async ({ page }) => {
    await page.goto('/plan/50');
    await pageReady(page);

    const toBuy = page.locator('.plan-shopping-list .shopping-item');
    const staples = page.locator('.plan-staples .staple-item');

    await expect(staples.filter({ hasText: '14 tablespoons olive oil' })).toHaveCount(1);
    await expect(toBuy.filter({ hasText: '1 1/2 teaspoons ground cumin' })).toHaveCount(1);
    await expect(toBuy.filter({ hasText: 'olive oil' })).toHaveCount(0);
  });
});
