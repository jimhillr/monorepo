import { expect } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';
import AxeBuilder from '@axe-core/playwright';

/**
 * Accessibility tests for the Cookbook web application.
 *
 * These tests use axe-core to check for WCAG compliance violations
 * on key pages of the application.
 *
 * Before running these tests, start the Dioxus dev server:
 *   mise run dev
 *
 * Run tests with:
 *   npm test
 */

test.describe('Accessibility', { tag: ['@req:COOK-005', '@smoke'] }, () => {
  test('home page should have no critical accessibility violations', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);

    const results = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa'])
      .analyze();

    expect(results.violations).toEqual([]);
  });

  test('recipe page should have no critical accessibility violations', async ({ page }) => {
    await page.goto('/recipe/1');
    await pageReady(page);

    const results = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa'])
      .analyze();

    expect(results.violations).toEqual([]);
  });

  test('plan page should have no critical accessibility violations', async ({ page }) => {
    await page.goto('/plan/1');
    await pageReady(page);

    const results = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa'])
      .analyze();

    expect(results.violations).toEqual([]);
  });

  test('404 page should have no critical accessibility violations', async ({ page }) => {
    await page.goto('/invalid-route');
    await pageReady(page);

    const results = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa'])
      .analyze();

    expect(results.violations).toEqual([]);
  });

  // One heading and clean landmarks, so a screen reader finds the page itself
  // (WEB-204). The header's site name used to be a second h1, outside main.
  for (const path of ['/', '/recipe/188', '/plan/25', '/privacy', '/invalid-route']) {
    test(`${path} has one h1, inside main`, async ({ page }) => {
      await page.goto(path);
      await pageReady(page);

      await expect(page.locator('h1')).toHaveCount(1);
      await expect(page.getByRole('main').locator('h1')).toHaveCount(1);
      const results = await new AxeBuilder({ page })
        .withRules(['landmark-one-main', 'landmark-no-duplicate-main', 'landmark-unique', 'page-has-heading-one', 'region'])
        .analyze();

      expect(results.violations).toEqual([]);
    });
  }
});
