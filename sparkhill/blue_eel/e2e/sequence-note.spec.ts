import { expect, test } from './csp';
import { mock } from './learner-session';
import { openSettings } from './settings-panel';

/**
 * A typed Sequence says what it leaves out, before practice starts
 * (src/left_out.rs), and a form whose sequence has nothing to practice
 * doesn't go on: it would practice the whole course, which nobody asked for.
 */

const EVAL = '@req:SPRK-008 @eval:sequence-says-what-it-left-out';

test(`Practice settings name what a sequence leaves out ${EVAL}`, async ({ page }) => {
  await page.goto('/word');
  const panel = await openSettings(page);
  const field = panel.getByLabel('Sequence');
  await field.fill('3, é');
  await expect(panel.getByRole('status')).toContainText('Left out: 3, é.');
  await panel.getByRole('button', { name: 'Save' }).click();
  await expect(panel.getByRole('alert')).toContainText('Nothing in this sequence can be practiced.');
  await expect(page).toHaveURL(/\/settings$/);

  // One that can is enough, and it is still said what goes.
  await field.fill('fun, 3');
  await expect(panel.getByRole('alert')).toHaveCount(0);
  await expect(panel.getByRole('status')).toContainText('Left out: 3.');
  await panel.getByRole('button', { name: 'Save' }).click();
  await expect(page).toHaveURL(/\/word$/);
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.locator('main b')).toHaveText('fun');
});

test(`Start a session names what a sequence leaves out, and waits for one the learner can practice ${EVAL}`, async ({ page }) => {
  await mock(page);
  await page.goto('/session');
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  const form = page.getByRole('region', { name: 'Start a session' });
  const start = form.getByRole('button', { name: 'Start', exact: true });
  await expect(start).toBeVisible();
  await form.getByRole('radio', { name: 'Robin', exact: true }).check();
  await form.getByLabel('Sequence').fill('Hello, 3');
  await expect(form.getByRole('status')).toContainText('Left out: 3.');
  await expect(form.getByRole('status')).toContainText('Not practiced in Letters: Hello (a word).');
  await start.click();
  await expect(form.getByRole('alert')).toContainText('Nothing in this sequence can be practiced in Letters.');
  await expect(page).toHaveURL(/\/session$/);

  await form.getByRole('radio', { name: 'Words', exact: true }).check();
  await expect(form.getByRole('alert')).toHaveCount(0);
  await start.click();
  await expect(page).toHaveURL(/\/word$/);
  await page.getByRole('button', { name: 'Start', exact: true }).click();
  await expect(page.locator('main b')).toHaveText('Hello');
});
