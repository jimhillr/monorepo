import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page, type Request } from './csp';
import { goToView } from './settings-panel';

/**
 * Blue Eel's help desk (user feedback phase 6, src/help_desk.rs, SPRK-011):
 * Send feedback and Ask for help in the practice menu, and the page a
 * private support link opens. The tests the feedback crates left to the
 * first app that mounts the form (feedback/docs/user/README.md):
 *
 * - FDBK-001: no request until Send, and exactly one on Send.
 * - FDBK-002: the request body is the preview the form showed.
 * - FDBK-004: every request goes to the page's own origin, under Blue
 *   Eel's CSP (e2e/csp.ts fails any test the policy blocks).
 * - FDBK-008: axe, the keyboard alone and a 360 px wide screen.
 *
 * The dev server has no Worker, so the routes are answered here as the
 * Worker answers them (../blue_eel_manage_worker/src/help_desk.rs).
 */

const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;

/** The fields a feedback body may hold (FDBK-003): nothing about a learner. */
const FEEDBACK_FIELDS = ['product', 'build', 'page', 'topic', 'rating', 'note'];
/** The fields an Ask for help body may hold. */
const ASK_FIELDS = ['product', 'build', 'page', 'subject', 'question'];

// Test values, built at run time so the secret scan sees no key-shaped literal.
const twice = (half: string) => half + half;
const LINK = { id: twice('0123456789abcdef'), secret: twice('fedcba9876543210') };

/** Every request the page makes from now on. */
function recordRequests(page: Page): Request[] {
  const requests: Request[] = [];
  page.on('request', (request) => requests.push(request));
  return requests;
}

/** Answers `path` on Blue Eel's own origin as the Worker would, keeping each body sent. */
async function answer(page: Page, path: string, status: number, body: string): Promise<string[]> {
  const sent: string[] = [];
  await page.route(`${ORIGIN}${path}`, async (route) => {
    sent.push(route.request().postData() ?? '');
    await route.fulfill({ status, headers: { 'content-type': 'application/json' }, body });
  });
  return sent;
}

/** Fails on any request to another origin (FDBK-004). */
function expectOnlyOwnOrigin(requests: Request[]): void {
  const elsewhere = requests.map((r) => r.url()).filter((url) => !url.startsWith('data:') && new URL(url).origin !== ORIGIN);
  expect(elsewhere).toEqual([]);
}

