import { test, expect } from '@playwright/test';
import { pageReady } from './nav';

/**
 * Generated placeholder recipes say plainly that they aren't real (COOK-010,
 * Jim 2026-12-06: "This week's menu was not useable"), and the plan page
 * leaves them out of the shopping list. Draft recipes show as normal.
 *
 * Every day of week 39 (days 267 to 273) is still a placeholder; week 50 (day 344
 * among them) is real recipes in draft. When the last placeholder week is
 * written, these placeholder cases retire with it.
 */
test.describe('Placeholder recipes', { tag: '@req:COOK-010' }, () => {
  test('a placeholder recipe page says it is not a real recipe yet', async ({ page }) => {
    await page.goto('/recipe/267');
    await pageReady(page);

    const note = page.locator('.recipe-placeholder-note');
    await expect(note).toBeVisible();
    await expect(note).toContainText('Not a real recipe yet');
    await expect(note).toContainText('this day is still being written');

    // The note comes right after the title, before anything to cook from.
    const noteBox = await note.boundingBox();
    const ingredientsBox = await page.getByRole('heading', { name: 'Ingredients' }).boundingBox();
    expect(noteBox).not.toBeNull();
    expect(ingredientsBox).not.toBeNull();
    expect(noteBox!.y).toBeLessThan(ingredientsBox!.y);
  });

  test('a draft recipe page shows as normal', async ({ page }) => {
    await page.goto('/recipe/344');
    await pageReady(page);

    await expect(page.locator('#content h1')).toHaveText('Greek Lemon Chicken and Potatoes');
    await expect(page.locator('.placeholder-note')).toHaveCount(0);
  });

  test('a week of placeholders marks every day and has nothing to buy', async ({ page }) => {
    await page.goto('/plan/39');
    await pageReady(page);

    await expect(page.locator('.plan-placeholder-note')).toContainText(
      "this week's recipes are still being written",
    );
    await expect(page.locator('.plan-recipes .recipe-item.placeholder')).toHaveCount(7);
    await expect(page.locator('.plan-recipes .placeholder-badge').first()).toHaveText(
      'Not a real recipe yet',
    );
    const shoppingList = page.locator('.plan-shopping-list');
    await expect(shoppingList.locator('.shopping-item')).toHaveCount(0);
    await expect(shoppingList).toContainText("Nothing to buy yet: none of this week's recipes are real yet.");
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
