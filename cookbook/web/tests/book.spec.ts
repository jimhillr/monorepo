import { expect, type Page } from '@playwright/test';
import { test } from './app';
import { animationsDone } from './nav';

/**
 * The book viewer (COOK-014, Jim 2026-12-12: "one recipe per page with an
 * intro and index ... an interactive viewer in the app so I can preview
 * exactly what it would look like when printed. Each recipe should fit
 * cleanly on a medium sized tablet without scrolling").
 *
 * Pages are 7 x 10 inches (cookbook_core::book). The fit check prints the
 * whole book and fails on any page whose content runs past its edge, naming
 * the page and recipe, so a recipe too long for one page can't land.
 */

/** A 10.9 inch tablet held upright. */
const TABLET = { width: 820, height: 1180 };

async function bookReady(page: Page): Promise<void> {
  await expect(page.locator('.book-sheet.is-current')).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  await animationsDone(page);
}

test.describe('Book viewer', { tag: ['@req:COOK-014', '@smoke'] }, () => {
  test('opens at the title page, then the intro, recipes and index', async ({ page }) => {
    await page.goto('/book');
    await bookReady(page);

    await expect(page.locator('.book-sheet.is-current .book-title')).toHaveText(
      "The Engineer's 365 Cookbook",
    );
    await expect(page.locator('.book-position')).toContainText('Page 1 of');

    await page.locator('.book-next').click();
    await expect(page).toHaveURL(/\/book\/2$/);
    await expect(page.locator('.book-sheet.is-current .book-heading')).toHaveText('Introduction');

    // Page 3 is the first recipe, on a page of its own.
    await page.keyboard.press('ArrowRight');
    await expect(page).toHaveURL(/\/book\/3$/);
    const current = page.locator('.book-sheet.is-current');
    await expect(current.locator('.book-recipe-title')).toHaveCount(1);
    await expect(current.locator('.book-running-head')).toContainText('Week');
    await expect(current.getByRole('heading', { name: 'Ingredients' })).toBeVisible();
    await expect(current.getByRole('heading', { name: 'Method' })).toBeVisible();

    // The index links each recipe to its page.
    await page.getByRole('link', { name: 'Index', exact: true }).click();
    await bookReady(page);
    const entry = page.locator('.book-sheet.is-current .book-index-entry').first();
    const number = await entry.locator('.book-index-page').innerText();
    await entry.locator('a').click();
    await expect(page).toHaveURL(new RegExp(`/book/${number}$`));
    await expect(page.locator('.book-sheet.is-current .book-recipe-title')).toBeVisible();
  });

  test('the arrow keys turn pages without pressing anything first', async ({ page }) => {
    await page.goto('/book');
    await bookReady(page);
    await page.keyboard.press('ArrowRight');
    await expect(page).toHaveURL(/\/book\/2$/);
    await page.keyboard.press('ArrowRight');
    await expect(page).toHaveURL(/\/book\/3$/);
    await page.keyboard.press('ArrowLeft');
    await expect(page).toHaveURL(/\/book\/2$/);

    // Once the book is closed, the keys turn nothing.
    await page.getByRole('link', { name: 'Cookbook' }).click();
    await expect(page).toHaveURL('/');
    await page.keyboard.press('ArrowRight');
    await expect(page).toHaveURL('/');
  });

  test('a recipe page fills a medium tablet without scrolling', async ({ browser }) => {
    const context = await browser.newContext({ viewport: TABLET, userAgent: 'jimhillr-evals' });
    const page = await context.newPage();
    await page.goto('/book/3');
    await bookReady(page);

    const sheet = await page.locator('.book-sheet.is-current').boundingBox();
    expect(sheet).not.toBeNull();
    expect(sheet!.y + sheet!.height).toBeLessThanOrEqual(TABLET.height);
    expect(sheet!.width).toBeGreaterThan(TABLET.width * 0.8);
    const scrolls = await page.evaluate(
      () => document.scrollingElement!.scrollHeight > window.innerHeight,
    );
    expect(scrolls).toBe(false);
    await context.close();
  });

  test('every page fits on one printed page', async ({ page }) => {
    await page.goto('/book');
    await bookReady(page);
    await page.emulateMedia({ media: 'print' });

    const tooLong = await page.evaluate(() =>
      [...document.querySelectorAll<HTMLElement>('.book-sheet')]
        .filter((sheet) => {
          const body = sheet.querySelector<HTMLElement>('.book-page')!;
          const index = sheet.querySelector<HTMLElement>('.book-index');
          return (
            body.scrollHeight > body.clientHeight + 1 ||
            (index !== null && index.scrollWidth > index.clientWidth + 1)
          );
        })
        .map((sheet) => {
          const title = sheet.querySelector('.book-recipe-title, .book-heading, .book-title');
          return `page ${sheet.dataset.page}: ${title?.textContent ?? ''}`;
        }),
    );
    expect(tooLong, 'pages too long for one 7 x 10 inch page').toEqual([]);

    // Each page prints at the trim size: 7 x 10 inches at 96 px an inch.
    const size = await page.locator('.book-sheet').first().boundingBox();
    expect(Math.round(size!.width)).toBe(672);
    expect(Math.round(size!.height)).toBe(960);
  });
});
