import { test, expect, type Page } from '@playwright/test';

/**
 * The Priorities page: genai/priorities.toml, editable (genai decision
 * 0002). The snapshot is served with a fixed `priorities` block so the
 * tests don't depend on the real file; the smoke test checks the real
 * snapshot has one.
 */

const PRIORITIES = {
  file: {
    updated: '2026-12-08',
    review_by: '2099-12-31',
    product: 50,
    spikes_product: 5,
    spikes_other: 5,
    projects: [
      { name: 'app', setting: { status: 'focus', usage: 20 }, note: 'Top priority' },
      { name: 'game', setting: { status: 'hold' } },
      { name: 'tool', setting: { status: 'focus', usage: 10 } },
    ],
  },
  projects: [
    { name: 'app', half: 'product', workable: 12 },
    { name: 'game', half: 'product', workable: 3 },
    { name: 'lib', half: 'other', workable: 4 },
    { name: 'tool', half: 'other', workable: 6 },
  ],
};

async function servePriorities(page: Page) {
  await page.route('**/data/snapshot.json', async (route) => {
    const response = await route.fetch();
    const snapshot = await response.json();
    snapshot.priorities = PRIORITIES;
    snapshot.backlog.threads_a_week = 60;
    await route.fulfill({ response, json: snapshot });
  });
}

test('shows each half against its cap with weeks to finish', async ({ page }) => {
  await servePriorities(page);
  await page.goto('/priorities');

  await expect(page.getByTestId('product-priorities-total')).toHaveText('25% of 50%');
  await expect(page.getByTestId('other-priorities-total')).toHaveText('15% of 50%');
  // 12 issues at 20% of 60 threads a week.
  await expect(page.getByTestId('priority-app').locator('td').nth(3)).toHaveText('1.0');
  await expect(page.getByLabel('Status of game')).toHaveValue('hold');
  await expect(page.getByLabel('Status of lib')).toHaveValue('active');
  await expect(page.getByText('No changes yet.')).toBeVisible();
});

test('editing writes the new file and refuses a half over its cap', async ({ page }) => {
  await servePriorities(page);
  await page.goto('/priorities');

  await page.getByLabel('Status of lib').selectOption('focus');
  await page.getByLabel('Usage of app, percent').fill('25');
  await page.getByLabel('Status of game').selectOption('active');

  const changes = page.getByTestId('priorities-changes');
  await expect(changes).toContainText('app: focus 20% -> focus 25%');
  await expect(changes).toContainText('game: hold -> active');
  await expect(changes).toContainText('lib: active -> focus 5%');
  await expect(page.getByTestId('product-priorities-total')).toHaveText('30% of 50%');

  const toml = page.getByTestId('priorities-toml');
  await page.getByText('The new genai/priorities.toml').click();
  await expect(toml).toContainText('name = "app"\nusage = 25\nnote = "Top priority"');
  await expect(toml).toContainText('# Product work (50%): 25 + 5 spikes = 30');
  await expect(toml).not.toContainText('name = "game"');
  await expect(page.getByTestId('copy-request')).toBeEnabled();

  await page.getByLabel('Usage of app, percent').fill('50');
  await expect(page.getByTestId('priorities-errors')).toContainText('Product work is over its cap');
  await expect(page.getByTestId('copy-request')).toHaveCount(0);

  await page.getByLabel('Usage of app, percent').fill('20');
  await page.getByRole('button', { name: 'Undo all' }).click();
  await expect(page.getByText('No changes yet.')).toBeVisible();
});

test('the Priorities page reads the real file @smoke', async ({ page }) => {
  await page.goto('/priorities');
  await expect(page.getByTestId('product-priorities')).toBeVisible();
  await expect(page.getByTestId('other-priorities')).toBeVisible();
});

test('the request is copied to the clipboard', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await servePriorities(page);
  await page.goto('/priorities');

  await page.getByLabel('Status of game').selectOption('active');
  await page.getByTestId('copy-request').click();
  await expect(page.getByRole('status')).toHaveText('Copied. Paste it in the project chat.');
  await expect
    .poll(() => page.evaluate(() => navigator.clipboard.readText()))
    .toContain('game: hold -> active');
});
