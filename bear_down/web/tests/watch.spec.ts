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
    await expect(section(page).locator('.watch-plan')).toContainText('FOX One, $19.99: cancel by');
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
  'each game names where its channel comes from',
  { tag: ['@req:BEAR-013'] },
  async ({ page }) => {
    await serve(page);
    await page.goto('/watch');
    const game = (text: string) => section(page).locator('.watch-games li', { hasText: text });
    // Listed in the season file: a dated source.
    const christmas = game('Packers at Bears').locator('.watch-source');
    await expect(christmas).toHaveText('Checked Sat, Dec 5 (source)');
    await expect(christmas.locator('a')).toHaveAttribute('href', /^https:\/\/www\.foxsports\.com\//);
    // Sunday afternoon: the league's rule.
    await expect(game('Jaguars at Bears').locator('.watch-source')).toHaveText(
      'Set by the CBS and FOX rule',
    );
    // Week 18 before its slots are set: nothing to cite yet.
    await expect(game('Bears at Vikings').locator('.watch-source')).toHaveCount(0);
    for (const href of await section(page)
      .locator('.watch-source a')
      .evaluateAll((links) => links.map((a) => a.getAttribute('href') ?? ''))) {
      expect(href).toMatch(/^https:\/\//);
      expect(href).not.toContain('github.com');
    }
  },
);

test(
  'a cheaper plan names the next one within $10, with its steps',
  { tag: ['@req:BEAR-013'] },
  async ({ page }) => {
    // A made-up live TV service, so no real price is guessed.
    const withRunnerUp = structuredClone(watch);
    withRunnerUp.in_market.runner_up = {
      total_cents: 4501,
      subscriptions: [
        { offer: 'live-tv', start: '2026-12-06', cancel_by: '2027-01-04', price_cents: 4501, games: [] },
      ],
      games: withRunnerUp.in_market.games,
    };
    withRunnerUp.offers.push({
      id: 'live-tv',
      name: 'A live TV service',
      price_cents: 4501,
      period: 'month',
      source: 'https://example.com/live-tv',
      vendor_page: true,
      checked: '2026-12-05',
      note: '',
    });
    await serve(page, { ...sample, watch: withRunnerUp });
    await page.goto('/watch');
    const runnerUp = section(page).locator('details.watch-runner-up');
    await expect(runnerUp.locator('summary')).toHaveText(
      'For $7.04 more: A live TV service, 1 subscription instead of 3',
    );
    await expect(runnerUp.locator('.runner-up-plan')).toBeHidden();
    await runnerUp.locator('summary').click();
    await expect(runnerUp.locator('.runner-up-plan')).toContainText('A live TV service, $45.01: cancel by');
    await expect(runnerUp.locator('.runner-up-prices a')).toHaveAttribute('href', 'https://example.com/live-tv');
    const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(axe.violations).toEqual([]);
    // Out of market has none in this fixture, so no line.
    await market(page).selectOption('out');
    await expect(section(page).locator('details.watch-runner-up')).toHaveCount(0);
  },
);

test(
  'plans for fewer games: the most games for each lower price, what they miss and what a flex could take',
  { tag: ['@req:BEAR-013'] },
  async ({ page }, info) => {
    await serve(page);
    await page.goto('/watch');
    const fewer = section(page).locator('details.watch-fewer');
    await expect(fewer.locator('summary')).toHaveText('Pay less, miss some games: 3 cheaper plans');
    await expect(fewer.locator('.watch-fewer-plan').first()).toBeHidden();
    await fewer.locator('summary').click();
    const plans = fewer.locator('.watch-fewer-plan');
    await expect(plans).toHaveCount(3);
    // The test adds the team's own game to the fixture's six.
    await expect(plans.nth(0).locator('.watch-fewer-line')).toHaveText(
      '$28.98 for 4 of 7 games: Paramount+ Essential and FOX One',
    );
    await expect(plans.nth(0).locator('.watch-fewer-misses')).toHaveText(
      'Misses Packers at Bears, Fri, Dec 25, on Netflix, local station',
    );
    await expect(plans.nth(1).locator('.watch-fewer-flex')).toContainText(
      "Bears at Bills, Sat, Dec 19: a 1 in 5 chance it moves to Sunday night on NBC, which your plan doesn't show (+$12.99 to keep it)",
    );
    await expect(plans.nth(2).locator('.fewer-plan')).toContainText('Paramount+ Essential, $8.99: cancel by');
    await expect(fewer).toContainText('Each is the most games you can see for its price.');
    // The full plan's total is unchanged.
    await expect(section(page).locator('.watch-total')).toContainText('$37.97');
    const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(axe.violations).toEqual([]);
    await info.attach('fewer-games-in-market', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });
    // Out of market, one plan skips Sunday Ticket.
    await market(page).selectOption('out');
    await expect(fewer.locator('summary')).toHaveText('Pay less, miss some games: 4 cheaper plans');
    await expect(fewer.locator('.watch-fewer-line').nth(2)).toHaveText(
      '$17.98 for 2 of 7 games: Paramount+ Essential and Netflix Standard with ads',
    );
  },
);

