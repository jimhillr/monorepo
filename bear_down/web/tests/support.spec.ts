import { expect, test } from '@playwright/test';

// Revenue phase 2 (decision 0012): a quiet Support note in the footer. Apps
// never link to GitHub, so the GitHub Sponsors link came down (2026-12-06,
// sponsorship portal phase 0); until Bear Down's own sponsor page exists the
// note says we don't take money yet. No banner shows until the build ships
// the ledger's runway.
test.describe('support note', () => {
  test("says Bear Down stays free, doesn't take money yet and links its own money page", async ({ page }) => {
    await page.goto('/');
    const note = page.locator('footer.ds-site-footer details#support');
    await expect(note).toBeVisible();
    await expect(note).not.toHaveAttribute('open', /.*/);
    await note.locator('summary').click();
    await expect(note).toContainText('Bear Down is free and stays free');
    await expect(note).toContainText("We don't take money yet");
    await expect(note).not.toContainText('GitHub');
    await expect(note.getByRole('link')).toHaveCount(1);
    await expect(note.getByRole('link', { name: 'See where the money goes' }))
      .toHaveAttribute('href', '/money');
  });

  test('links no sponsor page anywhere', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('main')).toBeVisible();
    await expect(page.locator('a.sponsor-link')).toHaveCount(0);
    await expect(page.locator('a[href*="github.com/sponsors"]')).toHaveCount(0);
  });

  test('shows no funding banner while no runway ships with the page', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('main')).toBeVisible();
    await expect(page.locator('.ds-funding')).toHaveCount(0);
  });
});
