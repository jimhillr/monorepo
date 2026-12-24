import { test, expect, type Page } from './app';
import AxeBuilder from '@axe-core/playwright';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * The watch plan (BEAR-013): its own place in the menu (`/watch`,
 * decision 0021), linked from the team's own game in the rooting guide,
 * with the in-market or out-of-market choice at its top. The fixture is the
 * Bears' `watch` section as the CLI wrote it on 2026-12-06, with each game's
 * `source` and `checked` from the season file (2026-12-13), added to the
 * sample guide. The sample week has no Bears game left, so the test also
 * lists the sample's first game in both plans, as the team's own game. The
 * plan's words are checked on the pretend device (`src/screens/watch.rs`,
 * E2E-001); these need the browser.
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
  source: null,
  checked: null,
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
  'the rooting guide names the channel and links to the watch plan',
  { tag: ['@req:BEAR-013'] },
  async ({ page }) => {
    await serve(page);
    await page.goto('/');
    await expect(page.locator(`li.game[data-game="${first.id}"] .watch-on`)).toContainText(
      'Watch: FOX · FOX One',
    );
    await expect(page.locator('a.watch-link')).toHaveText('Watch plan');
    await expect(section(page)).toHaveCount(0);
    await page.locator('a.watch-link').click();
    await expect(page).toHaveURL(/\/watch(\?|$)/);
    await expect(section(page).getByRole('heading', { level: 2 })).toHaveText('Watch the Bears');
    await expect(section(page).locator('.watch-total')).toContainText('$37.97');
    const menu = page.getByRole('navigation', { name: 'Site menu' });
    await expect(menu.getByRole('link', { name: 'Watch' })).toHaveAttribute('aria-current', 'page');
    // The menu goes back to the games, and so does the browser's Back button.
    await menu.getByRole('link', { name: 'Picks' }).click();
    await expect(page).not.toHaveURL(/\/watch/);
    await expect(page.locator('li.game').first()).toBeVisible();
    await page.goBack();
    await expect(section(page).locator('.watch-total')).toBeVisible();
  },
);

test(
  'the market choice picks the plan, explains itself and is remembered',
  { tag: ['@req:BEAR-013'] },
  async ({ page }, info) => {
    await serve(page);
    await page.goto('/watch');
    await expect(market(page)).toHaveValue('in');
    await expect(section(page).locator('.watch-total')).toContainText('$37.97');
    await expect(section(page).locator('.watch-steps .watch-plan')).toContainText('FOX One, $19.99: cancel by');
    await expect(section(page).locator('.watch-games li', { hasText: 'Packers at Bears' })).toContainText(
      'Netflix, local station · Netflix Standard with ads',
    );
    await expect(section(page)).toContainText('Week 18 channels come after week 17');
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
    // Remembered across a reload, and in the guide's own game too. The
    // choice is on the watch plan only, not in the masthead (decision 0021).
    await page.reload();
    await expect(market(page)).toHaveValue('out');
    await page.goto('/');
    await expect(market(page)).toHaveCount(0);
    await expect(page.locator(`li.game[data-game="${first.id}"] .watch-on`)).toContainText(
      'Watch: FOX · NFL Sunday Ticket',
    );
  },
);

test(
  'the cheaper plans and deals open and pass axe',
  { tag: ['@req:BEAR-013'] },
  async ({ page }, info) => {
    // A made-up live TV service and deal, so no real price is guessed.
    const full = structuredClone(watch);
    const priced = { price_cents: 4501, source: 'https://example.com/live-tv', vendor_page: true, checked: '2026-12-05' };
    full.in_market.runner_up = {
      total_cents: 4501,
      subscriptions: [{ offer: 'live-tv', start: '2026-12-06', cancel_by: '2027-01-04', price_cents: 4501, games: [] }],
      games: full.in_market.games,
    };
    full.offers.push({ id: 'live-tv', name: 'A live TV service', period: 'month', note: '', ...priced });
    full.deals = [
      { id: 'fox-holiday', offers: ['fox-one'], text: 'FOX One is $9.99 for a month.', source: 'https://example.com/fox', vendor_page: true, checked: '2026-12-14', ends: '2026-12-31' },
    ];
    await serve(page, { ...sample, watch: full });
    await page.goto('/watch');
    for (const [details, plan] of [
      ['.watch-runner-up', '.runner-up-plan'],
      ['.watch-fewer', '.watch-fewer-plan'],
    ] as const) {
      const inside = section(page).locator(`details${details} ${plan}`).first();
      await expect(inside).toBeHidden();
      await section(page).locator(`details${details} > summary`).click();
      await expect(inside).toBeVisible();
    }
    await expect(section(page).locator('.watch-deals li')).toBeVisible();
    const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(axe.violations).toEqual([]);
    await info.attach('cheaper-plans-and-deals', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });
  },
);
