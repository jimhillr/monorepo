import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

import { readFileSync } from 'fs';

import { agree, playTenant, signIn } from './sign-in';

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

test('two people pair by a link, share, suggest and keep a title for together', { tag: '@eval:two-partners-in-a-browser' }, async ({ page: ada, browser }) => {
  const wrong = await watch(ada);
  await signIn(ada, account('ann'));
  const list = async (page: Page, title: string, label: string) => {
    await go(page, 'Watchlist');
    await page.getByLabel('Add a movie or show').fill(title);
    await page.getByRole('button', { name: 'Search' }).click();
    await page.getByRole('button', { name: `Add ${label} to your watchlist` }).click();
    await expect(page.getByText(/^On your watchlist: /)).toBeVisible();
  };
  await list(ada, 'one piece', 'One Piece (Show, 2023)');
  await list(ada, 'casino royale', 'Casino Royale (Movie, 2006)');

  // The page says what is shared before there is a link.
  await go(ada, 'Partner');
  await expect(ada.getByText('everything you marked as watched')).toBeVisible();
  await accessible(ada);
  await ada.getByRole('button', { name: 'Make an invite link' }).click();
  const link = await ada.getByLabel('Send this link').inputValue();
  expect(new URL(link).pathname).toBe('/invite');
  await accessible(ada);

  // Bob opens it signed out, and comes back to it after signing in.
  const context = await browser.newContext({ ...test.info().project.use });
  const bob = await context.newPage();
  const wrongForBob = await watch(bob);
  await playTenant(bob, account('ben'));
  await bob.goto(link);
  await expect(bob.getByText('Someone invited you to share watchlists.')).toBeVisible();
  await bob.getByRole('main').getByRole('button', { name: 'Sign in with jimhillr' }).click();
  await agree(bob);
  await expect(bob.getByText('everything you marked as watched')).toBeVisible();
  await accessible(bob);
  await bob.getByRole('button', { name: 'Accept and share' }).click();
  await expect(bob).toHaveURL('/partner');

  // One tap puts her title on his list, and his list says both have it.
  await bob.getByRole('button', { name: 'Add One Piece (Show, 2023) to your watchlist' }).click();
  await expect(row(bob, 'One Piece', 'On your list')).toBeVisible();
  await accessible(bob);
  await go(bob, 'Watchlist');
  await expect(row(bob, 'One Piece', 'On both lists')).toBeVisible();

  // She suggests the film, and he sees the count on any page.
  await go(ada, 'Watchlist');
  await ada.getByRole('button', { name: 'On both lists' }).click();
  await expect(ada.getByRole('link', { name: 'Casino Royale' })).toBeHidden();
  await ada.getByRole('button', { name: 'On both lists' }).click();
  await ada.getByRole('link', { name: 'Casino Royale' }).click();
  await ada.getByRole('button', { name: 'Suggest to your partner' }).click();
  await expect(ada.getByText("they haven't answered yet")).toBeVisible();
  await accessible(ada);
  await go(bob, 'Up next');
  await bob.getByRole('link', { name: 'Partner , 1 suggestion waiting' }).click();
  await bob.getByRole('button', { name: 'Accept Casino Royale' }).click();
  await expect(bob.getByText('On your watchlist: Casino Royale.')).toBeVisible();
  await expect(bob.getByText('1 suggestion waiting')).toBeHidden();

  // Either marks it together-only, and a tick then asks first.
  await bob.getByRole('region', { name: 'Their watchlist' }).getByRole('link', { name: 'Casino Royale' }).click();
  await bob.getByRole('button', { name: 'Keep to watch together' }).click();
  await expect(bob.getByText('Together only', { exact: true })).toBeVisible();
  const tick = bob.getByRole('checkbox', { name: 'I watched Casino Royale' });
  await tick.click();
  const question = bob.getByRole('alertdialog');
  await expect(question).toContainText('Your partner will see that you did.');
  await expect(question.getByRole('button', { name: 'Cancel' })).toBeFocused();
  await accessible(bob);
  await question.getByRole('button', { name: 'Cancel' }).click();
  await expect(tick).not.toBeChecked();
  await tick.click();
  await question.getByRole('button', { name: 'Mark it anyway' }).click();
  await expect(tick).toBeChecked();
  await go(ada, 'Watchlist');
  await expect(row(ada, 'Casino Royale', 'Your partner went ahead on ')).toBeVisible();
  await accessible(ada);

  expect(wrongForBob).toEqual([]);

  // Ending it is one tap and a confirm, and stops at once.
  await go(ada, 'Partner');
  await ada.getByRole('button', { name: 'End sharing' }).click();
  await ada.getByRole('button', { name: 'End sharing now' }).click();
  await expect(ada.getByRole('button', { name: 'Make an invite link' })).toBeVisible();
  await go(bob, 'Partner');
  await expect(bob.getByRole('button', { name: 'Make an invite link' })).toBeVisible();
  await go(bob, 'Watchlist');
  await expect(bob.getByRole('link', { name: 'One Piece' })).toBeVisible();
  await context.close();
  expect(wrong).toEqual([]);
});

