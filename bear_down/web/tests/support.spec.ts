import { expect, test } from '@playwright/test';

// Revenue phase 2 (decision 0012): a quiet Support note in the footer,
// linking Jim's GitHub Sponsors page (2026-12-05). No banner shows until
// the build ships the ledger's runway.
test.describe('support note', () => {
  test('says Bear Down stays free and links Sponsors and the ledger', async ({ page }) => {
    await page.goto('/');
    const note = page.locator('footer.ds-site-footer details#support');
    await expect(note).toBeVisible();
    await expect(note).not.toHaveAttribute('open', /.*/);
    await note.locator('summary').click();
    await expect(note).toContainText('Bear Down is free and stays free');
    await expect(note).toContainText('locks nothing');
    await expect(note).toContainText("Gifts aren't tax-deductible");
    await expect(note.getByRole('link', { name: 'Sponsor on GitHub' }))
      .toHaveAttribute('href', 'https://github.com/sponsors/jimhillr');
    await expect(note.getByRole('link', { name: 'See where the money goes' }))
      .toHaveAttribute('href', /^https:\/\/github\.com\/jimhillr\/monorepo\/blob\/main\/cost\/docs\/money\.md$/);
  });

  test('shows no funding banner while no runway ships with the page', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('main')).toBeVisible();
    await expect(page.locator('.ds-funding')).toHaveCount(0);
  });
});
