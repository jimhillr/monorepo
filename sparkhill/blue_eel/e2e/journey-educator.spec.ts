import { expect, test } from './csp';
import { ManageWorker, missingTools } from './manage-worker';
import { TestTenant } from './test-tenant';
import { AUDIENCE, connect } from './worker-sign-in';

/**
 * The educator's journey (sparkhill decision 0008 items 6 and 12), against
 * the real API Worker as journey-guardian.spec.ts runs it: a teacher makes
 * an account from the landing page, picks "I teach", sets up their class,
 * makes a program, tries it and gets its practice link, before any family
 * is linked. A guardian who also teaches then sets that program on their
 * own learner, and the session form starts from it (decision 0002 item 7).
 */

/** Blue Eel's own origin, the only one the tenant's token endpoint answers here. */
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;

let worker: ManageWorker | undefined;
let tenant: TestTenant | undefined;

test.beforeAll(async ({ baseURL }, testInfo) => {
  test.skip(testInfo.project.name !== 'chromium', 'runs once, in the chromium project');
  const missing = missingTools();
  if (missing.length > 0) {
    if (process.env.CI) throw new Error(`the educator journey needs ${missing.join(' and ')}`);
    test.skip(true, `needs ${missing.join(' and ')}; PR CI runs it`);
  }
  testInfo.setTimeout(15 * 60 * 1000);
  tenant = await TestTenant.start();
  worker = await ManageWorker.start(new URL(baseURL!).origin, {
    LEARNER_SHARING: 'off',
    GUARDIAN_SIGN_UP: 'on',
    AUTH0_ISSUER: tenant.issuer,
    AUTH0_AUDIENCE: AUDIENCE,
  });
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

test('a teacher makes an account, sets up their class, makes a program and shares it as a link @eval:educator-journey', async ({ page, context }) => {
  await connect(page, tenant!, worker!, 'teacher', ORIGIN);

  await page.goto('/');
  await page.getByRole('link', { name: 'Create a free account' }).click();
  await page.getByRole('button', { name: 'Sign in or create an account' }).click();
  await expect(page).toHaveURL(/\/welcome$/);
  await page.getByRole('button', { name: /I teach/ }).click();
  await expect(page).toHaveURL(/\/class$/);

  // Set up your class: about you first.
  const setUp = page.getByRole('region', { name: 'Set up your class' });
  await expect(setUp).toContainText('Step 1 of 3: About you');
  await setUp.getByLabel('What year were you born?').fill('1979');
  await setUp.getByRole('button', { name: 'Agree and continue' }).click();

  // Then make a program, before any family is linked.
  const programs = page.getByRole('region', { name: 'Set up your class' });
  await expect(programs).toContainText('Step 1 of 3, about you: done.');
  const form = page.getByRole('form', { name: 'Step 2 of 3: Make a program' });
  await form.getByLabel('Name').fill('Week 1');
  await form.getByLabel('Letters and words').fill('b, d');
  await form.getByLabel('Technique').selectOption('Freeform');
  await form.getByRole('button', { name: 'Make the program' }).click();
  await expect(page.getByRole('heading', { name: 'Your programs' })).toBeVisible();
  // The form is empty again for the next program.
  await expect(page.getByRole('form', { name: 'Make a program' }).getByLabel('Name')).toHaveValue('');
  const card = page.locator('.program-card', { hasText: 'Week 1' });
  await expect(card).toContainText('b, d, with Freeform.');
  expect(
    worker!.query("SELECT name, practice, technique FROM blue_eel_programs WHERE owner_sub = 'test|teacher'"),
  ).toEqual([{ name: 'Week 1', practice: 'b,d', technique: 'Freeform' }]);

  // Share it as a link: the letters and technique only, no name.
  await card.getByText('Share it as a link').click();
  const link = await card.getByRole('textbox', { name: 'The link for Week 1' }).inputValue();
  expect(link).toBe(`${ORIGIN}/letter?practice=b,d&tech=Freeform`);

  // Try it here, in a new tab, so this one stays signed in.
  const [tab] = await Promise.all([
    context.waitForEvent('page'),
    card.getByRole('link', { name: 'Try it here: Week 1' }).click(),
  ]);
  await tab.waitForLoadState();
  await expect(tab).toHaveURL(/\/letter\?practice=b,d&tech=Freeform$/);
  await tab.getByRole('button', { name: 'Start' }).click();
  await expect(tab.getByText('Try', { exact: false }).first()).toBeVisible();
  await tab.close();

  // My class's empty state hands out the invitation; sharing is off here.
  await expect(page.getByRole('heading', { name: 'Your class' })).toBeVisible();
  await expect(page.locator('.class-empty')).toContainText('Make your invitation below');
  await expect(page.locator('.class-invite-later')).toContainText("Inviting families isn't open yet");
});

test('a guardian who teaches sets their learner a program and the session starts from it @eval:program-fills-session', async ({ page }) => {
  await connect(page, tenant!, worker!, 'parent', ORIGIN);
  await page.goto('/');
  await page.getByRole('link', { name: 'Create a free account' }).click();
  await page.getByRole('button', { name: 'Sign in or create an account' }).click();
  await page.getByRole('button', { name: /I'm a parent or guardian/ }).click();
  const setUp = page.getByRole('region', { name: 'Set up your family' });
  await setUp.getByLabel('What year were you born?').fill('1984');
  await setUp.getByRole('button', { name: 'Agree and continue' }).click();
  await setUp.getByLabel('Nickname').fill('Robin');
  await setUp.getByLabel(/Otter/).check();
  await setUp.getByRole('button', { name: 'Add learner' }).click();
  await expect(setUp).toContainText('Robin is added.');

  // The same adult also teaches: Add a role, then My class.
  await page.locator('.actor-chip').click();
  await page.getByRole('link', { name: 'Add a role' }).click();
  await expect(page).toHaveURL(/\/welcome$/);
  await page.getByRole('button', { name: /I teach/ }).click();
  await expect(page).toHaveURL(/\/class$/);
  // They already said they are an adult: the year isn't asked twice.
  await expect(page.getByText('You already confirmed you are an adult')).toBeVisible();
  await expect(page.getByLabel('What year were you born?')).toHaveCount(0);
  await page.getByRole('button', { name: 'Agree and continue' }).click();
  const form = page.getByRole('form', { name: 'Step 2 of 3: Make a program' });
  await form.getByLabel('Name').fill('At home');
  await form.getByLabel('Letters and words').fill('p q');
  await form.getByRole('button', { name: 'Make the program' }).click();
  const robin = page.locator('.class-learner', { hasText: 'Robin' });
  await expect(robin).toContainText("Your learner. Practicing: Blue Eel's usual course.");
  await robin.getByLabel('Program for Robin').selectOption({ label: 'At home' });
  await expect(robin).toContainText('Practicing: At home.');

  // The session form starts from Robin's program.
  await page.locator('.actor-chip').click();
  await page.getByRole('button', { name: 'Switch to Guardian' }).click();
  await page.getByRole('link', { name: 'My learners' }).first().click();
  await expect(page).toHaveURL(/\/learners$/);
  await page.getByRole('button', { name: "Start Robin's session" }).click();
  await expect(page).toHaveURL(/\/session$/);
  const start = page.getByRole('region', { name: 'Start a session' });
  await expect(start).toContainText('Their program: At home.');
  await expect(start.getByLabel('Sequence')).toHaveValue('p, q');
  await expect(start.getByRole('radio', { name: 'Letters', exact: true })).toBeChecked();
});
