import { expect, test } from './csp';
import { doubleTheText, spills } from './text-size';

/**
 * Blue Eel for someone who sets larger text in their browser (WCAG 1.4.4):
 * with it doubled, the header keeps its words inside and no page scrolls
 * sideways. The 2026-12-24 live UX audit found the Guest chip spilling out
 * and the account table widening its page. A learner's header is in
 * learner-session.spec.ts.
 */

for (const screen of [
  { name: 'phone', width: 390, height: 844 },
  { name: 'tablet', width: 820, height: 1180 },
]) {
  test(`the header and the pages hold doubled text on a ${screen.name} @req:SPRK-007`, async ({ page }) => {
    await page.setViewportSize({ width: screen.width, height: screen.height });
    await doubleTheText(page);
    for (const path of ['/', '/grown-ups', '/letter']) {
      await page.goto(path);
      const chip = page.getByRole('button', { name: 'This device Guest' });
      await expect(chip, 'the chip keeps its name').toBeVisible();
      expect(await page.evaluate(() => parseFloat(getComputedStyle(document.documentElement).fontSize))).toBe(32);
      expect(await spills(page, ['.menu-button', '.brand', '.actor-chip', '.actor-circle']), path).toEqual([]);
    }
  });
}

test('the practice page still fits the screen with doubled text @req:SPRK-007', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await doubleTheText(page);
  await page.goto('/letter');
  await expect(page.locator('#main .practice')).toBeVisible();
  const [bottom, height] = await page.evaluate(() => [document.querySelector('#main .practice')!.getBoundingClientRect().bottom, window.innerHeight]);
  expect(bottom).toBeLessThanOrEqual(height);
});

test('the account table scrolls in its own box, by keyboard too @req:SPRK-007', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await doubleTheText(page);
  await page.goto('/grown-ups');
  const box = page.getByRole('region', { name: 'With and without an account' });
  await box.focus();
  await expect(box).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect.poll(() => box.evaluate((el) => el.scrollLeft)).toBeGreaterThan(0);
});
