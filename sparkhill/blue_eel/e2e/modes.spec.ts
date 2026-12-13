import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { saveSettings } from './settings-panel';
import { trace } from './trace';

/**
 * The tracing-check mode (src/modes.rs): a domain expert picks a check in
 * Settings, under "For domain experts", and in `compare` sees both checks'
 * verdicts under the canvas. Every mode shows with no special link (Jim,
 * 2026-12-06), and the default check stays today's.
 */

test('Settings shows the experts\' settings with no special link @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.goto('/letter');
  await page.getByRole('button', { name: 'Settings' }).click();
  const panel = page.getByRole('dialog', { name: 'Settings' });
  await expect(panel.getByLabel('Technique')).toBeVisible();
  const experts = panel.getByRole('group', { name: 'For domain experts' });
  await expect(experts.getByLabel('Check')).toHaveValue('points');
  await expect(experts.getByLabel('While drawing')).toHaveValue('off');
  await expect(experts.getByLabel('Font')).toHaveValue('system');
});

test('compare shows both checks\' verdicts and today\'s check decides @req:SPRK-003 @eval:compare-shows-both-checks', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Expert', sequence: 'o', check: 'compare' });
  await page.getByRole('button', { name: 'Start' }).click();
  const both = page.getByRole('region', { name: 'Both checks' });
  await expect(both).toContainText(/Press\s+to see both checks' verdicts\./);
  await expect(both.locator('svg.ds-icon-check')).toBeVisible();

  // An o drawn the wrong way round: today's check passes it, the new one
  // names the stroke.
  await trace(page, { backwards: true });
  await expect(page.getByText('Great job!')).toBeVisible();
  await expect(both).toContainText('points: passed');
  await expect(both).toContainText('curves: missed: stroke 1 is drawn backwards');
  await expect(both).toContainText('leash');
});

test('the choice is kept for the student', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Expert', check: 'curves' });
  await page.goto('/letter');
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByRole('dialog', { name: 'Settings' }).getByLabel('Check')).toHaveValue('curves');
});

test('curves asks for the strokes the right way round, and says so @req:SPRK-012 @eval:miss-says-what-to-change-in-the-browser', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Expert', sequence: 'o', check: 'curves' });
  await page.getByRole('button', { name: 'Start' }).click();
  await trace(page, { backwards: true });
  await expect(page.getByText('Start at the other end!')).toBeVisible();
  await trace(page, { again: true });
  await expect(page.getByText('Great job!')).toBeVisible();
  await expect(page.getByRole('region', { name: 'Both checks' })).toHaveCount(0);
});

test('in compare, an expert saves a labeled tracing to the device, with no name in it', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Zephyrina', sequence: 'o', check: 'compare' });
  await page.getByRole('button', { name: 'Start' }).click();
  await trace(page, { backwards: true });
  const both = page.getByRole('region', { name: 'Both checks' });
  await both.getByLabel('This tracing is').selectOption('wrong-direction');
  const [download] = await Promise.all([
    page.waitForEvent('download'),
    both.getByRole('button', { name: 'Save this tracing' }).click(),
  ]);
  expect(download.suggestedFilename()).toMatch(/^blue-eel-o-wrong-\d+\.json$/);
  const path = await download.path();
  const saved = JSON.parse(readFileSync(path, 'utf8'));
  expect(saved).toMatchObject({ format: 1, expression: 'o', label: 'wrong', reason: 'direction' });
  expect(saved.recording.path.length).toBeGreaterThan(10);
  expect(typeof saved.recording.path[1].t).toBe('number');
  expect(JSON.stringify(saved)).not.toContain('Zephyrina');
  await expect(both.getByRole('status')).toHaveText('Saved o as Wrong: a stroke drawn backwards.');
});
