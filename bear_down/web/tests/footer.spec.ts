import { expect, test } from './app';

// The standard design-system footer replaced the Appearance picker
// (Jim, 2026-12-05: "replace it with a more standard footer with about,
// privacy etc..").
test.describe('site footer', () => {
  test('shows About, Privacy and Help on its own origin, and no Source or Appearance picker', async ({ page }) => {
    await page.goto('/');
    const footer = page.locator('footer.ds-site-footer');
    await expect(footer).toBeVisible();
    const nav = footer.getByRole('navigation', { name: 'Bear Down' });
    // Every app's About goes to the jimhillr site (Jim, 2026-12-13).
    await expect(nav.getByRole('link', { name: 'About' })).toHaveAttribute('href', 'https://www.jimhillr.com');
    // Apps never link to the forge (Jim, 2026-12-05, PRV-002): Privacy and
    // Help go to the guide Bear Down serves itself, and there is no Source.
    await expect(nav.getByRole('link', { name: 'Privacy' })).toHaveAttribute('href', '/help#privacy');
    await expect(nav.getByRole('link', { name: 'Help' })).toHaveAttribute('href', '/help#getting-help');
    await expect(nav.getByRole('link', { name: 'Source' })).toHaveCount(0);
    await expect(footer.locator('a[href*="github.com"]')).toHaveCount(0);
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
