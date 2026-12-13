import { expect, test, type Page } from '@playwright/test';
import { saveSettings } from './settings-panel';

/**
 * The left practice menu and the settings panel, as on the live app
 * (src/main.rs, src/components/settings_panel.rs, src/settings.rs).
 */

type Point = { x: number; y: number; type?: string };

/** Starts the level and waits until the learner can try. */
async function start(page: Page): Promise<void> {
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
}

/** Traces the expression on show along its demonstration and presses ✓. */
async function traceRight(page: Page): Promise<void> {
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  for (const p of path) {
    await page.mouse.move(box.x + p.x, box.y + p.y);
    if (p.type === 'start') await page.mouse.down();
    if (p.type === 'end') await page.mouse.up();
  }
  await page.getByRole('button', { name: 'Done' }).click();
}

test('the menu opens Letter Practice and Word Practice @smoke @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Menu' }).click();
  const menu = page.getByRole('navigation', { name: 'Practice' });
  await expect(menu.getByRole('link', { name: /Capital Practice/ })).toBeVisible();
  await menu.getByRole('link', { name: /Word Practice/ }).click();
  await expect(page).toHaveURL(/\/word$/);
  await expect(menu).toBeHidden();
  await start(page);
  await expect(page.locator('main b')).toHaveText('hi');

  await page.getByRole('button', { name: 'Menu' }).click();
  await menu.getByRole('link', { name: /Letter Practice/ }).click();
  await expect(page).toHaveURL(/\/letter$/);
  await start(page);
  await expect(page.locator('main b')).toHaveText('b');
});

test('the settings panel has Student, Sequence and Technique, and no upload switch @smoke @req:SPRK-010 @req:SPRK-006 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Settings' }).click();
  const panel = page.getByRole('dialog', { name: 'Settings' });
  await expect(panel.getByLabel('Student')).toBeVisible();
  await expect(panel.getByLabel('Sequence')).toBeVisible();
  await expect(panel.getByLabel('Technique')).toHaveValue('Tracing');
  await expect(panel.getByText(/upload/i)).toHaveCount(0);
  // The only checkbox is the grown-up's agreement to share with an expert
  // (sparkhill decision 0005), unticked, and Share waits for it.
  const share = panel.getByRole('region', { name: 'Share with an expert' });
  await expect(panel.getByRole('checkbox')).toHaveCount(1);
  await expect(share.getByRole('checkbox')).not.toBeChecked();
  await expect(share.getByRole('button', { name: 'Share' })).toBeDisabled();
  await page.keyboard.press('Escape');
  await expect(panel).toBeHidden();
});

test('a sequence practices only its letters, and its words on the word level @smoke @req:SPRK-008 @eval:sequence-in-the-browser', async ({ page }) => {
  await page.goto('/');
  await saveSettings(page, { sequence: 'd, f, fun' });
  await page.getByRole('link', { name: 'Begin' }).click();
  await start(page);
  await expect(page.locator('main b')).toHaveText('d');
  await traceRight(page);
  await expect(page.locator('main b')).toHaveText('f');

  await page.goto('/word');
  await start(page);
  await expect(page.locator('main b')).toHaveText('fun');

  // The capital level isn't in the sequence, so it has its own groups.
  await page.goto('/capital');
  await start(page);
  await expect(page.locator('main b')).toHaveText('L');
});

test('saving the settings during practice starts the level again with them @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.goto('/letter');
  await start(page);
  await expect(page.locator('main b')).toHaveText('b');

  await saveSettings(page, { sequence: 'g' });
  await expect(page.getByText('Welcome!')).toBeVisible();
  await start(page);
  await expect(page.locator('main b')).toHaveText('g');

  // Clearing the sequence brings the whole level back, where it was left.
  await saveSettings(page, { sequence: '' });
  await start(page);
  await expect(page.locator('main b')).toHaveText('b');
});

test('a sequence keeps its own progress, apart from the whole level @req:SPRK-005 @req:SPRK-008 @eval:reload-carries-on', async ({ page }) => {
  await page.goto('/');
  await saveSettings(page, { student: 'Ada', sequence: 'd, f' });
  await page.goto('/letter');
  await start(page);
  await traceRight(page);
  await expect(page.locator('main b')).toHaveText('f');

  await saveSettings(page, { sequence: '' });
  await start(page);
  await expect(page.locator('main b')).toHaveText('b');

  await saveSettings(page, { sequence: 'd, f' });
  await start(page);
  await expect(page.locator('main b')).toHaveText('f');
});

test('Escape or a tap outside closes the menu and the settings panel, and focus goes back to its button @smoke @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.goto('/');
  const drawers = [
    { button: page.getByRole('button', { name: 'Menu' }), drawer: page.getByRole('navigation', { name: 'Practice' }) },
    { button: page.getByRole('button', { name: 'Settings' }), drawer: page.getByRole('dialog', { name: 'Settings' }) },
  ];
  for (const { button, drawer } of drawers) {
    await button.click();
    await expect(drawer).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(drawer).toBeHidden();
    await expect(button).toBeFocused();

    await button.click();
    await expect(drawer).toBeVisible();
    // Tap the backdrop on the side away from the drawer: the menu opens on
    // the left, the settings panel on the right.
    const box = await drawer.boundingBox();
    const viewport = page.viewportSize();
    if (!box || !viewport) throw new Error('no drawer or viewport size');
    const onTheLeft = box.x + box.width / 2 < viewport.width / 2;
    const x = onTheLeft ? viewport.width - 10 : 10;
    await page.mouse.click(x, viewport.height / 2);
    await expect(drawer).toBeHidden();
    await expect(button).toBeFocused();
  }
});

test('Tab stays inside the open menu or settings panel, and Escape still closes it @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.goto('/');
  const drawers = [
    { button: page.getByRole('button', { name: 'Menu' }), drawer: page.getByRole('dialog', { name: 'Menu' }) },
    { button: page.getByRole('button', { name: 'Settings' }), drawer: page.getByRole('dialog', { name: 'Settings' }) },
  ];
  for (const { button, drawer } of drawers) {
    await button.click();
    await expect(drawer).toBeVisible();
    await expect(drawer).toHaveAttribute('aria-modal', 'true');
    for (const key of ['Tab', 'Tab', 'Tab', 'Tab', 'Tab', 'Tab', 'Tab', 'Shift+Tab', 'Shift+Tab', 'Shift+Tab']) {
      await page.keyboard.press(key);
      const inside = await drawer.evaluate((d) => d.contains(document.activeElement) && d !== document.activeElement);
      expect(inside, `focus left the drawer after ${key}`).toBe(true);
    }
    await page.keyboard.press('Escape');
    await expect(drawer).toBeHidden();
    await expect(button).toBeFocused();
  }
});
