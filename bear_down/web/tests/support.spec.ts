import { expect, test } from '@playwright/test';

// Revenue phase 2 (decision 0012): a quiet Support note in the footer.
// Until a sponsor page exists it asks for nothing, and no banner shows.
test.describe('support note', () => {
  test('says Bear Down stays free and that we take no money yet', async ({ page }) => {
    await page.goto('/');
    const note = page.locator('footer.ds-site-footer details#support');
    await expect(note).toBeVisible();
    await expect(note).not.toHaveAttribute('open', /.*/);
    await note.locator('summary').click();
    await expect(note).toContainText('Bear Down is free and stays free');
    await expect(note).toContainText("We don't take money yet");
    await expect(note.getByRole('link', { name: 'See where the money goes' }))
      .toHaveAttribute('href', /^https:\/\/github\.com\/jimhillr\/monorepo\/blob\/main\/cost\/docs\/money\.md$/);
    await expect(note.getByRole('link', { name: 'Sponsor on GitHub' })).toHaveCount(0);
  });

  test('shows no funding banner while no runway ships with the page', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('main')).toBeVisible();
    await expect(page.locator('.ds-funding')).toHaveCount(0);
  });
});
