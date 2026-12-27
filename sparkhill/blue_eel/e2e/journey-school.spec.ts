import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from './csp';
import { LEARNER_NOTICE, SCHOOL_NOTICE, ManageWorker, missingTools } from './manage-worker';
import { goToView } from './settings-panel';
import { TestTenant } from './test-tenant';
import { trace } from './trace';
import { AUDIENCE, connect, signIn } from './worker-sign-in';

/**
 * A school's journey (sparkhill decision 0002 items 6 and 11, decision
 * 0006 item 10, rights phase 6), against the real API Worker as
 * journey-educator.spec.ts runs it, with the `school_accounts` flag on: a
 * teacher agrees to the school's terms and adds a school, a class and its
 * learners, prints the list that goes home, and hands out a code; the
 * learner's guardian claims them with it on /join; a second teacher joins
 * the school with a code and leaves it; and the first ends it, which
 * deletes the learner nobody claimed, from the tablet too, and leaves the
 * claimed one with their guardian.
 */

/** Blue Eel's own origin, the only one the tenant's token endpoint answers here. */
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;

let worker: ManageWorker | undefined;
let tenant: TestTenant | undefined;

test.beforeAll(async ({ baseURL }, testInfo) => {
  test.skip(testInfo.project.name !== 'chromium', 'runs once, in the chromium project');
  const missing = missingTools();
  if (missing.length > 0) {
    if (process.env.CI) throw new Error(`the school journey needs ${missing.join(' and ')}`);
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
  // As the admin's Flags page writes it (/flags).
  worker.execute(
    "INSERT INTO blue_eel_flag_states (flag, state, set_by, set_at) VALUES ('school_accounts', 'on', 'auth0|owner', 1797033600);",
  );
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

/** Makes an account for `name`, who teaches, and opens their My class. */
async function teacher(page: Page, name: string): Promise<void> {
  await connect(page, tenant!, worker!, name, ORIGIN);
  await signIn(page);
  await page.getByRole('button', { name: /I teach/ }).click();
  await page.getByLabel('What year were you born?').fill('1979');
  await page.getByRole('button', { name: 'Agree and continue' }).click();
  await expect(page.getByRole('region', { name: 'Your schools' })).toBeVisible();
}

/** Fails on any serious or critical axe finding, or headings out of order. */
async function expectAccessible(page: Page, screen: string): Promise<void> {
  const results = await new AxeBuilder({ page }).disableRules(['meta-viewport']).analyze();
  const bad = results.violations
    .filter((v) => v.impact === 'serious' || v.impact === 'critical' || v.id === 'heading-order')
    .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`);
  expect(bad, screen).toEqual([]);
}

test('a teacher adds a school, a family claims their child, and a second teacher joins and leaves @req:SPRK-007 @eval:school-journey', async ({ page, browser }) => {
  test.setTimeout(3 * 60 * 1000);
  await teacher(page, 'teacher');
  const schools = page.getByRole('region', { name: 'Your schools' });
  await expectAccessible(page, 'no school yet');

  // The terms and the list for families come before the school.
  const addSchool = schools.getByRole('form', { name: 'Add a school' });
  await expect(addSchool).toContainText('The school has authorized me');
  await expect(addSchool).toContainText("Your child's drawings: they stay on the tablet.");
  await addSchool.getByLabel("The school's name").fill('Hill School');
  await expect(addSchool.getByRole('button', { name: 'Add the school' })).toBeDisabled();
  await addSchool.getByLabel(/I agree to it for the school/).check();
  await addSchool.getByRole('button', { name: 'Add the school' }).click();
  await expect(schools).toContainText('Hill School is added. Now add a class.');

  // A class, in a school year.
  const school = schools.getByRole('article', { name: 'Hill School' });
  await expect(school).toContainText('You are its only teacher on Blue Eel.');
  const addClass = school.getByRole('form', { name: 'Add a class at Hill School' });
  await addClass.getByLabel("The class's name").fill('Room 4');
  await addClass.getByLabel('Its school year').fill('2026-27');
  await addClass.getByRole('button', { name: 'Add the class' }).click();
  const room = school.getByRole('region', { name: 'Room 4' });
  await expect(room).toBeVisible();
  await expect(school.getByRole('heading', { name: 'School year 2026-27' })).toBeVisible();

  // Two learners, one after the other: the form is ready for the next.
  const addLearner = room.getByRole('form', { name: 'Add a learner to Room 4' });
  await addLearner.getByLabel('Nickname').fill('Robin');
  await addLearner.getByLabel(/Otter/).check();
  await addLearner.getByRole('button', { name: 'Add the learner' }).click();
  await expect(room).toContainText('Robin is added.');
  await expect(addLearner.getByLabel('Nickname')).toHaveValue('');
  await addLearner.getByLabel('Nickname').fill('Sam');
  await addLearner.getByLabel(/Fox/).check();
  await addLearner.getByRole('button', { name: 'Add the learner' }).click();
  await expect(room).toContainText('Sam is added.');
  expect(worker!.query('SELECT nickname, avatar FROM blue_eel_learners ORDER BY nickname')).toEqual([
    { nickname: 'Robin', avatar: 'otter' },
    { nickname: 'Sam', avatar: 'fox' },
  ]);
  // They are in the class whose programs the teacher sets.
  await expect(page.locator('.class-learner', { hasText: 'Robin' })).toContainText('In your class at school.');

  // The list to send home prints alone, with nothing else on the paper.
  await page.evaluate(() => {
    window.print = () => document.body.setAttribute('data-printed', document.documentElement.getAttribute('data-print') ?? '');
  });
  await schools.getByRole('button', { name: 'Print the list' }).click();
  await expect(page.locator('body')).toHaveAttribute('data-printed', 'home-list');
  await page.emulateMedia({ media: 'print' });
  await expect(page.locator('.home-list')).toBeVisible();
  await expect(page.getByRole('heading', { level: 1, name: 'My class', includeHidden: true })).toBeHidden();
  // Nothing else takes room either: that would feed blank sheets.
  const spare = await page.evaluate(() => {
    const list = document.querySelector('.home-list')?.getBoundingClientRect();
    return document.documentElement.getBoundingClientRect().height - (list?.height ?? 0);
  });
  expect(spare).toBeLessThan(20);
  await page.emulateMedia({ media: 'screen' });
  await page.evaluate(() => window.dispatchEvent(new Event('afterprint')));
  await expect(page.getByRole('heading', { level: 1, name: 'My class' })).toBeVisible();

  // A code for Robin's family, shown once.
  await room.getByRole('button', { name: "Make a code for Robin's family" }).click();
  const code = room.getByRole('region', { name: "Code for Robin's family" });
  await expect(code.getByRole('img', { name: 'QR code of the link' })).toBeVisible();
  const link = new URL((await code.locator('.invitation-link').textContent()) ?? '');
  await expectAccessible(page, 'a school with a class and a code');

  // Robin's guardian opens the link, signs in and claims them.
  const family = await browser.newContext({ baseURL: ORIGIN });
  const home = await family.newPage();
  await connect(home, tenant!, worker!, 'parent', ORIGIN);
  await home.goto(`${link.pathname}${link.hash}`);
  await expect(home.getByRole('heading', { name: 'Claim your child from their class' })).toBeVisible();
  await home.getByRole('main').getByRole('button', { name: /^Sign in/ }).click();
  await home.getByLabel('What year were you born?').fill('1984');
  await home.getByRole('button', { name: 'Agree and continue' }).click();
  await home.getByRole('button', { name: /Accept/ }).click();
  await expect(home.locator('.learner-card', { hasText: 'Robin' })).toBeVisible();

  // A second teacher joins with a code from the first.
  await school.getByRole('button', { name: 'Invite another teacher to Hill School' }).click();
  const invite = school.getByRole('region', { name: 'Code for another teacher at Hill School' });
  const typed = (await invite.getByText(/^[2-9A-Z]{4}-[2-9A-Z]{4}-[2-9A-Z]{2}$/).textContent()) ?? '';
  const staff = await browser.newContext({ baseURL: ORIGIN });
  const desk = await staff.newPage();
  await teacher(desk, 'colleague');
  const theirs = desk.getByRole('region', { name: 'Your schools' });
  await theirs.getByText("Join a school with another teacher's code").click();
  const join = theirs.getByRole('form', { name: 'Join a school' });
  await join.getByLabel('The code you were given').fill(typed.toLowerCase());
  await join.getByLabel(/I agree to it for the school/).check();
  await join.getByRole('button', { name: 'Join the school' }).click();
  await expect(theirs).toContainText('You now act for Hill School too.');
  const shared = theirs.getByRole('article', { name: 'Hill School' });
  await expect(shared).toContainText('You and 1 other teacher act for it.');
  await expect(shared.getByRole('listitem').filter({ hasText: 'Robin' })).toContainText('Claimed by their guardian');

  // They leave: the school stays with the first teacher.
  await shared.getByRole('button', { name: 'Leave Hill School' }).click();
  await shared.getByRole('button', { name: 'Yes, leave Hill School' }).click();
  await expect(theirs).toContainText('You no longer act for Hill School.');
  await expect(shared).toHaveCount(0);

  // Next year's class goes with one button, and this year's stays.
  await school.getByText('Add a class', { exact: true }).click();
  await expect(addClass.getByLabel('Its school year')).toHaveValue('2026-27');
  await addClass.getByLabel("The class's name").fill('Room 5');
  await addClass.getByLabel('Its school year').fill('2027-28');
  await addClass.getByRole('button', { name: 'Add the class' }).click();
  const next = school.getByRole('region', { name: 'Room 5' });
  const addNext = next.getByRole('form', { name: 'Add a learner to Room 5' });
  await addNext.getByLabel('Nickname').fill('Kit');
  await addNext.getByRole('button', { name: 'Add the learner' }).click();
  await expect(next).toContainText('Kit is added.');
  await school.getByRole('button', { name: 'Delete the 2027-28 school year', exact: true }).click();
  await expect(school).toContainText('This deletes Room 5 at Hill School, for every teacher there. 1 learner no guardian claimed: deleted at once');
  await school.getByRole('button', { name: 'Yes, delete the 2027-28 school year' }).click();
  await expect(school).toContainText('You deleted the 2027-28 school year.');
  await expect(next).toHaveCount(0);
  await expect(room).toBeVisible();
  expect(worker!.query('SELECT nickname FROM blue_eel_learners ORDER BY nickname')).toEqual([{ nickname: 'Robin' }, { nickname: 'Sam' }]);
  expect(worker!.query('SELECT name FROM blue_eel_classes')).toEqual([{ name: 'Room 4' }]);

  // The first ends it: Sam, whom nobody claimed, goes; Robin stays home.
  // Both practiced on this tablet.
  const places = worker!
    .query('SELECT learner_id FROM blue_eel_learners ORDER BY nickname')
    .map((row) => `blueeel.place.@${row.learner_id}`);
  expect(places).toHaveLength(2);
  await page.evaluate((keys) => keys.forEach((key) => localStorage.setItem(key, 'kept')), places);
  await school.getByRole('button', { name: 'End Hill School' }).click();
  await expect(school).toContainText('1 learner a guardian claimed: kept by their guardian.');
  await school.getByRole('button', { name: 'Yes, end Hill School' }).click();
  await expect(schools).toContainText('Hill School has ended.');
  expect(worker!.query('SELECT nickname FROM blue_eel_learners')).toEqual([{ nickname: 'Robin' }]);
  expect(worker!.query('SELECT school_id FROM blue_eel_schools')).toEqual([]);
  expect(await page.evaluate((keys) => keys.map((key) => localStorage.getItem(key)), places)).toEqual(['kept', null]);

  await family.close();
  await staff.close();
});

test('a class practices on the teacher\'s tablet and only the counts reach the teacher @req:SPRK-007 @eval:class-practice', async ({ page }) => {
  test.setTimeout(3 * 60 * 1000);
  // Every request body Blue Eel sends to the Worker.
  const bodies: string[] = [];
  page.on('request', (request) => {
    if (request.url().startsWith('https://api.blue-eel.jimhillr.com/')) bodies.push(request.postData() ?? '');
  });
  // The teacher's school as the first test makes it, straight into the
  // Worker's local D1.
  const now = Math.floor(Date.now() / 1000);
  worker!.execute(`
    INSERT INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
      VALUES ('test|room-teacher', 0, 1, 0, ${LEARNER_NOTICE}, ${now}, 'checkbox', ${now});
    INSERT INTO blue_eel_schools (school_id, name, made_by, made_at, terms, agreed_at)
      VALUES ('e2e-school', 'Lake School', 'test|room-teacher', ${now}, ${SCHOOL_NOTICE}, ${now});
    INSERT INTO blue_eel_school_educators (school_id, educator_sub, since)
      VALUES ('e2e-school', 'test|room-teacher', ${now});
    INSERT INTO blue_eel_classes (class_id, school_id, name, school_year, made_by, made_at)
      VALUES ('e2e-class', 'e2e-school', 'Room 7', '2026-27', 'test|room-teacher', ${now});
    INSERT INTO blue_eel_learners (learner_id, nickname, avatar, consent_level, created_by, created_at, paused) VALUES
      ('e2e-kit', 'Kit', 'owl', 0, 'test|room-teacher', ${now}, 0),
      ('e2e-ada', 'Ada', 'fox', 0, 'test|room-teacher', ${now}, 0);
    INSERT INTO blue_eel_school_learners (learner_id, class_id, school_id, educator_sub, since, claimed) VALUES
      ('e2e-kit', 'e2e-class', 'e2e-school', 'test|room-teacher', ${now}, 0),
      ('e2e-ada', 'e2e-class', 'e2e-school', 'test|room-teacher', ${now + 1}, 0);
    INSERT INTO blue_eel_programs (program_id, owner_sub, name, practice, technique, made_at, changed_at)
      VALUES ('e2e-week', 'test|room-teacher', 'Week 1', 'b,d', 'Tracing', ${now}, ${now});
    INSERT INTO blue_eel_learner_programs (learner_id, program_id, set_by, set_at)
      VALUES ('e2e-kit', 'e2e-week', 'test|room-teacher', ${now});
  `);
  await connect(page, tenant!, worker!, 'room-teacher', ORIGIN);
  await signIn(page);
  await expect(page).toHaveURL(/\/class$/);
  const room = page.getByRole('region', { name: 'Room 7', exact: true });
  await room.getByText('Practice in Room 7').click();
  await room.getByRole('button', { name: 'Turn on picture codes for Room 7' }).click();
  await expect(room).toContainText("Each learner's three pictures are beside their name.");
  const kit = room.locator('.class-list-learner', { hasText: 'Kit' });
  const code = await kit.locator('.class-list-code svg').evaluateAll((all) => all.map((svg) => svg.getAttribute('aria-label') ?? ''));
  expect(new Set(code).size).toBe(3);
  await room.getByRole('radio', { name: '15 minutes' }).check();
  await expectAccessible(page, 'a class ready to practice');
  await room.getByRole('button', { name: "Show Room 7's pictures" }).click();

  // The class's screen: its pictures, and nothing of the teacher's.
  await expect(page.getByRole('heading', { name: 'Tap your picture' })).toBeVisible();
  await expect(page.getByRole('link')).toHaveCount(0);
  await expectAccessible(page, "the class's pictures");
  await page.goBack().catch(() => undefined);
  await expect(page.getByRole('region', { name: 'Your schools' })).toHaveCount(0);
  await page.getByRole('button', { name: 'Kit' }).click();
  await expect(page.getByRole('heading', { name: 'Kit, tap your three pictures' })).toBeVisible();
  await expectAccessible(page, 'the three pictures');
  // Big enough for a learner's finger.
  const small = await page.getByRole('button').evaluateAll((all) =>
    all.map((b) => b.getBoundingClientRect()).filter((b) => b.width < 44 || b.height < 44).length);
  expect(small).toBe(0);
  // In the wrong order they start nothing.
  for (const picture of [...code].reverse()) await page.getByRole('button', { name: picture, exact: true }).click();
  await expect(page.getByRole('alert')).toContainText('three pictures');
  for (const picture of code) await page.getByRole('button', { name: picture, exact: true }).click();
  await expect(page.getByRole('region', { name: 'Learner session' })).toContainText('15 minutes left');

  // Kit traces the first letter of their program.
  await page.getByRole('button', { name: 'Start', exact: true }).click();
  await trace(page);
  await expect
    .poll(() => worker!.query("SELECT expression, tries, learner_id FROM blue_eel_class_letters"))
    .toEqual([{ expression: 'b', tries: 1, learner_id: 'e2e-kit' }]);
  const sent = bodies.filter((b) => b.includes('"action":"tried"'));
  expect(sent).toHaveLength(1);
  expect(Object.keys(JSON.parse(sent[0])).sort()).toEqual(['action', 'expression', 'learner', 'level', 'passed']);
  expect(bodies.join('\n')).not.toMatch(/Kit|"path"|"recording"/);

  // The teacher signs in again, ends the session and sees how Kit did.
  await page.getByRole('button', { name: 'Grown-up' }).click();
  await expect(page.getByText('Teacher features are on')).toBeVisible();
  await goToView(page, /My class/);
  const back = page.getByRole('region', { name: 'Room 7', exact: true });
  await back.getByRole('button', { name: 'See how Room 7 is doing' }).click();
  const doing = back.getByRole('region', { name: 'How Room 7 is doing' });
  await expect(doing).toContainText(/b: [01] of 1 try passed/);
  await expect(doing.locator('.class-progress-learner', { hasText: 'Ada' })).toContainText("Hasn't practiced at school yet.");
  await expectAccessible(page, 'how the class is doing');
  await page.route('https://account.jimhillr.com/oidc/logout**', (route) => route.fulfill({ status: 200, body: 'signed out' }));
  await page.getByRole('button', { name: 'End session now' }).click();
  await expect
    .poll(() => worker!.query("SELECT event FROM blue_eel_learner_history WHERE learner_id = 'e2e-kit' AND event = 'school_session_ended'"))
    .toHaveLength(1);
  // A page still asking the Worker when the test ends isn't a failure.
  await page.unrouteAll({ behavior: 'ignoreErrors' });
});
