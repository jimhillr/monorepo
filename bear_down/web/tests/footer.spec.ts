import { expect, test } from './app';

// The standard design-system footer replaced the Appearance picker
// (Jim, 2026-12-05: "replace it with a more standard footer with about,
// privacy etc.."). Its links and the Support note are Rust tests of the
// screen (`src/screens.rs`, E2E-001); what stays needs the browser's storage.
test.describe('site footer', () => {
  test('puts back a theme or accessible mode saved from the old picker, keeping light or dark', async ({ page }) => {
    await page.addInitScript(() => {
      if (!sessionStorage.getItem('seeded')) {
        localStorage.setItem('ds-theme', JSON.stringify({ theme: 'professional', scheme: 'dark', a11y: 'on' }));
        sessionStorage.setItem('seeded', '1');
      }
    });
    await page.goto('/');
    const html = page.locator('html');
    await expect(html).toHaveAttribute('data-theme', 'bears');
    await expect(html).not.toHaveAttribute('data-a11y', /.*/);
    await expect(html).toHaveAttribute('data-scheme', 'dark');
    const saved = await page.evaluate(() => JSON.parse(localStorage.getItem('ds-theme') || '{}'));
    expect(saved).toMatchObject({ theme: 'bears', scheme: 'dark', a11y: 'system' });
  });
});
