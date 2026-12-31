import { expect, test, type Page } from './csp';
import { labPage, mockExpert, openLab, signInAsExpert } from './expert';
import { goToView, openLeftBar, openSettings, settingsPage } from './settings-panel';

/**
 * An expert's and the admin's views (sparkhill decision 0007, phase 3):
 * each experts' page is a view in the left bar with its own address, and
 * the experts' modes moved from Practice settings to the expert's Practice
 * lab, where an expert tries them and makes a setup link.
 */

const EXPERT_VIEWS = [
  'Questions',
  'Learners shared with me',
  'Tracings',
  'Feedback',
  'Letters',
  'Contact sheets',
  'Setup links',
  'Practice lab',
];

/** The names of the views in the left bar, in order; a phone's drawer closes again after. */
async function viewNames(page: Page): Promise<string[]> {
  await openLeftBar(page);
  const names = await page.getByRole('navigation', { name: 'Views' }).locator('.menu-item-name').allTextContents();
  const drawer = page.getByRole('dialog', { name: 'Menu' });
  if (await drawer.isVisible()) {
    await page.keyboard.press('Escape');
    await expect(drawer).toBeHidden();
  }
  return names;
}

test('an expert gets their own views and starts on Start here', async ({ page }) => {
  await page.goto('/');
  await signInAsExpert(page);
  await expect(page).toHaveURL(/\/start-here$/);
  // The chip names them by the email Auth0 verified: the one sign-in reads no ID token.
  await expect(page.locator('.actor-name')).toHaveText('ana@example.com');
  expect(await viewNames(page)).toEqual(['Start here', ...EXPERT_VIEWS, 'Help', 'Ask for help', 'Send feedback', 'Privacy', 'Sign out']);

  // Each view has its own address, so Back works.
  await goToView(page, /Contact sheets/);
  await expect(page).toHaveURL(/\/contact-sheets$/);
  await expect(page.getByRole('heading', { level: 1, name: 'Contact sheets' })).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL(/\/start-here$/);
});

test('an expert hides Start here and brings it back @req:SPRK-026 @eval:start-here-stays-until-hidden', async ({ page }) => {
  await page.goto('/');
  await signInAsExpert(page);
  await expect(page).toHaveURL(/\/start-here$/);
  await page.getByRole('button', { name: 'Hide Start here' }).click();
  await expect(page.getByRole('status')).toContainText('Start here is hidden');
  expect(await viewNames(page)).toEqual([...EXPERT_VIEWS, 'Help', 'Ask for help', 'Send feedback', 'Privacy', 'Sign out']);

  // Hidden at the next sign-in on this device too: Questions comes first.
  await page.goto('/');
  await signInAsExpert(page);
  await expect(page).toHaveURL(/\/questions$/);
  expect(await viewNames(page)).toEqual([...EXPERT_VIEWS, 'Help', 'Ask for help', 'Send feedback', 'Privacy', 'Sign out']);

  // Its address still opens it, where it goes back in the left bar.
  await page.evaluate(() => {
    history.pushState(history.state, '', '/start-here');
    window.dispatchEvent(new PopStateEvent('popstate', { state: history.state }));
  });
  await page.getByRole('button', { name: 'Keep Start here in the left bar' }).click();
  await expect(page.getByRole('button', { name: 'Hide Start here' })).toBeVisible();
  expect((await viewNames(page))[0]).toBe('Start here');
});

test('the admin starts on Inbox, which says how many wait and opens each inbox', async ({ page }) => {
  await page.goto('/');
  await signInAsExpert(page, { admin: true });
  await expect(page).toHaveURL(/\/admin$/);
  const inbox = page.getByRole('main').getByRole('list');
  await expect(inbox.getByRole('listitem').filter({ hasText: 'Support requests' })).toContainText('1 waiting');
  await expect(inbox.getByRole('listitem').filter({ hasText: 'Access requests' })).toContainText('2 waiting');
  await expect(inbox.getByRole('listitem').filter({ hasText: "Experts' answers" })).toContainText('3 waiting');
  await expect(inbox.getByRole('listitem').filter({ hasText: "Experts' notes" })).toContainText('Nothing waiting');
  await expect(inbox.getByRole('listitem').filter({ hasText: 'What people sent about the app' })).toContainText('4 new');
  expect(await viewNames(page)).toEqual(['Inbox', 'Experts', 'Usage', 'Flags', 'Agent access', 'Support', "People's feedback", ...EXPERT_VIEWS, 'Help', 'Ask for help', 'Send feedback', 'Privacy', 'Sign out']);

  // Opening one keeps them signed in, and Back returns to the Inbox.
  await inbox.getByRole('link', { name: /^Access requests/ }).click();
  await expect(page).toHaveURL(/\/experts$/);
  await expect(page.getByRole('heading', { name: 'People and access' })).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL(/\/admin$/);
});

/**
 * The names of the left bar's views drawn as the one open now: the stripe
 * down the left edge (app.css). The pointer moves off first, since a hovered
 * view gets a background of its own, and a phone's drawer closes again after.
 */
async function markedViews(page: Page): Promise<string[]> {
  await openLeftBar(page);
  await page.mouse.move(0, 0);
  const items = page.getByRole('navigation', { name: 'Views' }).locator('a.menu-item');
  const marked = await items.evaluateAll(links =>
    links
      .filter(link => getComputedStyle(link).boxShadow.includes('inset'))
      .map(link => link.querySelector('.menu-item-name')?.textContent ?? ''),
  );
  const drawer = page.getByRole('dialog', { name: 'Menu' });
  if (await drawer.isVisible()) {
    await page.keyboard.press('Escape');
    await expect(drawer).toBeHidden();
  }
  return marked;
}

