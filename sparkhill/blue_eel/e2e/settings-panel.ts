import { expect, type Locator, type Page } from '@playwright/test';

/** What to type or pick on the Practice settings page; anything left out is kept. */
export type SettingsChoice = {
  student?: string;
  sequence?: string;
  technique?: string;
  /** The tracing-check mode, under "For domain experts". */
  check?: string;
  /** The live-feedback mode, `on` or `off`. */
  live?: string;
  /** The font mode, `system` or `letters`. */
  font?: string;
  /** The letters mode, the lettering version `v0`, `v1` or `v2`. */
  letters?: string;
  /** The aligned mode, `on` or `off`. */
  aligned?: string;
  /** The practice-screen mode, `canvas` or `bevy`. */
  screen?: string;
};

/**
 * Shows the left bar: opens the drawer on a narrow screen, where the menu
 * button shows; a wide screen shows it as a rail already. Waits for the
 * app to draw first, so the button's visibility means something.
 */
export async function openLeftBar(page: Page): Promise<void> {
  await expect(page.locator('.actor-chip')).toBeVisible();
  const menu = page.getByRole('button', { name: 'Menu' });
  if (await menu.isVisible()) await menu.click();
  await expect(page.getByRole('navigation', { name: 'Views' })).toBeVisible();
}

/**
 * Goes to a view in the left bar (sparkhill decision 0007): the rail on a
 * wide screen, the drawer behind the menu button on a narrow one.
 */
export async function goToView(page: Page, name: string | RegExp): Promise<void> {
  await openLeftBar(page);
  await page.getByRole('navigation', { name: 'Views' }).getByRole('link', { name }).click();
}

/** The Practice settings page (src/pages/practice_settings.rs). */
export function settingsPage(page: Page): Locator {
  return page.getByRole('region', { name: 'Practice settings' });
}

/** Opens Practice settings from the left bar and waits for its form. */
export async function openSettings(page: Page): Promise<Locator> {
  await goToView(page, /Practice settings/);
  const panel = settingsPage(page);
  await expect(panel.getByLabel('Student')).toBeVisible();
  return panel;
}

/**
 * Opens Practice settings, fills in `choice` and saves it, which goes back
 * to the practice page (src/components/settings_form.rs).
 */
export async function saveSettings(page: Page, choice: SettingsChoice): Promise<void> {
  const panel = await openSettings(page);
  if (choice.student !== undefined) await panel.getByLabel('Student').fill(choice.student);
  if (choice.sequence !== undefined) await panel.getByLabel('Sequence').fill(choice.sequence);
  if (choice.technique !== undefined) await panel.getByLabel('Technique').selectOption(choice.technique);
  if (choice.check !== undefined) await panel.getByLabel('Check').selectOption(choice.check);
  if (choice.live !== undefined) await panel.getByLabel('While drawing').selectOption(choice.live);
  if (choice.font !== undefined) await panel.getByLabel('Font').selectOption(choice.font);
  // By name: other modes' descriptions say "letters" too.
  if (choice.letters !== undefined) await panel.locator('select[name="letters"]').selectOption(choice.letters);
  if (choice.aligned !== undefined) await panel.locator('select[name="aligned"]').selectOption(choice.aligned);
  if (choice.screen !== undefined) await panel.locator('select[name="practice-screen"]').selectOption(choice.screen);
  await panel.getByRole('button', { name: 'Save' }).click();
  await expect(panel).toBeHidden();
}
