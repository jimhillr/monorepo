import { expect } from '@playwright/test';
import { test } from './app';
import { followSiteLink } from './site-menu';

/**
 * Example Playwright test for Cahokia web application.
 * 
 * The dev server is automatically started by Playwright before tests run.
 * See playwright.config.ts webServer configuration for details.
 * 
 * Run tests with:
 *   npm test
 */

test.describe('Cahokia Web Application', () => {
  test('should load the home page', async ({ page }) => {
    // Navigate to the home page
    await page.goto('/');
    
    // Wait for the page to be fully loaded
    await page.waitForLoadState('networkidle');
    
    // Basic check that the page loaded
    await expect(page).toHaveTitle(/.+/);
  });

  test('should have a valid HTML structure', async ({ page }) => {
    await page.goto('/');
    
    // Check that basic HTML structure exists
    await expect(page.locator('html')).toBeVisible();
    await expect(page.locator('body')).toBeVisible();
  });

  test('should display header with Cahokia title', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    // Check that the header exists
    const header = page.locator('#header');
    await expect(header).toBeVisible();
    
    // Check that the Cahokia title is displayed
    const title = header.locator('h1');
    await expect(title).toHaveText('Cahokia');
  });

  test('should have navigation links in header', async ({ page, isMobile }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    // Check that navigation links exist
    const nav = page.locator('.header-nav');
    await expect(nav).toBeVisible();
    
    // The family tree is always there; a phone keeps the rest in the menu.
    await expect(nav.getByRole('link', { name: 'Family Tree' })).toBeVisible();
    for (const name of ['Home', 'About', 'History', 'Explore']) {
      await expect(nav.getByRole('link', { name })).toBeVisible({ visible: !isMobile });
    }
  });

  test('the menu links to every page', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Menu' }).click();
    await expect(
      page.getByRole('navigation', { name: 'Menu' }).getByRole('link'),
    ).toHaveText(['Home', 'Family Tree', 'About', 'History', 'Explore']);
  });

  test('the home page leads to the family tree', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('link', { name: 'See a family tree' }).click();
    await expect(page).toHaveURL(/\/family-tree$/);
    await expect(page.locator('svg.family-tree')).toBeVisible();
  });

  test('every page ends with this year\'s copyright line', async ({ page }) => {
    for (const path of ['/', '/about', '/history', '/explore', '/family-tree', '/no-such-page']) {
      await page.goto(path);
      await expect(page.getByRole('contentinfo')).toContainText(
        `© ${new Date().getFullYear()} Jim Hill`,
      );
    }
  });

  test('should navigate to About page', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    // Click the About link
    await followSiteLink(page, 'About');
    await page.waitForLoadState('networkidle');
    
    // Check that we're on the about page
    expect(page.url()).toContain('/about');
    
    // Check that the About page content is displayed
    await expect(page.locator('h2:has-text("About Cahokia")')).toBeVisible();
  });

  test('should navigate to History page', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    // Click the History link
    await followSiteLink(page, 'History');
    await page.waitForLoadState('networkidle');
    
    // Check that we're on the history page
    expect(page.url()).toContain('/history');
    
    // Check that the History page content is displayed
    await expect(page.locator('h2:has-text("History of Cahokia")')).toBeVisible();
  });

  test('should navigate to Explore page', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    // Click the Explore link
    await followSiteLink(page, 'Explore');
    await page.waitForLoadState('networkidle');
    
    // Check that we're on the explore page
    expect(page.url()).toContain('/explore');
    
    // Check that the Explore page content is displayed
    await expect(page.locator('h2:has-text("Explore Cahokia")')).toBeVisible();
  });

  test('should navigate back to Home page from other pages', async ({ page }) => {
    await page.goto('/about');
    await page.waitForLoadState('networkidle');
    
    // Click the Home link
    await followSiteLink(page, 'Home');
    await page.waitForLoadState('networkidle');
    
    // Check that we're on the home page
    expect(page.url()).not.toContain('/about');
    
    // Check that the Home page content is displayed (use unique hero h2)
    await expect(page.locator('#hero h2:has-text("Discover your ancestors!")')).toBeVisible();
  });
});
