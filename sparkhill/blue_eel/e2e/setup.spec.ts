import { expect, test } from '@playwright/test';
import { labPage, openLab, signInAsExpert } from './expert';
import { saveSettings } from './settings-panel';

/**
 * Learner setup links (src/setup.rs, sparkhill decision 0004): a domain
 * expert's link from the management app sets one learner's modes on this
 * device. The choices ride after `#`, so the browser never sends them.
 */

const LINK = '/letter#setup=v1;tracing-check=curves;font=letters;admin=on';

test('a setup link saves its modes for the learner picked, and sends nothing @req:SPRK-006', async ({ page }) => {
  const asked: string[] = [];
  page.on('request', (request) => asked.push(request.url()));
  await page.goto('/letter');
  await saveSettings(page, { student: 'Ada' });

  await page.goto(LINK);
  const prompt = page.getByRole('dialog', { name: 'Set up Blue Eel for a learner' });
  await expect(prompt).toBeVisible();
  await expect(prompt).toContainText('Check: curves');
  await expect(prompt).toContainText('Font: letters');
  await expect(prompt).not.toContainText('admin');
  await expect(prompt.getByLabel('Which learner?')).toHaveValue('Ada');
  await prompt.getByRole('button', { name: 'Save for Ada' }).click();
  await expect(prompt).toBeHidden();
  expect(new URL(page.url()).hash).toBe('');

  expect(asked.filter((url) => url.includes('setup='))).toEqual([]);
  // An expert on this device sees what the link set, in the Practice lab.
  await signInAsExpert(page);
  const lab = await openLab(page);
  await expect(lab.getByLabel('Check')).toHaveValue('curves');
  await expect(lab.getByLabel('Font')).toHaveValue('letters');
});

test('Not now leaves the learner as they were', async ({ page }) => {
  await page.goto(LINK);
  const prompt = page.getByRole('dialog', { name: 'Set up Blue Eel for a learner' });
  await prompt.getByRole('button', { name: 'Not now' }).click();
  await expect(prompt).toBeHidden();
  expect(new URL(page.url()).hash).toBe('');
  await signInAsExpert(page);
  await openLab(page);
  await expect(labPage(page).getByLabel('Check')).toHaveValue('points');
});
