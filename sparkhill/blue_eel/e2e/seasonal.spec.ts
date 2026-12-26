import { expect, test, type Page } from './csp';
import { signInAsExpert } from './expert';

/**
 * The seasonal touch in the header (src/seasonal.rs, design_system decision
 * 0006): on only for someone with the seasonal_touches flag, it follows the
 * device's date, comes to rest, and stays away from practice.
 */

const touch = (page: Page) => page.locator('#main header.app-header > .ds-seasonal');

/** Opens Blue Eel on `date` as the admin, with the flag on. */
async function open(page: Page, date: string): Promise<void> {
  await page.clock.setFixedTime(new Date(date));
  await page.goto('/');
  await expect(page.locator('.actor-chip')).toBeVisible();
  await expect(touch(page)).toHaveCount(0);
  await signInAsExpert(page, { admin: true, seasonal: true });
  await expect(touch(page)).toHaveCount(1);
}

for (const [date, occasion] of [
  ['2026-12-24T12:00:00', 'winter'],
  ['2027-10-31T12:00:00', 'halloween'],
]) {
  test(`on ${date.slice(0, 10)} the header shows ${occasion}, then holds still`, async ({ page }) => {
    await open(page, date);
    await expect(touch(page)).toHaveClass(`ds-seasonal ds-seasonal-${occasion}`);
    await expect(touch(page)).toHaveAttribute('aria-hidden', 'true');
    // It takes no room, and every piece lands inside the header.
    expect((await page.locator('#main header.app-header').boundingBox())!.height).toBeCloseTo(56, 0);
    const moving = () => touch(page).evaluate((e) => e.getAnimations({ subtree: true }).filter((a) => a.playState !== 'finished').length);
    await expect.poll(moving, { timeout: 7000 }).toBe(0);
    const inside = await touch(page).evaluate((e) => {
      const header = e.parentElement!.getBoundingClientRect();
      return [...e.children].every((c) => {
        const box = c.getBoundingClientRect();
        return box.top >= header.top && box.bottom <= header.bottom;
      });
    });
    expect(inside).toBe(true);
  });
}

test('with less motion asked for, it is at rest from the start', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await open(page, '2026-12-24T12:00:00');
  expect(await touch(page).evaluate((e) => e.getAnimations({ subtree: true }).length)).toBe(0);
});

test('it never shows on a practice page', async ({ page }) => {
  await open(page, '2026-12-24T12:00:00');
  await page.evaluate(() => {
    history.pushState(null, '', '/letter');
    dispatchEvent(new PopStateEvent('popstate'));
  });
  await expect(page.locator('#eel-canvas')).toBeVisible();
  await expect(touch(page)).toHaveCount(0);
});
