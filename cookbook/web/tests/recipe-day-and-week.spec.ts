import { expect } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';

/**
 * A recipe says which day it is for and links to its week's plan and
 * shopping list, so a shared recipe link leads somewhere (COOK-006). Day 339
 * is the Wednesday of week 49's plan.
 */
test.describe('Recipe day and week', { tag: '@req:COOK-006' }, () => {
  test('names its weekday and links to its week', async ({ page }) => {
    await page.goto('/recipe/339');
    await pageReady(page);

    const when = page.locator('.recipe-when');
    await expect(when.locator('time')).toHaveText(/^Wednesday \d{1,2} [A-Z][a-z]+$/);
    await expect(when.locator('time')).toHaveAttribute('datetime', /^\d{4}-\d{2}-\d{2}$/);

    const weekLink = when.getByRole('link', { name: "Week 49's plan and shopping list" });
    await expect(weekLink).toHaveAttribute('href', '/plan/49');
    await weekLink.click();
    await expect(page).toHaveURL(/\/plan\/49$/);
    await expect(page.locator('.plan-recipes a[href="/recipe/339"]')).toBeVisible();
  });

  test('names today and this week when two plans hold the recipe', async ({ page }) => {
    // Day 270 is in week 39's plan (September) and week 53's (28 December).
    await page.clock.setFixedTime(new Date(2026, 11, 28, 12, 0, 0));
    await page.goto('/');
    await page.getByRole('link', { name: "See today's recipe" }).click();
    await expect(page).toHaveURL(/\/recipe\/270$/);

    const when = page.locator('.recipe-when');
    await expect(when.locator('time')).toHaveText('Monday 28 December');
    await when.getByRole('link', { name: "Week 53's plan and shopping list" }).click();
    await expect(page).toHaveURL(/\/plan\/53$/);
    const todayInPlan = page.locator('.plan-recipes .recipe-item', { hasText: '(Mon, 28-Dec)' });
    await expect(todayInPlan.getByRole('link')).toHaveAttribute('href', '/recipe/270');
  });

  test('leaves the internal day tag off', async ({ page }) => {
    await page.goto('/recipe/339');
    await pageReady(page);

    await expect(page.locator('.recipe-tags .tag').first()).toBeVisible();
    await expect(page.locator('.recipe-tags .tag', { hasText: /^day-/ })).toHaveCount(0);
  });
});
