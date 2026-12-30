import { expect, test } from './csp';

/**
 * Every page has its own title and description (WEB-101), one `h1`
 * (WEB-204), and the practice page names its ✓ button and canvas
 * (src/components/page_head.rs).
 */

const PAGES = [
  { path: '/', title: 'Blue Eel · Learn to write by tracing letters' },
  { path: '/letter', title: 'Letter practice · Blue Eel' },
  { path: '/word', title: 'Word practice · Blue Eel' },
  { path: '/capital', title: 'Capital practice · Blue Eel' },
  { path: '/congratulations', title: 'Congratulations · Blue Eel' },
  { path: '/grown-ups', title: 'What an account adds · Blue Eel' },
  { path: '/create-account', title: 'Create a free account · Blue Eel' },
  { path: '/join', title: 'Invitation · Blue Eel' },
  { path: '/privacy', title: 'Privacy · Blue Eel' },
  { path: '/money', title: 'Where the money goes · Blue Eel' },
  { path: '/no-such-page', title: 'Page not found · Blue Eel' },
];

test('each page has its own title, description and one heading @smoke @req:SPRK-007 @eval:page-titles-and-headings', async ({ page }) => {
  const descriptions = new Set<string>();
  for (const { path, title } of PAGES) {
    await page.goto(path);
    await expect(page).toHaveTitle(title);
    await expect(page.locator('h1')).toHaveCount(1);
    const description = page.locator('meta[name="description"]');
    await expect(description).toHaveCount(1);
    await expect
      .poll(async () => ((await description.getAttribute('content')) ?? '').length, { message: path })
      .toBeGreaterThanOrEqual(70);
    const content = (await description.getAttribute('content')) ?? '';
    expect(content.length, path).toBeLessThanOrEqual(160);
    expect(descriptions.has(content), `${path} repeats a description`).toBe(false);
    descriptions.add(content);
  }
});

test('the practice page names its Done button and writing area @req:SPRK-007 @eval:page-titles-and-headings', async ({ page }) => {
  await page.goto('/letter?practice=b');
  await page.getByRole('button', { name: 'Start' }).click();
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  // The jimhillr check icon, not a Unicode ✓ that every device draws its own way.
  await expect(page.getByRole('button', { name: 'Done' }).locator('svg.ds-icon-check')).toBeVisible();
  await expect(page.getByLabel('Writing area')).toBeVisible();
  await expect(page.getByRole('heading', { level: 1 })).toContainText('Try b');
});
