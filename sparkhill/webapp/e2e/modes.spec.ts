import { expect, test } from '@playwright/test';
import { saveSettings } from './settings-panel';
import { trace } from './trace';

/**
 * The tracing-check mode (src/modes.rs): a domain expert opens a link with
 * `?modes`, picks a check in Settings, and in `compare` sees both checks'
 * verdicts under the canvas. Without the link the panel is as before
 * (SPRK-010).
 */

test('without the link, Settings has no Check picker @req:SPRK-010', async ({ page }) => {
  await page.goto('/letter');
  await page.getByRole('button', { name: 'Settings' }).click();
  const panel = page.getByRole('dialog', { name: 'Settings' });
  await expect(panel.getByLabel('Technique')).toBeVisible();
  await expect(panel.getByLabel('Check')).toHaveCount(0);
});

test('compare shows both checks\' verdicts and today\'s check decides @req:SPRK-003', async ({ page }) => {
  await page.goto('/letter?modes');
  await saveSettings(page, { student: 'Expert', sequence: 'o', check: 'compare' });
  await page.getByRole('button', { name: 'Start' }).click();
  const both = page.getByRole('region', { name: 'Both checks' });
  await expect(both).toContainText("Press ✓ to see both checks' verdicts.");

  // An o drawn the wrong way round: today's check passes it, the new one
  // names the stroke.
  await trace(page, { backwards: true });
  await expect(page.getByText('Great job!')).toBeVisible();
  await expect(both).toContainText('points: passed');
  await expect(both).toContainText('curves: missed: stroke 1 is drawn backwards');
  await expect(both).toContainText('leash');
});

test('the choice is kept for the student, so the picker stays without the link', async ({ page }) => {
  await page.goto('/letter?modes');
  await saveSettings(page, { student: 'Expert', check: 'curves' });
  await page.goto('/letter');
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByRole('dialog', { name: 'Settings' }).getByLabel('Check')).toHaveValue('curves');
});

test('curves asks for the strokes the right way round', async ({ page }) => {
  await page.goto('/letter?modes');
  await saveSettings(page, { student: 'Expert', sequence: 'o', check: 'curves' });
  await page.getByRole('button', { name: 'Start' }).click();
  await trace(page, { backwards: true });
  await expect(page.getByText('Try again!')).toBeVisible();
  await trace(page, { again: true });
  await expect(page.getByText('Great job!')).toBeVisible();
  await expect(page.getByRole('region', { name: 'Both checks' })).toHaveCount(0);
});
