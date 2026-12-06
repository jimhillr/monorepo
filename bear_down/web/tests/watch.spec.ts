import { test, expect, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * "Watch every game" (BEAR-013): the cheapest way to watch the team's
 * remaining games at home. The fixture is the Bears' `watch` section as the
 * CLI wrote it from nflverse's schedule on 2026-12-06, added to the sample
 * guide. The page asks only in market or out, and keeps that in the browser.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));
const watch = JSON.parse(readFileSync(join(__dirname, 'fixtures', 'watch-chi.json'), 'utf8'));

async function serve(page: Page): Promise<void> {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.route('**/rooting.json', (route) =>
    route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ ...sample, watch }) }),
  );
}

const section = (page: Page) => page.locator('section.watch');

test(
  'shows the cheapest plan in market and out, and remembers the answer',
  { tag: ['@req:BEAR-013'] },
  async ({ page }, info) => {
    await serve(page);
    await page.goto('/');
    await expect(section(page).getByRole('heading', { name: 'Watch every game' })).toBeVisible();
    await expect(section(page).locator('.market')).toContainText('Chicago');
    // In market by default: a streamer per network.
    await expect(page.getByRole('button', { name: 'In market' })).toHaveAttribute('aria-pressed', 'true');
    await expect(section(page).locator('.watch-total')).toContainText('$37.97');
    await expect(section(page).locator('.watch-plan li')).toHaveCount(3);
    await expect(section(page).locator('.watch-plan')).toContainText('FOX One, $19.99: cancel by');
    await expect(section(page).locator('.watch-games li')).toHaveCount(6);
    await expect(section(page).locator('.watch-games li', { hasText: 'Packers at Bears' })).toContainText(
      'Netflix, local station · Netflix Standard with ads',
    );
    await expect(section(page)).toContainText("Week 18's channels are set after week 17");
    // Out of market: Sunday Ticket for the regional games.
    await page.getByRole('button', { name: 'Out of market' }).click();
    await expect(section(page).locator('.watch-total')).toContainText('$125.98');
    await expect(section(page).locator('.watch-plan')).toContainText('for the rest of the season');
    // Every price has a dated source; none of them links to a forge.
    const sources = section(page).locator('.watch-prices a');
    await expect(sources).toHaveCount(3);
    for (const href of await sources.evaluateAll((links) => links.map((a) => a.getAttribute('href') ?? ''))) {
      expect(href).toMatch(/^https:\/\//);
      expect(href).not.toContain('github.com');
    }
    await expect(section(page)).toContainText('check before you buy');
    const axe = await new AxeBuilder({ page }).include('section.watch').withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(axe.violations).toEqual([]);
    await info.attach('watch-out-of-market', {
      body: await section(page).screenshot(),
      contentType: 'image/png',
    });
    // The answer stays in this browser across a reload.
    await page.reload();
    await expect(page.getByRole('button', { name: 'Out of market' })).toHaveAttribute('aria-pressed', 'true');
    await expect(section(page).locator('.watch-total')).toContainText('$125.98');
  },
);

test('an older guide without a watch section shows nothing', async ({ page }) => {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  await expect(section(page)).toHaveCount(0);
});
