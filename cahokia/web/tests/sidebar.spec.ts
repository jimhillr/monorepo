import { expect } from '@playwright/test';
import { test } from './app';

/**
 * Playwright tests for Cahokia sidebar component.
 * 
 * The dev server is automatically started by Playwright before tests run.
 * See playwright.config.ts webServer configuration for details.
 * 
 * Run tests with:
 *   npm test -- sidebar.spec.ts
 */

test.describe('Sidebar Component @req:CAHO-005', () => {
  test('should display sidebar toggle button in header', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    // Check that the sidebar toggle button exists
    const toggleButton = page.locator('.sidebar-toggle');
    await expect(toggleButton).toBeVisible();
    
    // It shows the menu icon and is called "Menu"
    await expect(toggleButton).toHaveAccessibleName('Menu');
    await expect(toggleButton.locator('.ds-icon-menu')).toBeVisible();
  });

  test('sidebar should be hidden by default', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    // Check that the sidebar exists, hidden and not only off-screen
    const sidebar = page.locator('#sidebar');
    await expect(sidebar).toHaveCount(1);
    await expect(sidebar).toBeHidden();
    
    // Verify it does not have the 'open' class initially
    const hasOpenClass = await sidebar.evaluate((el) => el.classList.contains('open'));
    expect(hasOpenClass).toBe(false);
  });

  test('should open sidebar when toggle button is clicked', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    const sidebar = page.locator('#sidebar');
    const toggleButton = page.locator('.sidebar-toggle');
    
    // Verify sidebar is not open initially
    let hasOpenClass = await sidebar.evaluate((el) => el.classList.contains('open'));
    expect(hasOpenClass).toBe(false);
    
    // Click the toggle button
    await toggleButton.click();
    
    // Wait a bit for the animation
    await page.waitForTimeout(100);
    
    // Verify sidebar now has the 'open' class
    hasOpenClass = await sidebar.evaluate((el) => el.classList.contains('open'));
    expect(hasOpenClass).toBe(true);
  });

  test('should display sidebar content when open', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    const toggleButton = page.locator('.sidebar-toggle');
    
    // Open the sidebar
    await toggleButton.click();
    await page.waitForTimeout(100);
    
    // Check that sidebar content is visible
    const sidebarContent = page.locator('.sidebar-content');
    await expect(sidebarContent).toBeVisible();
    
    // Verify the content heading
    await expect(sidebarContent.locator('h2')).toHaveText('Controls');
    
    // The design system's appearance picker is the first control.
    await expect(sidebarContent.locator('.ds-theme-picker')).toBeVisible();
  });

  test('should close sidebar when close button is clicked', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    const sidebar = page.locator('#sidebar');
    const toggleButton = page.locator('.sidebar-toggle');
    
    // Open the sidebar
    await toggleButton.click();
    await page.waitForTimeout(100);
    
    // Verify sidebar is open
    let hasOpenClass = await sidebar.evaluate((el) => el.classList.contains('open'));
    expect(hasOpenClass).toBe(true);
    
    // Click the close button inside the sidebar
    const closeButton = page.locator('.sidebar-content button:has-text("Close")');
    await closeButton.click();
    
    // Wait a bit for the animation
    await page.waitForTimeout(100);
    
    // Verify sidebar is closed
    hasOpenClass = await sidebar.evaluate((el) => el.classList.contains('open'));
    expect(hasOpenClass).toBe(false);
  });

  test('should toggle sidebar open and closed multiple times', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    const sidebar = page.locator('#sidebar');
    const toggleButton = page.locator('.sidebar-toggle');
    const closeButton = page.locator('.sidebar-content button:has-text("Close")');
    
    // Verify initial state
    let hasOpenClass = await sidebar.evaluate((el) => el.classList.contains('open'));
    expect(hasOpenClass).toBe(false);
    
    // Toggle open
    await toggleButton.click();
    await page.waitForTimeout(100);
    hasOpenClass = await sidebar.evaluate((el) => el.classList.contains('open'));
    expect(hasOpenClass).toBe(true);
    
    // Close using the close button inside sidebar (toggle button is covered when sidebar is open)
    await closeButton.click();
    await page.waitForTimeout(100);
    hasOpenClass = await sidebar.evaluate((el) => el.classList.contains('open'));
    expect(hasOpenClass).toBe(false);
    
    // Toggle open again
    await toggleButton.click();
    await page.waitForTimeout(100);
    hasOpenClass = await sidebar.evaluate((el) => el.classList.contains('open'));
    expect(hasOpenClass).toBe(true);
  });

  test('sidebar should have correct styling classes', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    const sidebar = page.locator('#sidebar');
    
    // Verify the sidebar has the correct ID
    await expect(sidebar).toHaveAttribute('id', 'sidebar');
    
    // Open the sidebar
    const toggleButton = page.locator('.sidebar-toggle');
    await toggleButton.click();
    await page.waitForTimeout(100);
    
    // Verify sidebar content has the correct class
    const sidebarContent = page.locator('.sidebar-content');
    await expect(sidebarContent).toHaveClass('sidebar-content');
  });

  test('sidebar should remain open when navigating to different pages', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    
    const sidebar = page.locator('#sidebar');
    const toggleButton = page.locator('.sidebar-toggle');
    
    // Open the sidebar
    await toggleButton.click();
    await page.waitForTimeout(100);
    
    // Verify sidebar is open
    let hasOpenClass = await sidebar.evaluate((el) => el.classList.contains('open'));
    expect(hasOpenClass).toBe(true);
    
    // Navigate from the header. Use the keyboard: on phone-width viewports the
    // open sidebar drawer overlays the header nav, so a pointer click would
    // land on the drawer instead of the link.
    await page.locator('.header-nav a:has-text("Family Tree")').focus();
    await page.keyboard.press('Enter');
    await expect(page).toHaveURL(/\/family-tree$/);
    await expect(sidebar).toHaveClass('open');
  });

  test('the closed menu is out of the keyboard\'s way', async ({ page, browserName }) => {
    // Safari's Tab key skips links unless the person turns that on.
    test.skip(browserName === 'webkit', 'Tab skips links in WebKit');
    await page.goto('/');
    await page.waitForLoadState('networkidle');

    await page.locator('.sidebar-toggle').focus();
    for (let i = 0; i < 6; i++) {
      await page.keyboard.press('Tab');
      const inside = await page.evaluate(
        () => document.activeElement?.closest('#sidebar') !== null,
      );
      expect(inside, `Tab ${i + 1}`).toBe(false);
    }
  });

  test('opening moves the keyboard into the menu, and closing moves it back', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    const sidebar = page.locator('#sidebar');
    const toggle = page.getByRole('button', { name: 'Menu' });
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    await expect(toggle).toHaveAttribute('aria-controls', 'sidebar');

    await toggle.focus();
    await page.keyboard.press('Enter');
    await expect(sidebar).toBeFocused();
    await expect(toggle).toHaveAttribute('aria-expanded', 'true');
    await page.keyboard.press('Tab');
    await expect(page.locator('.ds-theme-picker select').first()).toBeFocused();

    await page.keyboard.press('Escape');
    await expect(toggle).toBeFocused();
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    await expect(sidebar).toBeHidden();

    // Escape also works from the button itself.
    await page.keyboard.press('Enter');
    await expect(sidebar).toBeFocused();
    await toggle.focus();
    await page.keyboard.press('Escape');
    await expect(sidebar).toBeHidden();

    await page.keyboard.press('Enter');
    await sidebar.getByRole('button', { name: 'Close' }).click();
    await expect(toggle).toBeFocused();
  });
});
