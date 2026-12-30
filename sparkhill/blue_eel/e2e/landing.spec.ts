import { TURNED_AWAY, answerAge, createAccount } from './age';
import { expect, test } from './csp';
import { goToView } from './settings-panel';

/**
 * The landing page's invitations to grown-ups and its signed-out notes
 * (sparkhill decision 0008 items 2, 9 and 10). The visitor's whole
 * journey is journey-visitor.spec.ts.
 */

test('a guest\'s left bar and the landing page lead to what an account adds @req:SPRK-001 @eval:begin-opens-the-letter-level', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('link', { name: 'Create a free account' }).click();
  await expect(page).toHaveURL(/\/create-account$/);

  await page.goto('/letter');
  // The left bar is the rail on a wide screen and the menu on a phone.
  await goToView(page, /What an account adds/);
  await expect(page).toHaveURL(/\/grown-ups$/);
  await expect(page.getByRole('heading', { level: 1, name: 'What an account adds' })).toBeVisible();
  const table = page.getByRole('table', { name: 'With and without an account' });
  await expect(table.getByRole('row', { name: /Practice the whole course/ })).toContainText('Yes');
  await expect(page.getByRole('link', { name: 'Create a free account' })).toHaveAttribute('href', '/create-account');
  await expect(page.getByRole('link', { name: 'Privacy', exact: true }).first()).toBeVisible();
});

test('Create a free account opens the sign-up form, and Sign in the log-in form @req:SPRK-001 @eval:begin-opens-the-letter-level', async ({ page }) => {
  const hints: (string | null)[] = [];
  await page.route('https://account.jimhillr.com/authorize**', async (route) => {
    hints.push(new URL(route.request().url()).searchParams.get('screen_hint'));
    await route.fulfill({ status: 200, contentType: 'text/html', body: 'Auth0' });
  });
  await page.goto('/');
  await page.getByRole('link', { name: 'Create a free account' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Create a free account' })).toBeVisible();
  await answerAge(page, 1984, 'Create an account');
  await expect.poll(() => hints).toEqual(['signup']);
  await page.goto('/sign-in');
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect.poll(() => hints).toEqual(['signup', null]);
});

test('someone under 18 is turned away before the sign-up form, and a reload changes nothing @eval:under-18-turned-away', async ({ page }) => {
  let left = 0;
  await page.route('https://account.jimhillr.com/**', async (route) => {
    left += 1;
    await route.fulfill({ status: 200, contentType: 'text/html', body: 'Auth0' });
  });
  const year = new Date().getUTCFullYear() - 10;
  const sent: string[] = [];
  page.on('request', (r) => sent.push(`${r.url()} ${r.postData() ?? ''}`));
  await createAccount(page, year);
  const no = page.getByRole('status').filter({ hasText: TURNED_AWAY });
  await expect(no).toBeVisible();
  await expect(page.getByLabel('What year were you born?')).toHaveCount(0);
  // The same day, neither a reload nor the page again asks another time.
  await page.reload();
  await expect(no).toBeVisible();
  await page.goto('/create-account');
  await expect(no).toBeVisible();
  // Nobody reached Auth0, and the year is nowhere: not sent, not kept.
  expect(left).toBe(0);
  expect(sent.filter((r) => r.includes(String(year)))).toEqual([]);
  const kept = await page.evaluate(() => ({ local: { ...localStorage }, tab: { ...sessionStorage } }));
  expect(Object.keys(kept.local)).toContain('blueeel.age_asked_again_at');
  expect(JSON.stringify(kept)).not.toContain(`"${year}"`);
  // Practice is still theirs.
  await no.getByRole('link', { name: 'Go practice' }).click();
  await expect(page.getByRole('link', { name: 'Try a letter' })).toBeVisible();

  // A day later they are asked again.
  await page.evaluate(() => localStorage.setItem('blueeel.age_asked_again_at', '1'));
  await page.goto('/create-account');
  await expect(page.getByLabel('What year were you born?')).toBeVisible();
});

test('the landing page says once that a learner session ended @req:SPRK-001 @eval:begin-opens-the-letter-level', async ({ page }) => {
  await page.goto('/privacy');
  // What the app notes in this tab as a session ends, before signing out.
  await page.evaluate(() => sessionStorage.setItem('blueeel.session_ended', '1'));
  await page.goto('/');
  const note = page.getByRole('status').filter({ hasText: 'This learner session is over.' });
  await expect(note).toBeVisible();
  await expect(note.getByRole('link', { name: 'sign in' })).toHaveAttribute('href', '/sign-in');
  await page.reload();
  await expect(page.getByRole('link', { name: 'Try a letter' })).toBeVisible();
  await expect(page.getByText('This learner session is over.')).toHaveCount(0);
});
