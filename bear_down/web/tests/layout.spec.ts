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

test('a phone keeps the masthead to one row above the menu and the goal toggle to one line', async ({ page }) => {
  await open(page, 390, 844);
  // One row: the team, the cry, then the star with the scheme toggle.
  const picker = await box(page, '#main .team-picker');
  const brand = await box(page, '#main .brand');
  const actions = await box(page, '#main .masthead-actions');
  expect(picker.x + picker.width).toBeLessThanOrEqual(brand.x);
  expect(brand.x + brand.width).toBeLessThanOrEqual(actions.x);
  expect(actions.y).toBeLessThan(picker.y + picker.height);
  await expect(page.locator('#main .masthead-actions .team-star')).toBeVisible();
  await expect(page.locator('#main .brand-crest')).toHaveCount(0);
  // The button says it changes the team, and the scoreboard what the page is for.
  await expect(page.locator('#main .team-picker-word')).toBeVisible();
  const wordBox = await box(page, '#main .team-picker-word');
  expect(wordBox.y).toBeGreaterThan(picker.y);
  expect(wordBox.y + wordBox.height).toBeLessThan(picker.y + picker.height);
  await expect(page.locator('#main .purpose')).toHaveText("Who to root for this week to help the Bears.");
  // The menu is the only row under it, and the whole masthead stays short.
  const menu = await box(page, '#main .site-nav');
  expect(menu.y).toBeGreaterThanOrEqual(picker.y + picker.height - 1);
  expect((await box(page, '#main .ds-masthead')).height).toBeLessThanOrEqual(110);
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
  // The masthead is one row: the team, the cry, the menu, the star.
  const picker = await box(page, '#main .team-picker');
  const menu = await box(page, '#main .site-nav');
  const actions = await box(page, '#main .masthead-actions');
  expect(menu.y).toBeLessThan(picker.y + picker.height);
  expect(actions.y).toBeLessThan(picker.y + picker.height);
  expect((await box(page, '#main .ds-masthead')).height).toBeLessThanOrEqual(64);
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
