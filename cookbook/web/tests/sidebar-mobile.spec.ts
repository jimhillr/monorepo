import { expect } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';

/**
 * Tests for the Cookbook sidebar mobile responsiveness.
 * 
 * These tests verify that the sidebar is closed by default on mobile devices
 * and can be opened/closed using the hamburger menu, and that picking a page closes it.
 */

test.describe('Sidebar Mobile Responsiveness', { tag: '@req:COOK-004' }, () => {
  // Configure these tests to run only on mobile viewports
  test.use({ 
    viewport: { width: 375, height: 667 } // iPhone SE size
  });

  test('should hide sidebar by default on mobile', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    
    // On mobile, sidebar should be hidden by default
    const sidebar = page.locator('#sidebar');
    // Accept either hidden class or simply not visible via CSS
    await expect(sidebar).not.toBeVisible();
  });

  test('should show sidebar when hamburger is clicked on mobile', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    
    // Sidebar should be hidden initially
    const sidebar = page.locator('#sidebar');
    await expect(sidebar).not.toBeVisible();
    
    // Click hamburger button to show sidebar
    const hamburger = page.locator('#header .hamburger-btn');
    await hamburger.click();
    await page.waitForTimeout(400); // Wait for animation
    
    // Sidebar should now be visible
    await expect(sidebar).toBeVisible();
  });

  test('should hide sidebar when hamburger is clicked again on mobile', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    
    const sidebar = page.locator('#sidebar');
    const hamburger = page.locator('#header .hamburger-btn');
    
    // Initially hidden on mobile
    await expect(sidebar).not.toBeVisible();
    
    // Click to show
    await hamburger.click();
    await page.waitForTimeout(400);
    await expect(sidebar).toBeVisible();
    
    // Click to hide again
    await hamburger.click();
    await page.waitForTimeout(400);
    await expect(sidebar).not.toBeVisible();
  });

  test('hamburger button aria-expanded should be false initially on mobile', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    
    const hamburger = page.locator('#header .hamburger-btn');
    
    // On mobile, should start as collapsed (false)
    await expect(hamburger).toHaveAttribute('aria-expanded', 'false');
  });

  test('should allow navigation with sidebar open on mobile', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    
    // Open sidebar
    const hamburger = page.locator('#header .hamburger-btn');
    await hamburger.click();
    await page.waitForTimeout(400);
    
    // Navigate using sidebar link
    const recipeLink = page.locator('#sidebar .sidebar-section').first().locator('a').first();
    await recipeLink.click();
    
    // Should navigate to recipe page
    await expect(page).toHaveURL(/\/recipe\/\d+/);
  });

  for (const name of ['a day', 'a week', 'a main link']) {
    test(`picking ${name} closes the menu and shows the page's title`, async ({ page }) => {
      await page.goto('/');
      await pageReady(page);

      const sidebar = page.locator('#sidebar');
      const hamburger = page.locator('#header .hamburger-btn');
      await hamburger.click();
      await expect(sidebar).toBeVisible();

      const links = {
        'a day': sidebar.locator('.sidebar-section').first().locator('a').last(),
        'a week': sidebar.locator('.sidebar-section').nth(1).locator('a').last(),
        'a main link': sidebar.locator('.sidebar-nav a', { hasText: 'Recipes' }),
      };
      const link = links[name as keyof typeof links];
      const href = await link.getAttribute('href');
      await link.click();

      await expect(page).toHaveURL(new RegExp(`${href}$`));
      await expect(sidebar).not.toBeVisible();
      await expect(hamburger).toHaveAttribute('aria-expanded', 'false');

      const title = page.locator('#content h1');
      await expect(title).toBeFocused();
      await expect(title).toBeInViewport({ ratio: 1 });
      // Below the fixed header, not under it.
      const header = await page.locator('#header').boundingBox();
      const box = await title.boundingBox();
      expect(box!.y).toBeGreaterThanOrEqual(header!.y + header!.height);
    });
  }

  test('picking the page you are on closes the menu too', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);

    const sidebar = page.locator('#sidebar');
    await page.locator('#header .hamburger-btn').click();
    await sidebar.locator('.sidebar-nav a', { hasText: 'Home' }).click();

    await expect(sidebar).not.toBeVisible();
    await expect(page.locator('#content h1')).toBeFocused();
  });
});

test.describe('Sidebar Desktop Behavior', () => {
  // Configure these tests to run only on desktop viewports
  test.use({ 
    viewport: { width: 1280, height: 720 }
  });

  test('should show sidebar by default on desktop', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    
    // On desktop, sidebar should be visible by default
    const sidebar = page.locator('#sidebar');
    await expect(sidebar).not.toHaveClass(/hidden/);
  });

  test('hamburger button aria-expanded should be true initially on desktop', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    
    const hamburger = page.locator('#header .hamburger-btn');
    
    // On desktop, should start as expanded (true)
    await expect(hamburger).toHaveAttribute('aria-expanded', 'true');
  });

  test('the sidebar stays open after picking a day on desktop', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);

    const sidebar = page.locator('#sidebar');
    await sidebar.locator('.sidebar-section').first().locator('a').first().click();

    await expect(page).toHaveURL(/\/recipe\/\d+/);
    await expect(sidebar).toBeVisible();
    await expect(sidebar).not.toHaveClass(/hidden/);
  });
});
