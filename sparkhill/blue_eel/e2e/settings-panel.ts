import { expect, type Locator, type Page } from '@playwright/test';

/**
 * What to type or pick on the Practice settings page, and the experts'
 * modes, which a learner gets from an expert's setup link (sparkhill
 * decisions 0004 and 0007 item 3); anything left out is kept.
 */
export type SettingsChoice = {
  student?: string;
  sequence?: string;
  technique?: string;
  /** The tracing-check mode. */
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
  /** The look mode, `classic` or `design-system`. */
  look?: string;
};

/** The setup-link keys of the modes in a `SettingsChoice` (src/setup.rs). */
const MODE_KEYS: [keyof SettingsChoice, string][] = [
  ['check', 'tracing-check'],
  ['live', 'live-feedback'],
  ['font', 'font'],
  ['letters', 'letters'],
  ['aligned', 'aligned'],
  ['screen', 'practice-screen'],
  ['look', 'look'],
];

/**
 * Shows the left bar: opens the drawer on a narrow screen, where the menu
 * button shows; a wide screen shows it as a rail already. Waits for the
 * app itself to draw first, not the prerendered page with a chip of its own
 * (`#first-paint`), so the button's visibility means something.
 */
export async function openLeftBar(page: Page): Promise<void> {
  await expect(page.locator('#main .actor-chip')).toBeVisible();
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
 * to the practice page (src/components/settings_form.rs). The modes in
 * `choice` are then set the way a learner gets them: an expert's setup
 * link, opened on the practice page and saved for the current learner
 * (src/components/setup_prompt.rs).
 */
export async function saveSettings(page: Page, choice: SettingsChoice): Promise<void> {
  if (choice.student !== undefined || choice.sequence !== undefined || choice.technique !== undefined) {
    const panel = await openSettings(page);
    if (choice.student !== undefined) await panel.getByLabel('Student').fill(choice.student);
    if (choice.sequence !== undefined) await panel.getByLabel('Sequence').fill(choice.sequence);
    if (choice.technique !== undefined) await panel.getByLabel('Technique').selectOption(choice.technique);
    await panel.getByRole('button', { name: 'Save' }).click();
    await expect(panel).toBeHidden();
  }
  const modes = MODE_KEYS.filter(([field]) => choice[field] !== undefined).map(([field, key]) => `${key}=${choice[field]}`);
  if (modes.length > 0) await openSetupLink(page, modes.join(';'));
}

/** Opens a setup link with `modes` (`key=choice;...`) where the page is, and saves it for the learner it offers. */
export async function openSetupLink(page: Page, modes: string): Promise<void> {
  await expect(page.locator('#main .actor-chip')).toBeVisible();
  const here = new URL(page.url());
  await page.goto(`${here.pathname}${here.search}#setup=v1;${modes}`);
  const prompt = page.getByRole('dialog', { name: 'Set up Blue Eel for a learner' });
  await prompt.getByRole('button', { name: /^Save for / }).click();
  await expect(prompt).toBeHidden();
}
