import AxeBuilder from '@axe-core/playwright';
import { mockExpert, openPracticeNote, signInAsExpert } from './expert';
import { mock, startSession } from './learner-session';
import { goToView, openLeftBar, openSettings, settingsPage } from './settings-panel';
import { expect, test, type Page } from './csp';

/**
 * axe finds no serious or critical accessibility problem on any screen
 * (WEB-204 in standards/docs/web.md): home, each practice level before and
 * after Start, the menu, the settings panel, congratulations, privacy, the
 * wrong page, the signed-out guardian views, a learner's session, and an
 * expert's and the admin's views signed in with e2e/expert.ts's mock. Every screen also has
 * one main landmark at the top level, an h1 and headings in order: axe
 * rates those moderate, so they are failed by name.
 */

/** Page structure rules axe rates below serious, failed on any impact. */
const STRUCTURE = ['landmark-main-is-top-level', 'landmark-no-duplicate-main', 'page-has-heading-one', 'heading-order'];

/** Runs axe on the page as it is now and fails on serious or critical results. */
async function expectAccessible(page: Page, screen: string): Promise<void> {
  // The app draws after its wasm loads: wait for the screen's heading.
  await expect(page.getByRole('heading', { level: 1 }).first(), screen).toBeAttached();
  const results = await new AxeBuilder({ page })
    // SPRK-007 turns pinch zoom off on purpose, so tracing on a phone draws
    // instead of zooming, as on the live app.
    .disableRules(['meta-viewport'])
    .analyze();
  const bad = results.violations
    .filter((v) => v.impact === 'serious' || v.impact === 'critical' || STRUCTURE.includes(v.id))
    .map((v) => `${v.id}: ${v.nodes.map((n) => `${n.target.join(' ')} (${n.failureSummary ?? ''})`).join(', ')}`);
  expect(bad, screen).toEqual([]);
}

test('no serious accessibility problem on any screen @smoke @req:SPRK-007 @eval:no-serious-axe-findings', async ({ page }) => {
  await page.goto('/');
  await expectAccessible(page, 'home');

  // The left bar: a drawer behind the menu button on a phone, a rail on a
  // wide screen (sparkhill decision 0007).
  await openLeftBar(page);
  await expectAccessible(page, 'left bar');
  if (await page.getByRole('dialog', { name: 'Menu' }).isVisible()) await page.keyboard.press('Escape');

  await openSettings(page);
  await expect(settingsPage(page)).toBeVisible();
  await expectAccessible(page, 'practice settings');

  await page.getByRole('button', { name: /This device\s*Guest/ }).click();
  await expectAccessible(page, 'actor menu');

  for (const level of ['letter', 'word', 'capital']) {
    await page.goto(`/${level}`);
    await expectAccessible(page, `${level} before Start`);
    await page.getByRole('button', { name: 'Start' }).click();
    await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
    await expectAccessible(page, `${level} after Start`);
  }

  await page.goto('/congratulations');
  await expectAccessible(page, 'congratulations');

  // A sign-in that didn't finish (e2e/sign-in-stopped.spec.ts), once the
  // design system's sheets are in.
  await page.goto('/?state=not-ours&error=server_error');
  await expect(page.locator('.access-card')).toHaveCSS('display', 'grid');
  await expectAccessible(page, 'sign-in stopped');
  await page.goto('/privacy');
  await expectAccessible(page, 'privacy');
  await page.goto('/money');
  await expect(page.getByRole('heading', { level: 1, name: 'Where the money goes' })).toBeVisible();
  await expectAccessible(page, 'where the money goes');
  await page.goto('/help');
  await expect(page.getByRole('searchbox', { name: 'Search the help' })).toBeVisible();
  await expectAccessible(page, 'help');
  await page.goto('/join');
  await expect(page.getByLabel('The code you were given')).toBeVisible();
  await expectAccessible(page, 'invitation');
  await page.goto('/grown-ups');
  await expect(page.getByRole('table', { name: 'With and without an account' })).toBeVisible();
  await expectAccessible(page, 'what an account adds');
  await page.goto('/no-such-page');
  await expectAccessible(page, 'wrong page');
});

test('no serious accessibility problem on the signed-out guardian views @req:SPRK-007 @eval:no-serious-axe-findings', async ({ page }) => {
  for (const [path, heading] of [
    ['/sign-in', 'Sign in'],
    ['/session', 'Start a session'],
    ['/learners', 'My learners'],
    ['/data', 'Data'],
    ['/account', 'Your account'],
    ['/sharing', 'Sharing'],
  ]) {
    await page.goto(path);
    await expect(page.getByRole('heading', { level: 1, name: heading })).toBeVisible();
    await expectAccessible(page, path);
  }
});

test('no serious accessibility problem in a learner\'s session @req:SPRK-007 @eval:no-serious-axe-findings', async ({ page }) => {
  // A long nickname on a small phone, where the header is fullest.
  await page.setViewportSize({ width: 360, height: 740 });
  await mock(page, ['l-robin'], false, 'Christopher');
  await startSession(page, '15', 'Christopher');
  await expect(page.getByRole('timer')).toHaveText('15 minutes left');
  await expectAccessible(page, 'a learner before Start');
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
  await expectAccessible(page, 'a learner after Start');
});

/** The expert's views in the left bar, each with the h1 it opens on. */
const EXPERT_VIEWS: [RegExp, string][] = [
  [/^Questions/, 'Questions'],
  [/^Learners shared with me/, 'Learners shared with me'],
  [/^Tracings/, 'Tracings'],
  [/^Feedback/, 'Feedback'],
  [/^Letters/, 'Letters'],
  [/^Contact sheets/, 'Contact sheets'],
  [/^Setup links/, 'Setup links'],
  [/^Practice lab/, 'Practice lab'],
];

test('no serious accessibility problem on the experts\' views @req:SPRK-007 @eval:no-serious-axe-findings', async ({ page }) => {
  // Signed out, an expert's view says what it is for and asks them to sign in.
  await mockExpert(page);
  await page.goto('/practice-lab');
  await expect(page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true })).toBeVisible();
  await expectAccessible(page, 'expert sign-in');

  await page.goto('/');
  await signInAsExpert(page);
  await expect(page.getByRole('region', { name: 'Answer the open questions' })).toContainText('To do');
  await expectAccessible(page, 'Start here');

  await page.goto('/');
  await signInAsExpert(page, { admin: true });
  for (const [view, heading] of [
    [/^Inbox/, 'Inbox'] as [RegExp, string],
    [/^Experts/, 'People and access'] as [RegExp, string],
    [/^Flags/, 'Flags'] as [RegExp, string],
    [/^Agent access/, 'Agent access'] as [RegExp, string],
    [/^Support/, 'Support inbox'] as [RegExp, string],
    [/^People's feedback/, "People's feedback"] as [RegExp, string],
    ...EXPERT_VIEWS,
  ]) {
    await goToView(page, view);
    await expect(page.getByRole('heading', { level: 1, name: heading })).toBeVisible();
    // The (mocked, empty) lists finish loading before axe looks.
    await expect(page.getByRole('status').filter({ hasText: /^Loading/ })).toHaveCount(0);
    await expectAccessible(page, heading);
  }

  await openPracticeNote(page);
  await expectAccessible(page, 'note on this practice');
});
