import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { saveSettings } from './settings-panel';
import { trace } from './trace';

/**
 * The letters mode (src/modes.rs): a domain expert picks the traced, rigid or
 * ideal letter set, and every place they give feedback names its lettering
 * version (Jim, 2026-12-06: "Every change to curves or lettering should
 * have a lettering version on it").
 */

/** The panel's lettering version line. */
const version = (page: Page) =>
  page.getByRole('group', { name: 'For domain experts' }).locator('.lettering-version');

test('Settings names the lettering version of the chosen letters', async ({ page }) => {
  await page.goto('/letter');
  await page.getByRole('button', { name: 'Settings' }).click();
  const letters = page.getByRole('dialog', { name: 'Settings' }).locator('select[name="letters"]');
  await expect(letters).toHaveValue('traced');
  await expect(version(page)).toContainText('Lettering version traced 1.');
  await letters.selectOption('rigid');
  await expect(version(page)).toContainText('Lettering version rigid 1.');
  await letters.selectOption('ideal');
  await expect(version(page)).toContainText('Lettering version ideal 1.');
});

test('the rigid letters are demonstrated, judged by and saved with their version', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Expert', sequence: 'o', check: 'compare', letters: 'rigid' });
  await page.getByRole('button', { name: 'Start' }).click();
  const both = page.getByRole('region', { name: 'Both checks' });
  await expect(both).toContainText('Lettering version rigid 1.');
  await trace(page, { backwards: true });
  await expect(both).toContainText('curves: missed: stroke 1 is drawn backwards');
  const [download] = await Promise.all([
    page.waitForEvent('download'),
    both.getByRole('button', { name: 'Save this tracing' }).click(),
  ]);
  const saved = JSON.parse(readFileSync(await download.path(), 'utf8'));
  expect(saved.lettering).toMatch(/^rigid 1\.\d+$/);
});

test('with the font on, the rigid letters use their own font', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Expert', font: 'letters', letters: 'rigid' });
  const family = () =>
    page.evaluate(() => {
      const title = document.querySelector('header a');
      return title ? getComputedStyle(title).fontFamily : '';
    });
  await expect.poll(family).toContain('Blue Eel Letters Rigid');
  await page.evaluate(() => document.fonts.ready);
  expect(await page.evaluate(() => document.fonts.check("16px 'Blue Eel Letters Rigid'"))).toBe(true);
});

test('aligned letters are demonstrated aligned and name it in their version', async ({ page }) => {
  await page.goto('/letter');
  await page.getByRole('button', { name: 'Settings' }).click();
  const aligned = page.getByRole('dialog', { name: 'Settings' }).locator('select[name="aligned"]');
  await expect(aligned).toHaveValue('off');
  await aligned.selectOption('on');
  await expect(version(page)).toContainText(/Lettering version traced 1\.\d+ aligned/);
  await page.keyboard.press('Escape');

  // The t's top reaches the top line once aligned.
  const top = async () => {
    await page.getByRole('button', { name: 'Start' }).click();
    const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as { y: number }[]);
    return Math.min(...path.map((p) => p.y));
  };
  await saveSettings(page, { student: 'Expert', sequence: 't' });
  const before = await top();
  await saveSettings(page, { aligned: 'on' });
  expect(await top()).toBeLessThan(before);

  await saveSettings(page, { check: 'compare' });
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('region', { name: 'Both checks' })).toContainText(/Lettering version traced 1\.\d+ aligned/);
});

test('aligned letters are demonstrated aligned and name it in their version', async ({ page }) => {
  await page.goto('/letter');
  await page.getByRole('button', { name: 'Settings' }).click();
  const aligned = page.getByRole('dialog', { name: 'Settings' }).locator('select[name="aligned"]');
  await expect(aligned).toHaveValue('off');
  await aligned.selectOption('on');
  await expect(version(page)).toContainText(/Lettering version traced 1\.\d+ aligned/);
  await page.keyboard.press('Escape');

  // The t's top reaches the top line once aligned.
  const top = async () => {
    await page.getByRole('button', { name: 'Start' }).click();
    const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as { y: number }[]);
    return Math.min(...path.map((p) => p.y));
  };
  await saveSettings(page, { student: 'Expert', sequence: 't' });
  const before = await top();
  await saveSettings(page, { aligned: 'on' });
  expect(await top()).toBeLessThan(before);

  await saveSettings(page, { check: 'compare' });
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('region', { name: 'Both checks' })).toContainText(/Lettering version traced 1\.\d+ aligned/);
});
