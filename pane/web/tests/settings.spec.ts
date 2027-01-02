import { test, expect, type Page } from '@playwright/test';

/**
 * Settings made by hand that are due another look (standards decision 0045,
 * point 7): one line on Today, the list on the Human issues page. The
 * snapshot is served with two fixed settings, so the tests never depend on
 * what was checked lately.
 */

const setting = (id: string, due: string | null, last: object | null) => ({
  id,
  vendor: 'Claude',
  place: 'claude.ai > Settings > Connectors',
  expect: 'GitHub is connected, with no Reconnect prompt.',
  why: "Agents can't reach GitHub without it.",
  every_days: 30,
  last,
  due,
});

const DUE = setting('due-setting', '2026-01-31', { on: '2026-01-01', ok: true, note: 'ok' });
const NOT_DUE = setting('fresh-setting', '2999-01-31', { on: '2999-01-01', ok: true, note: 'ok' });

async function serveSettings(page: Page, settings: unknown[]) {
  await page.route('**/data/snapshot.json', async (route) => {
    const response = await route.fetch();
    const snapshot = await response.json();
    await route.fulfill({ response, json: { ...snapshot, settings } });
  });
}

test('a setting that is due waits on Today and says how to answer @req:PANE-001', async ({ page }) => {
  await serveSettings(page, [DUE, NOT_DUE]);
  await page.goto('/');
  const line = page.getByTestId('today-waiting').getByTestId('settings-due');
  await expect(line).toContainText('1 setting made by hand to check');
  await line.getByRole('link').click();

  await expect(page).toHaveURL(/\/human-issues/);
  const checks = page.getByTestId('settings-checks');
  await expect(checks).toContainText('reply in the project chat');
  await expect(checks.locator('li')).toHaveCount(1);
  await checks.locator('summary', { hasText: 'due-setting' }).click();
  await expect(checks).toContainText('Last ok 2026-01-01');
  await expect(checks).toContainText('Must be: GitHub is connected, with no Reconnect prompt.');
  await expect(checks).toContainText('Claude: claude.ai > Settings > Connectors');
});

test('a setting that is not due asks for nothing @req:PANE-001', async ({ page }) => {
  await serveSettings(page, [NOT_DUE]);
  await page.goto('/human-issues');
  await expect(page.getByTestId('privacy-requests')).toBeVisible();
  await expect(page.getByTestId('settings-checks')).toHaveCount(0);
  await page.goto('/');
  await expect(page.getByTestId('today-waiting')).toBeVisible();
  await expect(page.getByTestId('settings-due')).toHaveCount(0);
});