// Apps never link to GitHub: no sponsor link until Bear Down's own
// sponsor page exists (sponsorship portal phase 3).
test('the masthead and watch plan have no sponsor link yet', async ({ page }) => {
  await serve(page);
  await page.goto('/');
  await expect(page.locator('header .masthead-actions')).toBeVisible();
  await expect(page.locator('header a.sponsor-link')).toHaveCount(0);
  await page.goto('/watch');
  await expect(section(page).locator('.watch-total')).toBeVisible();
  await expect(page.locator('.sponsor-note')).toHaveCount(0);
});

test('an older guide without a watch section shows no links to it', async ({ page }) => {
  await serve(page, sample);
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  await expect(page.locator('a.watch-link')).toHaveCount(0);
  await expect(page.locator('.watch-on')).toHaveCount(0);
});

test(
  'deals sit beside the plan, out of its total, only for services it buys',
  { tag: ['@req:BEAR-013'] },
  async ({ page }) => {
    const deal = (id: string, offers: string[], text: string, ends: string | null = null) => ({
      id,
      offers,
      text,
      source: `https://example.com/${id}`,
      vendor_page: true,
      checked: '2026-12-14',
      ends,
    });
    await serve(page, {
      ...sample,
      watch: {
        ...watch,
        deals: [
          deal('walmart-plus-paramount', ['paramount-plus-essential'], 'Walmart+ members get Paramount+ Essential.'),
          deal('espn-fox-one-bundle', ['espn-unlimited', 'fox-one'], 'Both together are $39.99 a month.'),
          deal('fox-holiday', ['fox-one'], 'FOX One is $9.99 for a month.', '2026-12-31'),
        ],
      },
    });
    await page.goto('/watch');
    const deals = section(page).locator('.watch-deals li');
    // The plan buys FOX One and Paramount+, not ESPN: no bundle.
    await expect(deals).toHaveCount(2);
    await expect(deals.nth(0)).toContainText('Walmart+ members get Paramount+ Essential.');
    await expect(deals.nth(1)).toContainText('ends');
    await expect(section(page)).not.toContainText('$39.99');
    // Never folded into the total, and no tracking on the links.
    await expect(section(page).locator('.watch-total')).toContainText('$37.97');
    await expect(section(page)).toContainText("Deals aren't in the total");
    for (const href of await deals.locator('a').evaluateAll((links) => links.map((a) => a.getAttribute('href') ?? ''))) {
      expect(href).toMatch(/^https:\/\/example\.com\/[a-z-]+$/);
    }
    // Out of market the plan has no FOX One, so only the Paramount+ deal.
    await market(page).selectOption('out');
    await expect(deals).toHaveCount(1);
    const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(axe.violations).toEqual([]);
  },
);
