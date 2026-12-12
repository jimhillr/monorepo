import { test, expect } from '@playwright/test';
import { pageReady } from './nav';

/**
 * Each weekly plan lists the staples the week assumes are in the kitchen
 * (COOK-008), once, above the shopping list, with the amounts its recipes
 * use. A theme still marked "(placeholder)" is left off until a curator
 * sets a real one.
 *
 * Week 50 has seven real recipes that share olive oil, garlic and spices.
 * (Placeholder recipes are left out of the list, so the week must be real.)
 */
test.describe('Plan theme and kitchen staples', { tag: '@req:COOK-008' }, () => {
  test('lists the kitchen staples once, above the shopping list', async ({ page }) => {
    await page.goto('/plan/50');
    await pageReady(page);

    const staplesSection = page.locator('.plan-staples');
    const shoppingList = page.locator('.plan-shopping-list');

    await expect(staplesSection.getByRole('heading', { name: 'Kitchen Staples' })).toBeVisible();
    await expect(staplesSection.locator('.staple-item')).toHaveText([
      '1 teaspoon black pepper',
      '20 cloves garlic',
      '8 teaspoons kosher salt',
      '14 tablespoons olive oil',
      '1 teaspoon toasted sesame oil',
      '2 tablespoons vegetable oil',
    ]);
    // The shopping list doesn't repeat them.
    await expect(shoppingList.getByRole('heading', { name: 'Staples' })).toHaveCount(0);
    await expect(shoppingList.locator('.shopping-item', { hasText: /olive oil|garlic/i }))
      .toHaveCount(0);

    const staplesBox = await staplesSection.boundingBox();
    const shoppingBox = await shoppingList.boundingBox();
    expect(staplesBox).not.toBeNull();
    expect(shoppingBox).not.toBeNull();
    expect(staplesBox!.y).toBeLessThan(shoppingBox!.y);
  });

  test('leaves a placeholder theme off the page', async ({ page }) => {
    await page.goto('/plan/49');
    await pageReady(page);

    await expect(page.locator('.plan-staples')).toBeVisible();
    await expect(page.locator('.plan-theme')).toHaveCount(0);
    await expect(page.locator('#content')).not.toContainText('placeholder');
  });
});
