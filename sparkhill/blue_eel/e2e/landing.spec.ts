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
  await page.getByRole('button', { name: 'Create an account' }).click();
  await expect.poll(() => hints).toEqual(['signup']);
  await page.goto('/sign-in');
  await page.getByRole('button', { name: 'Sign in or create an account' }).click();
  await expect.poll(() => hints).toEqual(['signup', null]);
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
