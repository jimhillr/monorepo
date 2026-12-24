import { expect, test, type Page } from './csp';
import { goToView, openSettings, saveSettings, settingsPage } from './settings-panel';

/**
 * The left bar and the Practice settings page (sparkhill decision 0007;
 * src/components/left_bar.rs, src/components/settings_form.rs,
 * src/settings.rs).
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

test('the left bar opens Letter Practice and Word Practice, and names who is using Blue Eel @smoke @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.goto('/');
  // Nobody signed in: the header's chip says so (decision 0007 item 1).
  await expect(page.getByRole('button', { name: /This device\s*Guest/ })).toBeVisible();
  await goToView(page, /Word Practice/);
  await expect(page).toHaveURL(/\/word$/);
  await start(page);
  await expect(page.locator('main b')).toHaveText('hi');

  await goToView(page, /Letter Practice/);
  await expect(page).toHaveURL(/\/letter$/);
  // The left bar marks where you are (in the rail, or the drawer once open).
  await expect(page.locator('a.menu-item[href="/letter"][aria-current="page"]')).not.toHaveCount(0);
  await start(page);
  await expect(page.locator('main b')).toHaveText('b');
});

test('a wide screen shows the left bar as a rail and no menu button @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/letter');
  await expect(page.getByRole('button', { name: 'Menu' })).toBeHidden();
  await expect(page.getByRole('navigation', { name: 'Views' }).getByRole('link', { name: /Practice settings/ })).toBeVisible();
  await page.setViewportSize({ width: 600, height: 800 });
  await expect(page.getByRole('button', { name: 'Menu' })).toBeVisible();
  await expect(page.getByRole('navigation', { name: 'Views' })).toBeHidden();
});

test('Practice settings has Student, Sequence and Technique, and no upload switch @smoke @req:SPRK-010 @req:SPRK-006 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.goto('/');
  const panel = await openSettings(page);
  await expect(page).toHaveURL(/\/settings$/);
  await expect(panel.getByLabel('Student')).toBeVisible();
  await expect(panel.getByLabel('Sequence')).toBeVisible();
  await expect(panel.getByLabel('Technique')).toHaveValue('Tracing');
  await expect(panel.getByText(/upload/i)).toHaveCount(0);
  // No device sharing (decision 0005, retired 2026-12-22): without a
  // guardian's session the panel only says where sharing is.
  const share = panel.getByRole('region', { name: 'Share with an expert' });
  await expect(panel.getByRole('checkbox')).toHaveCount(0);
  await expect(share.getByRole('link', { name: 'Sharing' })).toBeVisible();
  await expect(share.getByRole('textbox')).toHaveCount(0);
});

test('a sequence practices only its letters, and its words on the word level @smoke @req:SPRK-008 @eval:sequence-in-the-browser', async ({ page }) => {
  await page.goto('/');
  await saveSettings(page, { sequence: 'd, f, fun' });
  await page.getByRole('link', { name: 'Try a letter' }).click();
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

test('saving settings opened before the app has started goes back to the practice page @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  // The app never starts on /word, as when a learner is quicker than the
  // wasm: the link they tap loads /settings as a new page.
  await page.route('**/*.wasm', (route) => route.abort());
  await page.goto('/word');
  await page.unroute('**/*.wasm');
  await page.goto('/settings');
  const panel = settingsPage(page);
  await expect(panel.getByLabel('Student')).toBeVisible();
  await panel.getByRole('button', { name: 'Save' }).click();
  await expect(page).toHaveURL(/\/word$/);
  await expect(page.getByText('Welcome!')).toBeVisible();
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

test('Escape or a tap outside closes the menu drawer, and focus goes back to its button @smoke @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  // The drawer is the left bar on a narrow screen (decision 0007 item 2).
  await page.setViewportSize({ width: 600, height: 800 });
  await page.goto('/');
  const drawers = [
    { button: page.getByRole('button', { name: 'Menu' }), drawer: page.getByRole('dialog', { name: 'Menu' }) },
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

test('Tab stays inside the open menu drawer, and Escape still closes it @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.setViewportSize({ width: 600, height: 800 });
  await page.goto('/');
  const drawers = [
    { button: page.getByRole('button', { name: 'Menu' }), drawer: page.getByRole('dialog', { name: 'Menu' }) },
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

test('Forget this learner removes their name and practice from the device and keeps everyone else\'s @req:SPRK-006 @eval:forget-a-learner-in-the-browser', async ({ page }) => {
  await page.goto('/');
  await saveSettings(page, { student: 'Ada' });
  // What practice and setup links keep for three learners (src/forget.rs).
  await page.evaluate(() => {
    for (const who of ['Ada', 'Ada Lovelace', 'Bo']) {
      localStorage.setItem(`blueeel.progress.letter.${who}`, '{}');
      localStorage.setItem(`blueeel.progress.word.${who}#hi`, '{}');
      localStorage.setItem(`blueeel.place.${who}`, '{}');
      localStorage.setItem(`blueeel.mode.tracing-check.${who}`, 'curves');
    }
  });
  const keys = () =>
    page.evaluate(() => Object.keys(localStorage).filter((k) => k.startsWith('blueeel.')).sort());
  const before = await keys();

  const panel = await openSettings(page);
  await expect(panel.getByLabel('Student')).toHaveValue('Ada');
  const forget = panel.getByRole('region', { name: 'Forget this learner' });
  // It asks first, and Keep changes nothing.
  await forget.getByRole('button', { name: 'Forget Ada', exact: true }).click();
  await expect(forget.getByText("Forget Ada on this device? Their practice can't be brought back.")).toBeVisible();
  await forget.getByRole('button', { name: 'Keep Ada' }).click();
  expect(await keys()).toEqual(before);

  await forget.getByRole('button', { name: 'Forget Ada', exact: true }).click();
  await forget.getByRole('button', { name: 'Yes, forget Ada' }).click();
  await expect(panel.getByText('Ada was forgotten on this device.')).toBeVisible();
  await expect(panel.getByLabel('Student')).toHaveValue('');

  const after = await keys();
  expect(after.filter((k) => k.endsWith('.Ada') || k.includes('.Ada#'))).toEqual([]);
  expect(after).not.toContain('blueeel.learner');
  for (const who of ['Ada Lovelace', 'Bo']) {
    expect(after).toEqual(
      expect.arrayContaining([
        `blueeel.progress.letter.${who}`,
        `blueeel.progress.word.${who}#hi`,
        `blueeel.place.${who}`,
        `blueeel.mode.tracing-check.${who}`,
      ]),
    );
  }
  // The device's own settings stay.
  expect(after).toContain('blueeel.technique');
});
