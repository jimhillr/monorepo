import { expect, test } from '@playwright/test';

// Pane uses the design system's standard footer and its one-tap light/dark
// toggle instead of the old Appearance picker (Jim, 2026-12-05: "Can we
// convert pane to use our design system?").

test.beforeEach(async ({ page }) => {
  // Today reads GitHub through pane's Worker; answer with empty lists so these
  // tests never depend on GitHub.
  await page.route('**/api/github/**', (route) => {
    const url = route.request().url();
    return route.fulfill({
      json: url.includes('/ready') || url.includes('/merged') ? { total_count: 0, items: [] } : [],
    });
  });
});

test('the footer has About, Privacy, Help and Source, and no Appearance picker', async ({ page }) => {
  await page.goto('/');
  const footer = page.locator('footer.ds-site-footer');
  await expect(footer).toBeVisible();
  const nav = footer.getByRole('navigation', { name: 'Pane' });
  // Every app's About goes to the jimhillr site (Jim, 2026-12-13).
  await expect(nav.getByRole('link', { name: 'About' })).toHaveAttribute('href', 'https://www.jimhillr.com');
  for (const name of ['Privacy', 'Help', 'Source']) {
    await expect(nav.getByRole('link', { name })).toHaveAttribute(
      'href',
      /^https:\/\/github\.com\/jimhillr\/monorepo\/(blob|tree)\/main\/pane/,
    );
  }
  await expect(nav.getByRole('link', { name: 'Privacy' })).toHaveAttribute('href', /#privacy$/);
  await expect(footer).toContainText('Pane by jimhillr');
  await expect(footer.getByTestId('snapshot-footer')).toBeVisible();
  await expect(page.locator('.ds-theme-picker')).toHaveCount(0);
});

test('the header toggle switches between light and dark and remembers it', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('/');
  const html = page.locator('html');
  await page.getByRole('button', { name: 'Switch to dark mode' }).click();
  await expect(html).toHaveAttribute('data-scheme', 'dark');

  await page.reload();
  await expect(html).toHaveAttribute('data-scheme', 'dark');
  await page.getByRole('button', { name: 'Switch to light mode' }).click();
  await expect(html).toHaveAttribute('data-scheme', 'light');
});

test('a theme or accessible mode saved from the old picker is put back, keeping light or dark', async ({ page }) => {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem('seeded')) {
      localStorage.setItem('ds-theme', JSON.stringify({ theme: 'gamey', scheme: 'dark', a11y: 'on' }));
      sessionStorage.setItem('seeded', '1');
    }
  });
  await page.goto('/');
  const html = page.locator('html');
  await expect(html).toHaveAttribute('data-theme', 'professional');
  await expect(html).not.toHaveAttribute('data-a11y', /.*/);
  await expect(html).toHaveAttribute('data-scheme', 'dark');
  const saved = await page.evaluate(() => JSON.parse(localStorage.getItem('ds-theme') || '{}'));
  expect(saved).toMatchObject({ theme: 'professional', scheme: 'dark', a11y: 'system' });
});