test('the left bar marks only the view open now as the admin moves between views', async ({ page }) => {
  await page.goto('/');
  await signInAsExpert(page, { admin: true });
  await expect(page).toHaveURL(/\/admin$/);
  expect(await markedViews(page)).toEqual(['Inbox']);
  await goToView(page, /^Flags/);
  await expect(page).toHaveURL(/\/flags$/);
  expect(await markedViews(page)).toEqual(['Flags']);
  await goToView(page, /^Tracings/);
  await expect(page).toHaveURL(/\/tracings$/);
  expect(await markedViews(page)).toEqual(['Tracings']);
});

test('a guest no longer sees the experts\' modes, and an expert finds them in the Practice lab @req:SPRK-010 @eval:menu-and-settings-in-the-browser', async ({ page }) => {
  await page.goto('/letter');
  const panel = await openSettings(page);
  await expect(panel.getByLabel('Technique')).toBeVisible();
  await expect(panel.getByRole('group', { name: 'For domain experts' })).toHaveCount(0);
  await expect(panel.locator('select[name="tracing-check"]')).toHaveCount(0);
  // A guest sees where sharing with an expert is.
  await expect(panel.getByRole('region', { name: 'Share with an expert' })).toBeVisible();

  await signInAsExpert(page);
  const lab = await openLab(page);
  const experts = lab.getByRole('group', { name: 'For domain experts' });
  await expect(experts.getByLabel('Check')).toHaveValue('points');
  await expect(experts.getByLabel('While drawing')).toHaveValue('off');
  await expect(experts.getByLabel('Font')).toHaveValue('system');
  await expect(experts.locator('select[name="practice-screen"]')).toHaveValue('canvas');
});

test('an expert tries a mode from the lab on the practice page', async ({ page }) => {
  await page.goto('/');
  await signInAsExpert(page);
  const lab = await openLab(page);
  await lab.getByLabel('Check').selectOption('compare');
  await lab.getByRole('button', { name: 'Save and try it' }).click();
  await expect(page).toHaveURL(/\/letter$/);
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('region', { name: 'Both checks' })).toBeVisible();

  // Kept on the device for the learner practicing here.
  await openLab(page);
  await expect(labPage(page).getByLabel('Check')).toHaveValue('compare');
});

test('the lab makes a setup link with the modes it shows', async ({ page }) => {
  await page.goto('/');
  await signInAsExpert(page);
  const lab = await openLab(page);
  await lab.getByLabel('Check').selectOption('curves');
  await lab.locator('select[name="letters"]').selectOption('v1');
  await lab.getByRole('button', { name: 'Make a setup link with these' }).click();
  await expect(page).toHaveURL(/\/setup-links$/);
  const link = page.locator('.setup-link-text');
  await expect(link).toContainText('tracing-check=curves');
  await expect(link).toContainText('letters=v1');
  await expect(page.getByRole('img', { name: 'QR code of the setup link' })).toBeVisible();
  // Nothing was saved on this device: only Save does that.
  await goToView(page, /Practice lab/);
  await expect(labPage(page).getByLabel('Check')).toHaveValue('points');
});

test('an expert\'s view opened while signed out says what it is for, and signing in comes back to it', async ({ page }) => {
  await mockExpert(page);
  await page.goto('/practice-lab');
  const main = page.getByRole('main');
  await expect(main.getByRole('heading', { name: 'Practice lab' })).toBeVisible();
  await expect(main).toContainText("try the experts' modes on this device");
  await expect(page.getByRole('group', { name: 'For domain experts' })).toHaveCount(0);
  await expect(settingsPage(page)).toHaveCount(0);
  // The one sign-in, then back to this page (sparkhill decision 0008 item 9).
  await main.getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page).toHaveURL(/\/practice-lab$/);
  await expect(page.locator('.actor-role')).toHaveText('Expert');
  await expect(page.getByRole('group', { name: 'For domain experts' })).toBeVisible();
});

// A 390 px phone (an iPhone 13) and a 1280 px desktop, where the Setup
// links page once ran 839 px and 209 px past the right edge.
for (const width of [390, 1280]) {
  test.describe(`${width} px wide`, () => {
    test.use({ viewport: { width, height: 844 } });

    test('every expert view fits the screen, and its selects are big enough to tap', async ({ page }) => {
      await page.goto('/');
      await signInAsExpert(page, { admin: true });
      for (const view of ['Inbox', 'Experts', 'Usage', 'Flags', 'Agent access', ...EXPERT_VIEWS]) {
        await goToView(page, new RegExp(`^${view}`));
        // The view draws its heading, or says the (mocked, empty) server failed.
        const main = page.getByRole('main').first();
        await expect(main.getByRole('heading').or(main.getByRole('alert')).first()).toBeVisible();
        // A select grows to its longest option; nothing may push the page past the edge.
        const overflow = await page.evaluate(
          () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
        );
        expect(overflow, `${view} runs past the right edge`).toBeLessThanOrEqual(0);
        const target = await page.evaluate(() =>
          parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--ds-target-min')),
        );
        for (const select of await page.locator('main select').all()) {
          const box = await select.boundingBox();
          expect(box?.height ?? 0, `a select in ${view} is too short to tap`).toBeGreaterThanOrEqual(target);
          expect((box?.x ?? 0) + (box?.width ?? 0), `a select in ${view} runs past the edge`).toBeLessThanOrEqual(width);
        }
      }
    });
  });
}
