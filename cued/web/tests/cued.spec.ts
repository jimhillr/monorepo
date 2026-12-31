import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

import { playTenant, signIn } from './sign-in';

/** An account of its own for each test and device, so no test sees another's lists. */
const account = (name: string) => `${name}-${test.info().project.name}-${test.info().retry}`;

const go = (page: Page, name: string) =>
  page.getByRole('navigation', { name: 'Pages' }).getByRole('link', { name, exact: true }).click();

const row = (page: Page, title: string, more: string) =>
  page.getByRole('listitem').filter({ hasText: title }).filter({ hasText: more });

/** Collects what the page's own policy blocked, and what it asked of others. */
async function watch(page: Page): Promise<string[]> {
  const wrong: string[] = [];
  page.on('console', (message) => {
    // A debug build looks for `dx serve`, to reload itself; none runs here.
    const reloading = message.text().includes('/_dioxus?build_id');
    if (message.type() === 'error' && !reloading) wrong.push(message.text());
  });
  page.on('request', (request) => {
    const { origin } = new URL(request.url());
    if (!/^http:\/\/127\.0\.0\.1:|^https:\/\/account\.jimhillr\.com$|^null$/.test(origin)) {
      wrong.push(request.url());
    }
  });
  return wrong;
}

async function accessible(page: Page) {
  const found = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag22aa']).analyze();
  expect(found.violations).toEqual([]);
}

test('signed out, Cued says what it is and never redirects by itself', { tag: '@eval:first-screen-in-a-browser' }, async ({ page }) => {
  const wrong = await watch(page);
  await playTenant(page, account('visitor'));
  await page.goto('/up-next');
  await expect(page.getByRole('heading', { name: 'Know what to watch next' })).toBeVisible();
  await expect(page).toHaveURL('/up-next');
  await accessible(page);
  await page.goto('/privacy');
  await expect(page.getByRole('heading', { name: 'Privacy at Cued' })).toBeVisible();
  await accessible(page);
  expect(wrong).toEqual([]);
});

test('add a show, tick a season, and Up next is the rest of it', { tag: '@eval:add-tick-watched-in-a-browser' }, async ({ page }) => {
  const wrong = await watch(page);
  await signIn(page, account('ada'));
  await page.getByLabel('Add a movie or show').fill('one piece');
  await page.getByRole('button', { name: 'Search' }).click();
  const add = page.getByRole('button', { name: 'Add One Piece (Show, 2023) to your watchlist' });
  await add.click();
  await expect(page.getByRole('status').filter({ hasText: 'On your watchlist: One Piece.' })).toBeVisible();
  await accessible(page);

  const list = page.getByRole('region', { name: 'Your list' });
  await list.getByRole('link', { name: 'One Piece' }).click();
  await expect(page.getByRole('heading', { name: 'One Piece', level: 1 })).toBeVisible();
  const season = page.getByRole('checkbox', { name: 'I watched all of One Piece, season 1' });
  await season.click();
  await expect(season).toBeChecked();
  await expect(page.getByText('8 of 16 episodes watched')).toBeVisible();
  await accessible(page);

  // One episode too many is one tap to undo.
  const second = page.locator('details').filter({ has: page.getByRole('heading', { name: 'Season 2' }) });
  if ((await second.getAttribute('open')) === null) await second.locator('summary').click();
  const episode = second.getByRole('checkbox', { name: /^I watched 1\./ });
  await episode.click();
  await expect(episode).toBeChecked();
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(episode).not.toBeChecked();

  await go(page, 'Up next');
  const next = row(page, 'One Piece', 'Season 2 left. Next: season 2, episode 1.');
  await expect(next).toContainText('On your list');
  await accessible(page);
  await next.getByRole('button', { name: 'I watched the next episode of One Piece' }).click();
  await expect(row(page, 'One Piece', 'Next: season 2, episode 2.')).toBeVisible();

  await go(page, 'Watched');
  await expect(row(page, 'One Piece', '9 of 16 episodes watched')).toBeVisible();
  await accessible(page);

  // Finishing it takes it off the list.
  await page.getByRole('link', { name: 'One Piece' }).click();
  await page.getByRole('checkbox', { name: 'I watched all of One Piece', exact: true }).click();
  await expect(page.getByText('All 16 episodes watched')).toBeVisible();
  await go(page, 'Watchlist');
  await expect(page.getByText('Nothing here yet.')).toBeVisible();
  expect(wrong).toEqual([]);
});

test('a film never listed can be ticked, and brings the rest of its series', { tag: '@eval:suggestion-joins-by-button' }, async ({ page }) => {
  await signIn(page, account('bob'), '/titles/film-2430466');
  await expect(page).toHaveURL('/titles/film-2430466');
  await page.getByRole('checkbox', { name: 'I watched Casino Royale' }).click();
  await expect(page.getByText(/^Watched on /)).toBeVisible();
  await expect(page.getByRole('link', { name: 'Wikidata' })).toHaveAttribute(
    'href',
    'https://www.wikidata.org/wiki/Q151904',
  );
  await accessible(page);

  await go(page, 'Up next');
  await page.getByText(/^\d+ more in this series$/).click();
  const film = row(page, 'Skyfall', 'Movie, 2012');
  await film.getByRole('button', { name: 'Add Skyfall (Movie, 2012) to your watchlist' }).click();
  await expect(film).toContainText('On your list');
  await go(page, 'Watchlist');
  await page.getByRole('link', { name: 'Skyfall' }).click();
  await page.getByRole('button', { name: 'Remove from list' }).click();
  await expect(page.getByText('Off your watchlist: Skyfall.')).toBeVisible();
  await go(page, 'Watchlist');
  await expect(page.getByText('Nothing here yet.')).toBeVisible();
});

test('the other pages work, and nothing is wider than the screen', async ({ page }) => {
  await signIn(page, account('cat'));
  for (const name of ['Watchlist', 'Up next', 'Watched', 'Partner', 'Account']) {
    await go(page, name);
    await expect(page.getByRole('heading', { name, level: 1 })).toBeVisible();
    await accessible(page);
    const wider = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(wider, name).toBeLessThanOrEqual(0);
  }
});
