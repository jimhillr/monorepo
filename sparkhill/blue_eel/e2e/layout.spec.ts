import { expect, test } from '@playwright/test';

/**
 * The practice page fits the screen at phone, tablet and desktop sizes in
 * both orientations (SPRK-007): the page doesn't scroll, the whole canvas is
 * on screen down to its beard line, and it is tall enough to write in. A
 * phone in landscape puts the card and buttons beside the canvas
 * (index.html, the `practice` classes).
 */

const SCREENS = [
  { name: 'phone portrait', width: 390, height: 844 },
  { name: 'phone landscape', width: 844, height: 390 },
  { name: 'tablet portrait', width: 820, height: 1180 },
  { name: 'tablet landscape', width: 1180, height: 820 },
  { name: 'desktop', width: 1280, height: 800 },
];

/** Shortest canvas a learner can still write in comfortably, in CSS px. */
const MIN_CANVAS_HEIGHT = 250;

for (const screen of SCREENS) {
  test(`the practice page fits a ${screen.name} screen @req:SPRK-007 @eval:practice-fits-the-screen`, async ({ page }) => {
    await page.setViewportSize({ width: screen.width, height: screen.height });
    await page.goto('/letter?practice=b');
    await page.getByRole('button', { name: 'Start' }).click();
    await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();

    const fit = await page.evaluate(() => {
      const canvas = document.getElementById('eel-canvas')!.getBoundingClientRect();
      const doc = document.scrollingElement!;
      return {
        scrolls: doc.scrollHeight > window.innerHeight || doc.scrollWidth > window.innerWidth,
        top: canvas.top,
        bottom: canvas.bottom,
        right: canvas.right,
        height: canvas.height,
      };
    });
    expect(fit.scrolls, 'the page scrolls').toBe(false);
    expect(fit.top).toBeGreaterThanOrEqual(0);
    expect(fit.bottom).toBeLessThanOrEqual(screen.height);
    expect(fit.right).toBeLessThanOrEqual(screen.width);
    expect(fit.height).toBeGreaterThanOrEqual(MIN_CANVAS_HEIGHT);
  });
}
