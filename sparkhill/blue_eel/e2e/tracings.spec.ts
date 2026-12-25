import { type Page } from '@playwright/test';
import { expect, test } from './csp';
import { EXPERT_AGREEMENT, ManageWorker, missingTools } from './manage-worker';
import { goToView } from './settings-panel';
import { TestTenant } from './test-tenant';
import { AUDIENCE, connect, signIn } from './worker-sign-in';

/**
 * The scorecard on Tracings (SPRK-031), against the real API Worker as
 * start-here.spec.ts runs it. An upload counts at once, tracings kept
 * before the scorecard was built are scored on the next read, and the page
 * says when a letter has enough.
 */

const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
/** The stand-in tenant's user ID for the admin, `jim`. */
const ADMIN = 'test|jim';

let worker: ManageWorker | undefined;
let tenant: TestTenant | undefined;

test.beforeAll(async ({ baseURL }, testInfo) => {
  test.skip(testInfo.project.name !== 'chromium', 'runs once, in the chromium project');
  const missing = missingTools();
  if (missing.length > 0) {
    if (process.env.CI) throw new Error(`the scorecard test needs ${missing.join(' and ')}`);
    test.skip(true, `needs ${missing.join(' and ')}; PR CI runs it`);
  }
  testInfo.setTimeout(15 * 60 * 1000);
  tenant = await TestTenant.start();
  worker = await ManageWorker.start(
    new URL(baseURL!).origin,
    { LEARNER_SHARING: 'off', AUTH0_ISSUER: tenant.issuer, AUTH0_AUDIENCE: AUDIENCE },
    ADMIN,
  );
  // Ana is an appointed expert who already accepted the agreement.
  worker.query(
    "INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at) VALUES ('test|ana', 'domain_expert', 'ana@test.invalid', 'test|jim', 1797033600)",
  );
  worker.query(`INSERT INTO blue_eel_expert_asks (sub, note, asked_at, declined_at, agreed_at, agreement) VALUES ('test|ana', NULL, NULL, NULL, 1797033600, ${EXPERT_AGREEMENT})`);
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

/** A tracing of `a` as the Practice lab saves it: one short scratch, which neither check passes. */
const SCRATCH = JSON.stringify({
  format: 1,
  expression: 'a',
  technique: 'Tracing',
  label: 'wrong',
  reason: 'shape',
  recording: {
    boundary: { top: 0, capLine: 10, meanLine: 40, baseLine: 70, beardLine: 100, bottom: 120 },
    path: [
      { x: 1, y: 2, t: 0, type: 'start' },
      { x: 3, y: 4, t: 16 },
      { x: 5, y: 6, t: 33, type: 'end' },
    ],
  },
  app: 'dev',
  lettering: 'v2 (ideal)',
});

/** The scorecard's cells for `letter`, after its name. */
function counts(page: Page, letter: string) {
  return page
    .getByRole('region', { name: 'Scorecard for v2 (ideal)' })
    .getByRole('row')
    .filter({ has: page.getByRole('rowheader', { name: letter, exact: true }) })
    .getByRole('cell');
}

test('The scorecard counts uploads and says when a letter has enough @req:SPRK-031 @eval:tracing-scorecard-counts-uploads', async ({ page }) => {
  await connect(page, tenant!, worker!, 'ana', ORIGIN);
  await signIn(page);
  await goToView(page, /^Tracings/);
  const scorecard = page.getByRole('region', { name: 'How often each check agrees with you' });
  await expect(scorecard).toContainText('Nothing to score yet');

  // One upload, labeled wrong: neither check passes it, so both agree.
  await page.locator('input[type="file"]').setInputFiles({
    name: 'scratch.json',
    mimeType: 'application/json',
    buffer: Buffer.from(SCRATCH),
  });
  await expect(counts(page, 'a')).toHaveText(['1 (0 right, 1 wrong)', '1', '0', '0', '1', '0', '0', 'Needs 9 more']);
  await expect(scorecard).toContainText('0 of 52 letters have enough tracings.');

  // 60 more kept before the scorecard was built, which no check passes: more
  // than two reads score, so the page asks again until all are counted.
  const rows = Array.from(
    { length: 60 },
    (_, i) => `('old-${i}', 'v2', 0, '${i < 9 ? 'a' : 'b'}', 'Tracing', 'right', NULL, '{}', 'test|jim', 1797033600, 'new')`,
  );
  worker!.query(
    `INSERT INTO blue_eel_tracings (id, version, aligned, expression, technique, label, reason, file, uploaded_by, at, state) VALUES ${rows.join(', ')}`,
  );
  await goToView(page, /Start here/);
  await goToView(page, /^Tracings/);
  await expect(counts(page, 'a')).toHaveText(['10 (9 right, 1 wrong)', '1', '0', '9', '1', '0', '9', 'Enough']);
  await expect(counts(page, 'b').last()).toHaveText('Needs some drawn wrong');
  await expect(counts(page, 'All').first()).toHaveText('61');
  await expect(scorecard).toContainText('1 of 52 letters has enough tracings: a.');
  await expect(scorecard).not.toContainText('waiting to be scored');
  expect(JSON.stringify(worker!.query('SELECT COUNT(*) AS scored FROM blue_eel_tracing_scores'))).toContain('61');
});
