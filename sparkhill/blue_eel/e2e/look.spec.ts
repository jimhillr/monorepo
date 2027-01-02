import { expect, test, type Page } from './csp';
import { expectContrast } from './in-the-look';
import { openSetupLink, saveSettings } from './settings-panel';

/**
 * The look mode (src/look.rs): a domain expert can switch Blue Eel's pages
 * to the jimhillr design system, in Blue Eel's own teal theme, to try it
 * before it becomes the default. Without it nothing of the design system
 * is added and look.css is never fetched.
 */

/** The look attributes on <html> and the header's background color. */
const look = (page: Page) =>
  page.evaluate(() => {
    const header = document.querySelector('header');
    return {
      theme: document.documentElement.getAttribute('data-theme'),
      look: document.documentElement.getAttribute('data-blueeel-look'),
      added: document.querySelectorAll('head [data-blueeel-look]').length,
      header: header ? getComputedStyle(header).backgroundColor : '',
    };
  });

/** Sets a look for the student, with an expert's setup link (the Practice lab's modes). */
async function pickLook(page: Page, choice: string, student = 'Expert'): Promise<void> {
  await saveSettings(page, { student, look: choice });
}

test('the classic look stays unless an expert picks the design system', async ({ page }) => {
  const fetched: string[] = [];
  page.on('request', r => { if (r.url().endsWith('look.css')) fetched.push(r.url()); });
  await page.goto('/letter');
  await expect(page.getByRole('button', { name: 'Start' })).toBeVisible();
  await expect.poll(async () => (await look(page)).header).not.toBe('');
  const classic = await look(page);
  expect(classic.theme).toBeNull();
  expect(classic.look).toBeNull();
  expect(classic.added).toBe(0);
  // The live app's teal header, #178CA4.
  expect(classic.header).toBe('rgb(23, 140, 164)');
  expect(fetched).toEqual([]);
});

test('the design system look applies, stays for the student and switches back', async ({ page }) => {
  await page.goto('/letter');
  await pickLook(page, 'design-system');
  await expect.poll(async () => (await look(page)).look).toBe('design-system');
  const on = await look(page);
  expect(on.theme).toBe('blueeel');
  // The theme's hero color, #11768c, from design/theme.toml.
  await expect.poll(async () => (await look(page)).header).toBe('rgb(17, 118, 140)');

  // Kept for the student, so it is back after a reload.
  await page.goto('/');
  await expect.poll(async () => (await look(page)).theme).toBe('blueeel');

  await pickLook(page, 'classic');
  await expect.poll(async () => (await look(page)).added).toBe(0);
  const off = await look(page);
  expect(off.theme).toBeNull();
  expect(off.header).toBe('rgb(23, 140, 164)');
});

/** The canvas's paper and the color of its top guide line at its left end, clear of the letter. */
const canvasColors = (page: Page) =>
  page.evaluate(() => {
    const canvas = document.querySelector('canvas.practice-canvas') as HTMLCanvasElement | null;
    if (!canvas) return { paper: '', line: '' };
    const ctx = canvas.getContext('2d');
    const dpr = canvas.width / canvas.clientWidth;
    const y = Math.round(canvas.clientHeight * (5 / 85) * dpr);
    const px = ctx ? ctx.getImageData(Math.round(4 * dpr), y, 1, 1).data : [0, 0, 0];
    return { paper: canvas.style.background, line: `rgb(${px[0]}, ${px[1]}, ${px[2]})` };
  });

test('the design system look follows dark mode, canvas included', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'dark' });
  await page.goto('/letter');
  // The canvas is painted from Start on.
  await page.getByRole('button', { name: 'Start' }).click();
  // The classic look stays light, whatever the device.
  await expect.poll(async () => (await canvasColors(page)).paper).toBe('rgb(249, 247, 240)');

  await pickLook(page, 'design-system');
  await expect.poll(async () => (await look(page)).look).toBe('design-system');
  // The dark theme's surface, #16212c, and text, #e8f1f7, for the guide lines.
  await expect.poll(async () => (await canvasColors(page)).paper).toBe('rgb(22, 33, 44)');
  await expect.poll(async () => (await canvasColors(page)).line).toBe('rgb(232, 241, 247)');

  // Back to light when the device is.
  await page.emulateMedia({ colorScheme: 'light' });
  await expect.poll(async () => (await canvasColors(page)).paper).toBe('rgb(249, 247, 240)');
  await expect.poll(async () => (await canvasColors(page)).line).toBe('rgb(7, 42, 64)');
});

/** The home page's letter: its paper, its top guide line and its strokes. */
const letterColors = (page: Page) =>
  page.evaluate(() => {
    const picture = document.querySelector('.guide-lines');
    const line = picture?.querySelector('line');
    const letter = picture?.querySelector('.guide-letter');
    if (!picture || !line || !letter) return [];
    return [getComputedStyle(picture).backgroundColor, getComputedStyle(line).stroke, getComputedStyle(letter).stroke];
  });

test('the home page draws its letter in the colors of the practice canvas, dark mode included', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'dark' });
  await page.goto('/');
  // The classic look: the canvas's paper, guide lines and demonstration.
  await expect.poll(() => letterColors(page)).toEqual(['rgb(249, 247, 240)', 'rgb(7, 42, 64)', 'rgb(24, 183, 190)']);

  await page.goto('/letter');
  await pickLook(page, 'design-system');
  await page.goto('/');
  // The dark theme's surface, #16212c, text, #e8f1f7, and info, #539ac9.
  await expect.poll(() => letterColors(page)).toEqual(['rgb(22, 33, 44)', 'rgb(232, 241, 247)', 'rgb(83, 154, 201)']);
});

for (const colorScheme of ['dark', 'light'] as const) {
  test(`the design system look reads in ${colorScheme} mode on every page anyone can open @req:SPRK-007 @eval:look-reads-in-both-schemes`, async ({ page }) => {
    test.slow();
    await page.emulateMedia({ colorScheme });
    await page.goto('/letter');
    await openSetupLink(page, 'look=design-system');
    for (const path of [
      '/',
      '/letter',
      '/congratulations',
      '/settings',
      '/grown-ups',
      '/sign-in',
      '/create-account',
      '/welcome',
      '/learners',
      '/session',
      '/sharing',
      '/data',
      '/students',
      '/join',
      '/help',
      '/privacy',
      '/no-such-page',
    ]) {
      await page.goto(path);
      await expect.poll(async () => (await look(page)).look).toBe('design-system');
      await expect(page.getByRole('heading', { level: 1 }).first(), path).toBeAttached();
      await expectContrast(page, path);
    }
    await page.goto('/');
    await page.locator('#main .actor-chip').click();
    await expectContrast(page, "the chip's menu");
  });
}
