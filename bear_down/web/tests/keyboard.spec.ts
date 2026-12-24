import { test, expect, type Page } from './app';

/** Before the week's kickoffs, so every pick is in the open list. */
const NOW = new Date('2026-11-24T12:00:00-05:00');

/**
 * Getting around by keyboard: Skip to content is the first stop (WCAG
 * 2.4.1), and the sticky masthead never covers the control you are on
 * (WCAG 2.4.11), which axe can't see.
 */
async function open(page: Page, width: number, height: number): Promise<void> {
  await page.setViewportSize({ width, height });
  await page.clock.setFixedTime(NOW);
  // The no that app.ts saved, answered by that clock: a later one doesn't
  // count, and the banner would take most of a short screen.
  await page.addInitScript((at) => {
    const saved = localStorage.getItem('jimhillr.consent.v1');
    if (saved) localStorage.setItem('jimhillr.consent.v1', JSON.stringify({ ...JSON.parse(saved), at }));
  }, NOW.getTime());
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.goto('/?arm=a');
  await expect(page.locator('li.game').first()).toBeVisible();
}

test('Skip to content is the first stop for Tab and jumps past the menu', async ({ page }) => {
  await open(page, 390, 844);
  const skip = page.getByRole('link', { name: 'Skip to content' });
  await expect(skip).not.toBeInViewport();
  await page.keyboard.press('Tab');
  await expect(skip).toBeFocused();
  await expect(skip).toBeInViewport({ ratio: 1 });
  await page.keyboard.press('Enter');
  await expect(page.locator('main#content')).toBeFocused();
  await expect(skip).not.toBeInViewport();
  // The address stays as it was, and the next Tab is in the page.
  expect(new URL(page.url()).hash).toBe('');
  await page.keyboard.press('Tab');
  expect(await page.evaluate(() => !!document.activeElement?.closest('main'))).toBe(true);
});

test.describe('on a first visit', () => {
  test.use({ freshVisit: true });
  test('Skip to content comes before the consent banner too', async ({ page }) => {
    await open(page, 390, 844);
    await expect(page.locator('.ds-consent')).toBeVisible();
    await page.keyboard.press('Tab');
    await expect(page.getByRole('link', { name: 'Skip to content' })).toBeFocused();
  });
});

for (const [name, width, height] of [
  ['a phone', 390, 844],
  ['a phone on its side', 844, 390],
  ['a tablet at 200% zoom', 410, 590],
] as const) {
  test(`going back up the page, the masthead hides no control on ${name}`, async ({ page }) => {
    await open(page, width, height);
    await page.locator('main a, main button, main summary').last().focus();
    const hidden: string[] = [];
    let stops = 0;
    for (; stops < 60; stops++) {
      const at = await page.evaluate(() => {
        const on = document.activeElement;
        const bar = document.querySelector('.ds-masthead');
        if (!on || !bar || !on.closest('main')) return null;
        return {
          words: on.textContent ?? '',
          covered: bar.getBoundingClientRect().bottom - on.getBoundingClientRect().top,
        };
      });
      if (!at) break;
      if (at.covered > 0) hidden.push(`${at.words}: ${at.covered}px`);
      await page.keyboard.press('Shift+Tab');
    }
    expect(stops, 'the walk reached the masthead, through every pick').toBeGreaterThan(8);
    expect(stops).toBeLessThan(60);
    expect(hidden).toEqual([]);
  });
}

test('the room kept for the masthead holds at every width and text size', async ({ page }) => {
  await open(page, 390, 844);
  const short: string[] = [];
  for (const contrast of ['no-preference', 'more'] as const) {
    await page.emulateMedia({ contrast });
    for (const text of ['100%', '200%']) {
      await page.evaluate((size) => (document.documentElement.style.fontSize = size), text);
      for (const width of [320, 390, 699, 700, 844, 1024, 1099, 1100, 1366]) {
        await page.setViewportSize({ width, height: 844 });
        // The app measures the bar just after it changes.
        const kept = await page
          .waitForFunction(() => {
            const bar = document.querySelector('.ds-masthead')?.getBoundingClientRect().height ?? Infinity;
            const room = parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop);
            return room >= bar + 4 && room <= bar + 12;
          }, null, { timeout: 2_000 })
          .then(() => true, () => false);
        if (!kept) short.push(`${width}px, ${text}, contrast ${contrast}`);
      }
    }
  }
  expect(short).toEqual([]);
});

test('a static page starts with Skip to content too', { tag: '@smoke' }, async ({ page }) => {
  test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
  await page.goto('/stats/CHI');
  await page.keyboard.press('Tab');
  await expect(page.getByRole('link', { name: 'Skip to content' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('main#content')).toBeFocused();
});
