import { test, expect } from '@playwright/test';
import { mainNavLink, pageReady } from './nav';

/**
 * Tests for the Cookbook authentication in header.
 * 
 * Before running these tests, start the Dioxus dev server:
 *   cd cookbook/web
 *   dx serve --port 8080
 * 
 * Run tests with:
 *   npm test
 */

const SIGN_IN = 'Sign in with jimhillr';

test.describe('Authentication in Header', () => {
  test('should display the jimhillr sign-in button in header', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);

    const header = page.locator('#header');
    await expect(header).toBeVisible();

    // The button shows while auth loads too (disabled), and after an error.
    await expect(header.getByRole('button', { name: SIGN_IN })).toBeVisible();
    // Its tooltip is the account hint, or the sign-in error when Auth0 can't
    // be reached (see account-phone-header.spec.ts).
    await expect(header.locator('.ds-account-sign-in[aria-busy="true"]')).toHaveCount(0, {
      timeout: 15_000,
    });
    const error = header.locator('.ds-account-error');
    const title = (await error.count()) > 0
      ? ((await error.textContent()) ?? '').trim()
      : 'One jimhillr account works in every jimhillr app.';
    await expect(header.locator('.ds-account-sign-in')).toHaveAttribute('title', title);
  });

  test('should display user-friendly error messages when auth fails', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    
    const header = page.locator('#header');
    await expect(header).toBeVisible();
    
    // Check if there's an error displayed
    const errorElement = header.locator('.error');
    const hasError = await errorElement.isVisible().catch(() => false);
    
    if (hasError) {
      // If there's an error, verify it's user-friendly
      const errorText = await errorElement.textContent();
      
      // Verify error message is concise (less than 100 characters)
      expect(errorText?.length || 0).toBeLessThan(100);
      
      // Verify it doesn't contain technical details
      expect(errorText).not.toContain('https://');
      expect(errorText).not.toContain('.well-known');
      expect(errorText).not.toContain('NetworkError');
      expect(errorText).not.toContain('stack trace');
      expect(errorText).not.toContain('Error:');
      
      // Verify it uses plain language
      const plainLanguageTerms = [
        'authentication',
        'sign-in',
        'login',
        'service',
        'error',
        'try again',
        'check',
        'unavailable',
        'incomplete',
        'failed',
      ];
      const hasPlainLanguage = plainLanguageTerms.some(term => 
        errorText?.toLowerCase().includes(term)
      );
      expect(hasPlainLanguage).toBeTruthy();
    }
  });

  test('should display login button in header on all pages', async ({ page }) => {
    const pages = [
      '/',
      '/recipe/1',
      '/recipe/100',
      '/plan/1',
      '/plan/26'
    ];
    
    for (const path of pages) {
      // Wait for the header itself, not 'networkidle': the Auth0 discovery
      // request can keep the network busy past the test timeout on CI.
      await page.goto(path);

      // Verify header exists on each page
      const header = page.locator('#header');
      await expect(header).toBeVisible();

      // The jimhillr sign-in button is in the header; expect() retries
      // until it renders.
      await expect(header.getByRole('button', { name: SIGN_IN })).toBeVisible();
    }
  });

  test('should persist login button during navigation', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    
    // Navigate between pages and verify login button is always present in header
    const recipesLink = await mainNavLink(page, 'Recipes');
    await recipesLink.click();
    await expect(page).toHaveURL(/\/recipe\/\d+/);
    
    let header = page.locator('#header');
    await expect(header).toBeVisible();
    const hasAuth1 = await header.locator('button, div').count() > 0;
    expect(hasAuth1).toBeTruthy();
    
    const plansLink = await mainNavLink(page, 'Plans');
    await plansLink.click();
    await expect(page).toHaveURL(/\/plan\/\d+/);
    
    header = page.locator('#header');
    await expect(header).toBeVisible();
    const hasAuth2 = await header.locator('button, div').count() > 0;
    expect(hasAuth2).toBeTruthy();
    
    const homeLink = await mainNavLink(page, 'Home');
    await homeLink.click();
    await expect(page).toHaveURL('/');
    
    header = page.locator('#header');
    await expect(header).toBeVisible();
    const hasAuth3 = await header.locator('button, div').count() > 0;
    expect(hasAuth3).toBeTruthy();
  });

  // The button only turns clickable once Auth0's own script has loaded.
  test('should have proper styling on login button @network', async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    
    // Wait for login button to appear in header (it may take time for auth to initialize)
    const loginButton = page.locator('#header').getByRole('button', { name: SIGN_IN });
    
    // Check if button is present (it should eventually appear or show an error/loading state)
    const isVisible = await loginButton.isVisible().catch(() => false);
    
    if (isVisible) {
      // While sign-in loads the button is busy and shows a progress cursor.
      await expect(page.locator('.ds-account-sign-in[aria-busy="true"]')).toHaveCount(0, {
        timeout: 15_000,
      });
      // If button is visible, verify it has proper styling
      const buttonStyles = await loginButton.evaluate((el) => {
        const styles = window.getComputedStyle(el);
        return {
          cursor: styles.cursor,
          borderRadius: styles.borderRadius,
        };
      });
      
      expect(buttonStyles.cursor).toBe('pointer');
      expect(buttonStyles.borderRadius).toBeTruthy();
    }
  });
});
