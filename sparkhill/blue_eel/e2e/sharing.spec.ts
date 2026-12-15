import { createHash } from 'node:crypto';
import { expect, test, type Page } from '@playwright/test';
import { EXPERT_EMAIL, ManageWorker, missingTools } from './manage-worker';
import { saveSettings } from './settings-panel';
import { trace } from './trace';

/**
 * Sharing a learner with an expert end to end (sparkhill decision 0005,
 * SPRK-017): Blue Eel under `dx serve` talks to the real management Worker
 * under `wrangler dev` (manage-worker.ts), with learner sharing on and an
 * appointed expert in its local D1. Blue Eel calls the live management
 * origin, so every such request is sent on to the local Worker instead.
 *
 * A grown-up shares from the settings panel, the learner traces a letter,
 * and the Worker keeps its count and drawing under the learner's hashed
 * key, while no request carries the learner's name. Stop sharing deletes
 * it all, and later tracings are no longer sent.
 */

/** Where Blue Eel sends sharing calls (MANAGE_ORIGIN in src/share.rs). */
const MANAGE_ORIGIN = 'https://manage.blue-eel.jimhillr.com';
/** A name unlikely to appear in any file name or asset (as in privacy.spec.ts). */
const NAME = 'Zephyrina';

let worker: ManageWorker | undefined;

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ baseURL }, testInfo) => {
  // One browser is enough: the Worker and what it keeps are the point.
  test.skip(testInfo.project.name !== 'chromium', 'runs once, in the chromium project');
  const missing = missingTools();
  if (missing.length > 0) {
    // CI installs them (blue_eel's mise.toml); a sandbox without them leaves it to CI.
    if (process.env.CI) throw new Error(`the sharing test needs ${missing.join(' and ')}`);
    test.skip(true, `needs ${missing.join(' and ')}; PR CI runs it`);
  }
  // A cold worker-build compiles the Worker for wasm first.
  testInfo.setTimeout(15 * 60 * 1000);
  worker = await ManageWorker.start(new URL(baseURL!).origin);
});

test.afterAll(async () => {
  await worker?.stop();
  worker = undefined;
});

/** Every request the page made, with what it carried. */
type Sent = { url: string; method: string; headers: Record<string, string>; body: string };

/** Records every request, and sends the management origin's to the local Worker. */
async function connect(page: Page, local: ManageWorker): Promise<Sent[]> {
  const sent: Sent[] = [];
  page.on('request', (request) =>
    sent.push({ url: request.url(), method: request.method(), headers: request.headers(), body: request.postData() ?? '' }),
  );
  await page.route(`${MANAGE_ORIGIN}/**`, async (route) => {
    const url = new URL(route.request().url());
    const response = await route.fetch({ url: `${local.origin}${url.pathname}${url.search}` });
    await route.fulfill({ response });
  });
  return sent;
}

/** The learner's key, as Blue Eel keeps it on the device, and whether sending is on. */
async function savedShare(page: Page): Promise<{ key: string; on: boolean }> {
  const saved = await page.evaluate(() => {
    for (let i = 0; i < localStorage.length; i += 1) {
      const key = localStorage.key(i) ?? '';
      if (key.startsWith('blueeel.share.')) return localStorage.getItem(key);
    }
    return null;
  });
  expect(saved, 'Blue Eel kept the learner\'s key on the device').not.toBeNull();
  return JSON.parse(saved!);
}

/** Whether `url` is on the management origin itself (not a host that merely starts with it). */
const toManageOrigin = (url: string) => new URL(url).origin === MANAGE_ORIGIN;

const learnerRows = (local: ManageWorker, table: string, learner: string) =>
  local.query(`SELECT * FROM ${table} WHERE learner_id = '${learner}'`);

