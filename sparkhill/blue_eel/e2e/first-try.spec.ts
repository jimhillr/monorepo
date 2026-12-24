import { expect, test, type Page } from './csp';
import { saveSettings } from './settings-panel';
import { Fingers, PEN, traceByTouch } from './touch';

/**
 * The first try shows what to do (SPRK-001): the line under the letter says
 * how to begin, Done has its word beside the check mark, and once the
 * learner has drawn and lifted, Done stands out with a ring, so a child who
 * can't read yet sees where to press. None of it moves or resizes the
 * canvas, which would drop the ink. On a phone and a tablet, in both looks.
 */

test.use({ hasTouch: true });

const SCREENS = [
  { name: 'phone', width: 360, height: 740 },
  { name: 'phone in landscape', width: 844, height: 390 },
  { name: 'tablet', width: 820, height: 1180 },
];
const HOW_TO_BEGIN = 'Trace from the green dot, then press Done.';

const done = (page: Page) => page.getByRole('button', { name: 'Done' });
const ring = (page: Page) => done(page).evaluate((el) => getComputedStyle(el).boxShadow.split('px').length > 5);
const swells = (page: Page) => done(page).evaluate((el) => getComputedStyle(el).animationName.includes('swell'));
const canvasBox = (page: Page) => page.locator('#eel-canvas').boundingBox();

for (const look of ['classic', 'design-system']) {
  for (const screen of SCREENS) {
    test(`the first try shows what to do on a ${screen.name}, ${look} look @req:SPRK-001 @eval:first-try-shows-what-to-do`, async ({ page }, testInfo) => {
      test.skip(testInfo.project.name !== 'chromium', 'the device is set here');
      await page.setViewportSize({ width: screen.width, height: screen.height });
      await page.goto('/letter?practice=b,c');
      if (look !== 'classic') {
        await saveSettings(page, { look });
        await page.goto('/letter?practice=b,c');
        await expect(page.locator('html[data-blueeel-look]')).toHaveCount(1);
      }
      const fingers = await Fingers.on(page);
      await page.getByRole('button', { name: 'Start' }).tap();
      await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
      const watching = await canvasBox(page);

      // Before drawing: what to do, and Done with its word, not standing out.
      await traceByTouch(page, fingers, {
        done: false,
        ready: async () => {
          await expect(page.getByText(HOW_TO_BEGIN)).toBeVisible();
          await expect(done(page).getByText('Done')).toBeVisible();
          expect(await swells(page)).toBe(false);
          expect(await canvasBox(page), 'the canvas moved as drawing began').toEqual(watching);
        },
        // Not while the finger is down.
        between: async () => expect(await swells(page)).toBe(false),
      });

      // Drawn and lifted: Done stands out, and the ink is still there.
      expect(await swells(page)).toBe(true);
      await expect.poll(() => ring(page)).toBe(true);
      expect(await canvasBox(page), 'the canvas moved').toEqual(watching);
      expect(await page.evaluate(() => (window as any).eelCanvas.recordedPath().length)).toBeGreaterThan(2);
      await done(page).tap();
      await expect(page.getByText('Great job!')).toBeVisible();

      // The next letter only says Begin!, and its Done waits for ink again.
      await page.getByRole('button', { name: "I'm Ready to Try" }).tap();
      await expect(page.getByText('Begin!')).toBeVisible();
      await expect(page.getByText(HOW_TO_BEGIN)).toHaveCount(0);
      expect(await swells(page)).toBe(false);
    });
  }
}

test('Done stands out only for ink, and stops when the letter starts again @req:SPRK-001 @eval:first-try-shows-what-to-do', async ({ page }) => {
  await page.goto('/letter?practice=b');
  const fingers = await Fingers.on(page);
  await page.getByRole('button', { name: 'Start' }).tap();
  await page.getByRole('button', { name: "I'm Ready to Try" }).tap();
  const box = await canvasBox(page);
  if (!box) throw new Error('the canvas is not on the page');
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];

  // A palm draws nothing, so Done stays as it is.
  await fingers.press(2, x, y, 60);
  await fingers.lift(2);
  expect(await swells(page)).toBe(false);

  const draw = async () => {
    await fingers.press(PEN, x, y);
    await fingers.move(PEN, x + 40, y + 20);
    await fingers.lift(PEN);
  };
  await draw();
  expect(await swells(page)).toBe(true);
  // Hide dots clears the canvas, and a miss starts the letter again.
  await page.getByRole('button', { name: 'Hide dots' }).tap();
  await expect(page.getByText('Write it, then press Done.')).toBeVisible();
  expect(await swells(page)).toBe(false);
  await draw();
  await done(page).tap();
  await expect(page.getByText('Try again!')).toBeVisible();
  expect(await swells(page)).toBe(false);
});

test('with less motion asked for, Done gets its ring and does not swell @req:SPRK-001 @eval:first-try-shows-what-to-do', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/letter?practice=b');
  await page.getByRole('button', { name: 'Start' }).tap();
  await traceByTouch(page, await Fingers.on(page), { done: false });
  await expect.poll(() => ring(page)).toBe(true);
  expect(await swells(page)).toBe(false);
});