test('what they agree to comes first, and the data is theirs to take and delete', { tag: '@eval:own-data-in-a-browser' }, async ({ page }) => {
  const wrong = await watch(page);
  await playTenant(page, account('dee'));
  await page.goto('/');
  await page.getByRole('main').getByRole('button', { name: 'Sign in with jimhillr' }).click();
  await expect(page.getByRole('heading', { name: 'Before you start' })).toBeVisible();
  await accessible(page);
  // Account opens all the same.
  await go(page, 'Account');
  await expect(page.getByRole('heading', { name: 'Account', level: 1 })).toBeVisible();
  await go(page, 'Watchlist');
  await agree(page);
  await page.getByLabel('Add a movie or show').fill('casino royale');
  await page.getByRole('button', { name: 'Search' }).click();
  await page.getByRole('button', { name: 'Add Casino Royale (Movie, 2006) to your watchlist' }).click();
  await expect(page.getByText('On your watchlist: Casino Royale.')).toBeVisible();

  await go(page, 'Account');
  const saving = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Download my data' }).click();
  const file = await saving;
  expect(file.suggestedFilename()).toBe('cued-data.json');
  const data = JSON.parse(readFileSync(await file.path(), 'utf8'));
  expect(data.watchlist[0].title).toBe('Casino Royale');
  await expect(page.getByText('Downloaded as cued-data.json.')).toBeVisible();

  await page.getByRole('button', { name: 'Delete my account' }).click();
  await expect(page.getByText('that ends now for both of you')).toBeVisible();
  await accessible(page);
  await page.getByRole('button', { name: 'Delete my account' }).click();
  await expect(page.getByRole('heading', { name: 'This account is deleted' })).toBeVisible();
  await accessible(page);
  await page.getByRole('button', { name: 'Keep my account' }).click();
  await go(page, 'Watchlist');
  await expect(page.getByRole('link', { name: 'Casino Royale' })).toBeVisible();
  expect(wrong).toEqual([]);
});

test('help needs no sign-in, and sends only on Send', async ({ page }) => {
  const wrong = await watch(page);
  await page.goto('/help#how-up-next-works');
  await expect(page.getByRole('heading', { name: 'How Up next works' })).toBeInViewport();
  await accessible(page);
  await page.getByRole('button', { name: 'Send feedback' }).click();
  await accessible(page);
  await page.getByRole('radio', { name: 'Sharing with a partner' }).check();
  await page.getByRole('button', { name: /^Send/ }).click();
  await expect(page.getByText(/thank you/i)).toBeVisible();
  await page.goto('/help');
  await page.getByRole('button', { name: 'Ask for help' }).click();
  await accessible(page);
  await page.goto('/support/00112233445566778899aabbccddeeff#00112233445566778899aabbccddeeff');
  await expect(page.getByRole('heading', { name: 'Your question' })).toBeVisible();
  expect(wrong).toEqual([]);
});

test('the inbox is only for the owner', async ({ page }) => {
  await signIn(page, account('eli'), '/inbox');
  await expect(page.getByRole('heading', { name: 'Inbox', level: 1 })).toBeVisible();
  await expect(page.getByRole('main')).toContainText('Only the people who answer support can see this.');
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
