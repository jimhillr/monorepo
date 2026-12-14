import { test, expect, type Page } from './app';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * Responsive layout (Jim, 2026-12-06: "use more of the total real estate").
 * A phone keeps one column; from 1024px the scoreboard and goal toggle sit
 * beside the ranked games, and from 1440px the games take two columns. No
 * width scrolls sideways, and the masthead stays on one line on a desktop
 * and two rows on a phone.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

async function open(page: Page, width: number, height = 900): Promise<void> {
  await page.setViewportSize({ width, height });
  await page.clock.setFixedTime(new Date(sample.generated_at));
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
}

const box = async (page: Page, selector: string) => {
  const found = await page.locator(selector).first().boundingBox();
  expect(found, selector).not.toBeNull();
  return found!;
};

const noSideScroll = async (page: Page) => {
  const { scroll, client } = await page.evaluate(() => ({
    scroll: document.documentElement.scrollWidth,
    client: document.documentElement.clientWidth,
  }));
  expect(scroll).toBeLessThanOrEqual(client);
};

test('a phone shows one column: scoreboard, then toggle, then games', async ({ page }) => {
  await open(page, 390, 844);
  const hero = await box(page, '.bears');
  const toggle = await box(page, '.toggle');
  const game = await box(page, 'li.game');
  expect(toggle.y).toBeGreaterThan(hero.y + hero.height - 1);
  expect(game.y).toBeGreaterThan(toggle.y + toggle.height - 1);
  await noSideScroll(page);
});

test('a phone keeps the masthead to two rows and the goal toggle to one line', async ({ page }) => {
  await open(page, 390, 844);
  const brand = await box(page, '.brand');
  const actions = await box(page, '.masthead-actions');
  const controls = await box(page, '.masthead-controls');
  // Row one: the brand with the scheme toggle beside it.
  expect(actions.y).toBeLessThan(brand.y + brand.height);
  // Row two: every other control on one line under the brand.
  expect(controls.y).toBeGreaterThanOrEqual(brand.y + brand.height - 1);
  const tops = await page.locator('.masthead-controls > *').evaluateAll((all) =>
    all.map((el) => Math.round(el.getBoundingClientRect().top)),
  );
  expect(new Set(tops).size).toBe(1);
  // The short labels keep their full names.
  await expect(page.getByRole('combobox', { name: 'Your team' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Make the playoffs' })).toBeVisible();
  await expect(page.locator('button.ds-scheme-toggle')).toHaveAccessibleName(/./);
  // Every goal sits on one line inside the toggle.
  const toggle = page.locator('.toggle');
  const goalTops = await toggle.locator('button').evaluateAll((all) =>
    all.map((el) => Math.round(el.getBoundingClientRect().top)),
  );
  expect(new Set(goalTops).size).toBe(1);
  expect(await toggle.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(0);
  await noSideScroll(page);
});

test('a laptop puts the scoreboard and toggle beside the games', async ({ page }) => {
  await open(page, 1366);
  const side = await box(page, '.guide-side');
  const toggle = await box(page, '.toggle');
  const game = await box(page, 'li.game');
  expect(side.x + side.width).toBeLessThan(game.x);
  expect(toggle.x + toggle.width).toBeLessThan(game.x);
  expect(Math.abs(side.y - game.y)).toBeLessThan(4);
  // The masthead's brand and controls share one row.
  const brand = await box(page, '.brand');
  const controls = await box(page, '.masthead-controls');
  expect(controls.y).toBeLessThan(brand.y + brand.height);
  await noSideScroll(page);
});

test('a wide desktop shows the games in two columns', async ({ page }) => {
  await open(page, 1920, 1080);
  const games = page.locator('li.game');
  const first = (await games.nth(0).boundingBox())!;
  const second = (await games.nth(1).boundingBox())!;
  expect(second.x).toBeGreaterThan(first.x + first.width - 1);
  expect(Math.abs(second.y - first.y)).toBeLessThan(4);
  await noSideScroll(page);
});
