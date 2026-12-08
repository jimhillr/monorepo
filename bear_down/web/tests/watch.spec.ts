import { test, expect, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * The full schedule and streaming guide (BEAR-013): its own view
 * (`?view=schedule`), linked from the rooting guide, with the in-market or
 * out-of-market choice in the masthead (Jim, 2026-12-06). The fixture is the
 * Bears' `watch` section as the CLI wrote it on 2026-12-06, added to the
 * sample guide. The sample week has no Bears game left, so the test also
 * lists the sample's first game in both plans, as the team's own game.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));
const watch = JSON.parse(readFileSync(join(__dirname, 'fixtures', 'watch-chi.json'), 'utf8'));
const first = sample.games[0];
const teamGame = (watchOn: string) => ({
  id: first.id,
  gameday: first.gameday,
  gametime: first.gametime,
  away: first.away,
  home: first.home,
  outlets: ['FOX'],
  watch: watchOn,
});
watch.in_market.games.unshift(teamGame('fox-one'));
watch.out_of_market.games.unshift(teamGame('sunday-ticket-new'));

async function serve(page: Page, body: object = { ...sample, watch }): Promise<void> {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.route('**/rooting.json', (route) =>
    route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) }),
  );
}

const section = (page: Page) => page.locator('section.watch');
const market = (page: Page) => page.getByLabel(/home TV market/);

test(
  'the rooting guide names the channel and links to the full schedule',
  { tag: ['@req:BEAR-013'] },
  async ({ page }) => {
    await serve(page);
    await page.goto('/');
    await expect(page.locator(`li.game[data-game="${first.id}"] .watch-on`)).toContainText(
      'Watch: FOX · FOX One',
    );
    await expect(page.locator('a.schedule-link').first()).toHaveText(
      'Full schedule and streaming guide: $37.97 to watch every remaining game in market',
    );
    await expect(section(page)).toHaveCount(0);
    await page.locator('a.schedule-link').first().click();
    await expect(page).toHaveURL(/view=schedule/);
    await expect(section(page).getByRole('heading', { level: 2 })).toHaveText(
      'Chicago Bears: full schedule and streaming guide',
    );
    await page.getByRole('button', { name: 'Back to the rooting guide' }).click();
    await expect(page).not.toHaveURL(/view=schedule/);
    await expect(page.locator('li.game').first()).toBeVisible();
  },
);

test(
  'the masthead choice picks the plan, explains itself and is remembered',
  { tag: ['@req:BEAR-013'] },
  async ({ page }, info) => {
    await serve(page);
    await page.goto('/?view=schedule');
    await expect(market(page)).toHaveValue('in');
    await expect(section(page).locator('.watch-total')).toContainText('$37.97');
    await expect(section(page).locator('.watch-plan')).toContainText('FOX One, $19.99: cancel by');
    await expect(section(page).locator('.watch-games li', { hasText: 'Packers at Bears' })).toContainText(
      'Netflix, local station · Netflix Standard with ads',
    );
    await expect(section(page)).toContainText("Week 18's channels are set after week 17");
    // Help on which one you are, with the team's market described.
    await page.locator('.market-help summary').click();
    await expect(page.locator('.market-help-body')).toContainText('Chicago');
    await expect(page.locator('.market-help-body')).toContainText('never ask for your address');
    await page.locator('.market-help summary').click();
    // Out of market: Sunday Ticket for the regional games.
    await market(page).selectOption('out');
    await expect(section(page).locator('.watch-total')).toContainText('$125.98');
    await expect(section(page).locator('.watch-plan')).toContainText('for the rest of the season');
    // Every price has a dated source; none links to a forge.
    const sources = section(page).locator('.watch-prices a');
    await expect(sources).toHaveCount(3);
    for (const href of await sources.evaluateAll((links) => links.map((a) => a.getAttribute('href') ?? ''))) {
      expect(href).toMatch(/^https:\/\//);
      expect(href).not.toContain('github.com');
    }
    await expect(section(page)).toContainText('check before you buy');
    const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(axe.violations).toEqual([]);
    await info.attach('schedule-out-of-market', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });
    // Remembered across a reload, and in the guide's links too.
    await page.goto('/');
    await expect(market(page)).toHaveValue('out');
    await expect(page.locator(`li.game[data-game="${first.id}"] .watch-on`)).toContainText(
      'Watch: FOX · NFL Sunday Ticket',
    );
  },
);

// Apps never link to GitHub: no sponsor link until Bear Down's own
// sponsor page exists (sponsorship portal phase 3).
test('the masthead and schedule have no sponsor link yet', async ({ page }) => {
  await serve(page);
  await page.goto('/');
  await expect(page.locator('header .masthead-controls')).toBeVisible();
  await expect(page.locator('header a.sponsor-link')).toHaveCount(0);
  await page.goto('/?view=schedule');
  await expect(section(page).locator('.watch-total')).toBeVisible();
  await expect(page.locator('.sponsor-note')).toHaveCount(0);
});

test('an older guide without a watch section shows no links to it', async ({ page }) => {
  await serve(page, sample);
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  await expect(page.locator('a.schedule-link')).toHaveCount(0);
  await expect(page.locator('.watch-on')).toHaveCount(0);
});
