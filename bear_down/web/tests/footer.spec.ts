import { expect, test } from '@playwright/test';

// The standard design-system footer replaced the Appearance picker
// (Jim, 2026-12-05: "replace it with a more standard footer with about,
// privacy etc..").
test.describe('site footer', () => {
  test('shows About, Privacy, Help and Source, and no Appearance picker', async ({ page }) => {
    await page.goto('/');
    const footer = page.locator('footer.ds-site-footer');
    await expect(footer).toBeVisible();
    const nav = footer.getByRole('navigation', { name: 'Bear Down' });
    // Every app's About goes to the jimhillr site (Jim, 2026-12-13).
    await expect(nav.getByRole('link', { name: 'About' })).toHaveAttribute('href', 'https://www.jimhillr.com');
    for (const name of ['Privacy', 'Help', 'Source']) {
      await expect(nav.getByRole('link', { name })).toHaveAttribute('href', /^https:\/\/github\.com\/jimhillr\/monorepo\//);
    }
    await expect(nav.getByRole('link', { name: 'Privacy' })).toHaveAttribute('href', /#privacy$/);
    await expect(footer).toContainText('Bear Down by jimhillr');
    await expect(page.locator('.ds-theme-picker')).toHaveCount(0);
  });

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