/** Runs axe and fails on serious or critical results, as axe.spec.ts does. */
async function expectAccessible(page: Page, screen: string): Promise<void> {
  const results = await new AxeBuilder({ page }).disableRules(['meta-viewport']).analyze();
  const bad = results.violations
    .filter((v) => v.impact === 'serious' || v.impact === 'critical' || v.id === 'page-has-heading-one' || v.id === 'heading-order')
    .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`);
  expect(bad, screen).toEqual([]);
}

test('Send feedback sends nothing until Send, then exactly what it showed @req:SPRK-011 @req:FDBK-001 @req:FDBK-002 @req:FDBK-004 @eval:send-feedback-sends-what-it-shows', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  const sent = await answer(page, '/api/feedback', 202, '"thank you"');
  await page.goto('/letter');
  await expect(page.locator('main#content')).toBeVisible();
  const requests = recordRequests(page);

  await goToView(page, /^Send feedback/);
  await expect(page).toHaveURL(/\/send-feedback$/);
  await expect(page.getByRole('heading', { level: 1, name: 'Tell Blue Eel what you think' })).toBeVisible();
  await page.getByRole('radio', { name: 'The letters and words' }).check();
  await page.getByRole('radio', { name: '4 out of 5' }).check();
  await page.getByLabel('Anything to add? (optional)', { exact: true }).fill('The b is hard. Write to me at grown.up@example.com');
  const preview = (await page.locator('pre.feedback-body').textContent()) ?? '';
  expect(sent).toEqual([]);

  await page.getByRole('button', { name: 'Send', exact: true }).click();
  await expect(page.getByRole('status').filter({ hasText: 'Thank you. Your feedback was sent.' })).toBeVisible();
  expect(sent).toEqual([preview]);
  const body = JSON.parse(preview);
  expect(Object.keys(body).every((key) => FEEDBACK_FIELDS.includes(key)), preview).toBe(true);
  expect(body).toMatchObject({ product: 'blue-eel', page: '/letter', topic: 'letters', rating: 4 });
  expect(body.note).toContain('[email]');
  expect(body.note).not.toContain('example.com');
  expectOnlyOwnOrigin(requests);
});

test('Ask for help gives a private link that shows the answer @req:SPRK-011 @req:FDBK-001 @req:FDBK-002 @req:FDBK-004 @req:FDBK-010 @eval:ask-for-help-private-link', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  const asked = await answer(page, '/api/support', 201, JSON.stringify(LINK));
  const read = await answer(
    page,
    '/api/support/read',
    200,
    JSON.stringify({
      id: LINK.id,
      subject: 'using',
      page: '/help',
      question: 'How do I start a session?',
      asked_at: '2026-12-23T06:00:00Z',
      state: 'answered',
      replies: [{ request: LINK.id, at: '2026-12-23T07:00:00Z', from: 'staff', text: 'Sign in, then Start a session.' }],
    }),
  );
  await page.goto('/help');
  await expect(page.getByRole('heading', { level: 1, name: 'Help' })).toBeVisible();
  const requests = recordRequests(page);

  await goToView(page, /^Ask for help/);
  await expect(page).toHaveURL(/\/ask$/);
  await page.getByRole('radio', { name: 'Using Blue Eel' }).check();
  await page.getByLabel('Your question', { exact: true }).fill('How do I start a session?');
  const preview = (await page.locator('pre.feedback-body').textContent()) ?? '';
  expect(asked).toEqual([]);
  await page.getByRole('button', { name: 'Send', exact: true }).click();
  const link = page.locator('.support-link a');
  await expect(link).toHaveAttribute('href', `/support/${LINK.id}#${LINK.secret}`);
  expect(asked).toEqual([preview]);
  const body = JSON.parse(preview);
  expect(Object.keys(body).every((key) => ASK_FIELDS.includes(key)), preview).toBe(true);
  expect(body).toMatchObject({ product: 'blue-eel', page: '/help', subject: 'using' });
  // This browser keeps the link under Your questions.
  await expect(page.getByRole('heading', { level: 2, name: 'Your questions' })).toBeVisible();

  await link.click();
  await expect(page).toHaveURL(new RegExp(`/support/${LINK.id}#${LINK.secret}$`));
  await expect(page.getByRole('heading', { level: 1, name: 'Your question to Blue Eel' })).toBeVisible();
  await expect(page.getByText('Sign in, then Start a session.')).toBeVisible();
  expect(read).toHaveLength(1);
  expectOnlyOwnOrigin(requests);
});

test('the help desk works by keyboard, fits a phone and passes axe @req:SPRK-011 @req:FDBK-008 @eval:help-desk-accessible', async ({ page }) => {
  const sent = await answer(page, '/api/feedback', 202, '"thank you"');
  await page.setViewportSize({ width: 360, height: 740 });
  await page.goto('/send-feedback');
  await expect(page.getByRole('heading', { level: 1, name: 'Tell Blue Eel what you think' })).toBeVisible();
  await expectAccessible(page, 'send feedback');
  // Nothing is wider than the screen.
  const wide = await page.evaluate(() => document.documentElement.scrollWidth);
  expect(wide).toBeLessThanOrEqual(360);

  // The keyboard alone: focus the first topic, pick it, then Tab to Send.
  await page.getByRole('radio', { name: 'The letters and words' }).focus();
  await page.keyboard.press('Space');
  await expect(page.getByRole('radio', { name: 'The letters and words' })).toBeChecked();
  const send = page.getByRole('button', { name: 'Send', exact: true });
  for (let i = 0; i < 20 && !(await send.evaluate((el) => el === document.activeElement)); i++) {
    await page.keyboard.press('Tab');
  }
  await expect(send).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('status').filter({ hasText: 'Thank you. Your feedback was sent.' })).toBeVisible();
  expect(sent).toHaveLength(1);

  await page.goto('/ask');
  await expect(page.getByRole('heading', { level: 1, name: 'Get help with Blue Eel' })).toBeVisible();
  await expectAccessible(page, 'ask for help');
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);

  await page.goto(`/support/${LINK.id}#${LINK.secret}`);
  await expect(page.getByRole('heading', { level: 1, name: 'Your question to Blue Eel' })).toBeVisible();
  await expectAccessible(page, 'private link');
});
