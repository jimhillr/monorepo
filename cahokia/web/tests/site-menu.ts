import { type Page } from '@playwright/test';

/**
 * Follows a link to one of the site's pages as a person would: from the
 * header, or on a phone, whose header has room for the family tree alone,
 * from the menu.
 */
export async function followSiteLink(page: Page, name: string) {
  const inHeader = page
    .getByRole('navigation', { name: 'Site' })
    .getByRole('link', { name, exact: true });
  if (await inHeader.isVisible()) {
    await inHeader.click();
    return;
  }
  await page.getByRole('button', { name: 'Menu' }).click();
  await page
    .getByRole('navigation', { name: 'Menu' })
    .getByRole('link', { name, exact: true })
    .click();
}