test('a grown-up shares a learner, the expert\'s server keeps only the practice, and Stop sharing deletes it @req:SPRK-017 @eval:sharing-end-to-end', async ({ page }) => {
  const local = worker!;
  const sent = await connect(page, local);

  // A learner with a name, practicing the whole letter level (a typed
  // sequence is never shared).
  await page.goto('/letter');
  await saveSettings(page, { student: NAME });

  // The grown-up shares with the appointed expert.
  await page.getByRole('button', { name: 'Settings' }).click();
  const panel = page.getByRole('dialog', { name: 'Settings' });
  const share = panel.getByRole('region', { name: 'Share with an expert' });
  await share.getByLabel("Expert's email").fill(EXPERT_EMAIL);
  await share.getByRole('checkbox').check();
  await share.getByRole('button', { name: 'Share', exact: true }).click();
  await expect(share.getByRole('status')).toHaveText("Shared. The expert will see this learner's practice from now on.");
  await expect(share.getByText(EXPERT_EMAIL, { exact: true })).toBeVisible();

  // The Worker knows the learner only by the SHA-256 of the device's key,
  // and the panel shows the code the expert sees.
  const saved = await savedShare(page);
  expect(saved.on).toBe(true);
  const learner = createHash('sha256').update(saved.key).digest('hex');
  await expect(share).toContainText(`They see this learner as ${learner.slice(0, 4)}-${learner.slice(4, 8)}.`);
  const grants = learnerRows(local, 'blue_eel_learner_grants', learner);
  expect(grants).toHaveLength(1);
  expect(grants[0]).toMatchObject({ expert_sub: 'auth0|expert', email: EXPERT_EMAIL });
  // The Share button was disabled while it waited, so focus left the panel.
  await panel.focus();
  await page.keyboard.press('Escape');
  await expect(panel).toBeHidden();

  // The learner traces the first letter; the Worker counts it and keeps the drawing.
  await page.getByRole('button', { name: 'Start' }).click();
  const letter = (await page.locator('main b').textContent())!.trim();
  await trace(page);
  await expect(page.getByText('Great job!')).toBeVisible();
  await expect.poll(() => learnerRows(local, 'blue_eel_learner_tracings', learner).length).toBe(1);
  const [counted] = learnerRows(local, 'blue_eel_learner_letters', learner);
  expect(counted).toMatchObject({ expression: letter, level: 'letter', tries: 1, passes: 1 });
  const [kept] = learnerRows(local, 'blue_eel_learner_tracings', learner);
  expect(kept).toMatchObject({ expression: letter, passed: 1 });
  const drawing = JSON.parse(String(kept.recording));
  expect(drawing.path.length).toBeGreaterThan(1);
  expect(Object.keys(drawing.boundary).sort()).toEqual(['baseLine', 'beardLine', 'bottom', 'capLine', 'meanLine']);
  expect(JSON.stringify(local.query('SELECT * FROM blue_eel_learner_tracings'))).not.toContain(NAME);

  // No request, to any host, carried the learner's name; the device's key
  // went only to the management origin.
  const toManage = sent.filter((s) => toManageOrigin(s.url));
  expect(toManage.map((s) => new URL(s.url).pathname)).toEqual(
    expect.arrayContaining(['/api/learner/grants', '/api/learner/tracings']),
  );
  for (const s of sent) {
    expect(s.url, 'the request names the learner').not.toContain(NAME);
    expect(s.body, `${s.url} carries the learner's name`).not.toContain(NAME);
    expect(JSON.stringify(s.headers), `${s.url} carries the learner's name in a header`).not.toContain(NAME);
    if (!toManageOrigin(s.url)) {
      expect(JSON.stringify(s), `${s.url} carries the learner's key`).not.toContain(saved.key);
    }
  }

  // Stop sharing: everything shared is deleted, and the history says so.
  await page.getByRole('button', { name: 'Settings' }).click();
  await share.getByRole('button', { name: 'Stop sharing and delete what was shared' }).click();
  await expect(share.getByRole('status')).toHaveText('Sharing stopped, and everything shared was deleted.');
  await expect(share.getByText(EXPERT_EMAIL, { exact: true })).toHaveCount(0);
  for (const table of ['blue_eel_learner_grants', 'blue_eel_learner_letters', 'blue_eel_learner_tracings']) {
    expect(learnerRows(local, table, learner), `${table} after Stop sharing`).toEqual([]);
  }
  const changes = learnerRows(local, 'blue_eel_learner_grant_history', learner).map((row) => row.change);
  expect(changes.sort()).toEqual(['granted', 'stopped']);
  expect((await savedShare(page)).on).toBe(false);
  await panel.focus();
  await page.keyboard.press('Escape');
  await expect(panel).toBeHidden();

  // The next tracing stays on the device.
  const before = sent.filter((s) => s.url.endsWith('/api/learner/tracings')).length;
  await trace(page);
  await expect(page.getByText('Great job!').or(page.getByText('You are ready for the next level!'))).toBeVisible();
  await page.waitForTimeout(500);
  expect(sent.filter((s) => s.url.endsWith('/api/learner/tracings'))).toHaveLength(before);
  expect(learnerRows(local, 'blue_eel_learner_tracings', learner)).toEqual([]);
});
