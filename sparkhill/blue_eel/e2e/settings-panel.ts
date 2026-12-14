import { expect, type Page } from '@playwright/test';

/** What to type or pick in the settings panel; anything left out is kept. */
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
 * Opens the settings panel behind the top-right button, fills in `choice`
 * and saves it (src/components/settings_panel.rs).
 */
export async function saveSettings(page: Page, choice: SettingsChoice): Promise<void> {
  await page.getByRole('button', { name: 'Settings' }).click();
  const panel = page.getByRole('dialog', { name: 'Settings' });
  await expect(panel).toBeVisible();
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
