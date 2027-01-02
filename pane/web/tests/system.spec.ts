import { test, expect, type Page } from '@playwright/test';

/**
 * The System page (PANE-018, pane decision 0005). The first tests check
 * structure against the real map; the rest serve a small one, so they don't
 * depend on which system files the repo has.
 */

const box = (id: string, label: string, extra: object = {}) => ({
  id, label, what: 'Worker', opens: false, elsewhere: null, runs_on: ['Cloudflare'], calls: [], unwritten: false, part: null, ...extra,
});
const placed = (id: string, name: string, x: number, y: number) => ({
  id, x, y, width: 144, height: 67, name: [name], small: ['Worker', 'Cloudflare'],
});

/** One project: a Worker that calls an outside vendor, and a database. */
const MAP = {
  commit: 'abc1234',
  vendors: ['BALLDONTLIE', 'Cloudflare'],
  levels: [
    {
      id: '', title: 'All planes', arrows: [], unwritten: false, idle: [],
      boxes: [box('product', 'Product plane', { what: '1 project', opens: true })],
      sheets: [{ width: 360, height: 100, arrows: [], boxes: [placed('product', 'Product plane', 18, 2)] }],
    },
    {
      id: 'product', title: 'Product plane', arrows: [], unwritten: false, idle: ['lib'],
      boxes: [box('product/bear', 'bear', { what: '3 parts', opens: true })],
      sheets: [{ width: 360, height: 100, arrows: [], boxes: [placed('product/bear', 'bear', 18, 2)] }],
    },
    {
      id: 'product/bear', title: 'bear', unwritten: false, idle: [],
      boxes: [
        box('worker:live', 'Live Worker', {
          calls: ['BALLDONTLIE'],
          part: { name: 'jhr-sv-p1-x', projects: ['bear'], sources: ['bear/wrangler.toml'], why: 'Keeps the key in one place.', decisions: [] },
        }),
        box('outside:bear/scores', 'Scores', { what: 'Outside service', runs_on: ['BALLDONTLIE'] }),
        box('d1:bear', 'bear', {
          what: 'Database',
          part: { name: 'bear', projects: ['bear'], sources: ['bear/wrangler.toml'], why: null, decisions: [] },
        }),
      ],
      arrows: [
        {
          from: 'worker:live', to: 'outside:bear/scores',
          links: [{ from: 'Live Worker', to: 'Scores', made_by: { by: 'written', source: 'bear/docs/system.toml', how: 'HTTPS, API key', carries: 'NFL scores', data: null } }],
        },
      ],
      sheets: [{
        width: 360, height: 300,
        boxes: [placed('worker:live', 'Live Worker', 18, 2), placed('outside:bear/scores', 'Scores', 18, 100), placed('d1:bear', 'bear', 198, 100)],
        arrows: [{ from: 'worker:live', to: 'outside:bear/scores', points: [{ x: 90, y: 69 }, { x: 90, y: 100 }] }],
      }],
    },
  ],
};

const serve = (page: Page, json: unknown = MAP) =>
  page.route('**/data/system-map.json', (route) => route.fulfill({ json }));

const PHONE = { width: 390, height: 844 };

test('System opens on the three planes and zooms to a part @smoke @req:PANE-018', async ({ page }) => {
  await page.setViewportSize(PHONE);
  await page.goto('/system');
  const map = page.getByTestId('system-map');
  for (const plane of ['Product plane', 'Shared plane', 'Dev plane']) {
    await expect(map.getByRole('link', { name: plane })).toBeVisible();
  }
  await map.getByRole('link', { name: 'Dev plane' }).click();
  await map.getByRole('link', { name: /^pane, / }).click();
  await expect(page.getByRole('navigation', { name: 'Map level' })).toHaveText(/All planes.*Dev plane.*pane/);
  await map.getByRole('button', { name: /^pane, Worker/ }).click();
  await expect(page.getByTestId('system-details')).toContainText('jimhillr-pane');

  // The address is the view: a reload shows the same one.
  await page.reload();
  await expect(page.getByTestId('system-details')).toContainText('jimhillr-pane');
  // Back closes the details, then goes up a level.
  await page.goBack();
  await expect(page.getByTestId('system-details')).toHaveCount(0);
  await page.goBack();
  await expect(map.getByRole('link', { name: /^pane, / })).toBeVisible();
});

test('every level fits a phone, and says the same as a list @req:PANE-018', async ({ page }) => {
  await page.setViewportSize(PHONE);
  const levels = page.waitForResponse('**/data/system-map.json').then((r) => r.json());
  await page.goto('/system');
  for (const level of (await levels).levels) {
    await page.goto(`/system?at=${encodeURIComponent(level.id)}`);
    const names = level.boxes.map((b: { label: string }) => b.label);
    await expect(page.getByTestId('system-list').locator('a.row-title')).toHaveText(names);
    await expect(page.locator('.map-box')).toHaveCount(names.length);
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(overflow, level.id).toBeLessThanOrEqual(0);
    // No words run out of their box, in a wide system font too.
    await page.addStyleTag({ content: '.system-map text { font-family: "DejaVu Sans", Verdana, sans-serif; }' });
    const spills = await page.locator('.map-box').evaluateAll((groups) =>
      groups.flatMap((g) => {
        const edge = g.querySelector('rect')!.getBoundingClientRect();
        return [...g.querySelectorAll('text')]
          .filter((t) => t.getBoundingClientRect().right > edge.right || t.getBoundingClientRect().bottom > edge.bottom)
          .map((t) => t.textContent);
      }));
    expect(spills, level.id).toEqual([]);
  }
});

test('a part and an arrow show their facts, and gaps say so @req:PANE-018', async ({ page }) => {
  await serve(page);
  await page.goto('/system?at=product/bear');
  const map = page.getByTestId('system-map');
  const details = page.getByTestId('system-details');

  await map.getByRole('button', { name: /^Live Worker/ }).click();
  await expect(details.getByTestId('system-why')).toHaveText('Keeps the key in one place.');
  await expect(details).toContainText('run by Cloudflare');
  await details.getByRole('link', { name: 'Scores' }).click();
  await expect(details.getByRole('heading', { level: 2 })).toHaveText('Live Worker to Scores');
  await expect(details).toContainText('NFL scores');
  await expect(details).toContainText('HTTPS, API key');
  await expect(details.locator('dt', { hasText: 'Data' }).locator('+ dd')).toHaveText('Not written down');
  await details.getByRole('button', { name: 'Close' }).click();
  await expect(details).toHaveCount(0);

  // Tapping the line itself opens the same details.
  await map.locator('.arrow .reach').click({ force: true });
  await expect(details.getByRole('heading', { level: 2 })).toHaveText('Live Worker to Scores');
  await map.getByRole('button', { name: /^bear, Database/ }).click();
  await expect(details.getByTestId('system-why')).toHaveText('Not written down');
});

test('the map works by keyboard @req:PANE-018', async ({ page }) => {
  await serve(page);
  await page.goto('/system?at=product/bear');
  const worker = page.getByRole('button', { name: /^Live Worker/ });
  await worker.focus();
  await page.keyboard.press('Enter');
  const details = page.getByTestId('system-details');
  await expect(details.getByRole('heading', { level: 2 })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(details).toHaveCount(0);
  await expect(worker).toBeFocused();
});

test('the vendor filter says what an outage hits, in words @req:PANE-018', async ({ page }) => {
  await serve(page);
  await page.goto('/system?at=product/bear');
  await page.getByLabel('Vendor').selectOption('BALLDONTLIE');
  await expect(page.getByTestId('system-outage')).toHaveText(
    'If BALLDONTLIE went down: 2 of the 3 boxes here run on it or call it.',
  );
  const map = page.getByTestId('system-map');
  await expect(map.getByRole('button', { name: /Live Worker.*Calls BALLDONTLIE/ })).toContainText('Calls it');
  await expect(map.locator('.map-box.off')).toHaveCount(1);
  await expect(page.getByTestId('system-list')).toContainText('Nothing known on BALLDONTLIE');
  // It stays on while moving between levels.
  await page.getByRole('navigation', { name: 'Map level' }).getByRole('link', { name: 'All planes' }).click();
  await expect(page.getByLabel('Vendor')).toHaveValue('BALLDONTLIE');
});

test('a phone keeps the open part in sight above its details @req:PANE-018', async ({ page }) => {
  await page.setViewportSize(PHONE);
  await page.goto('/system?at=dev/forge');
  const last = page.getByTestId('system-map').getByRole('button').last();
  await last.click();
  const sheet = await page.getByTestId('system-details').boundingBox();
  await expect
    .poll(async () => {
      const at = await page.locator('.map-box.on').boundingBox();
      return !!at && !!sheet && at.y >= 0 && at.y + at.height <= sheet.y;
    })
    .toBe(true);
});

const showing = (page: Page) => page.getByRole('navigation', { name: 'Map level' }).locator('[aria-current]');
const faded = (page: Page) => page.locator('.map-box.off');

async function toggle(page: Page, project: string) {
  const picker = page.getByTestId('scope-projects');
  await picker.locator('summary').click();
  await picker.getByLabel(project, { exact: true }).click();
  await picker.locator('summary').click();
}

test('the filter bar opens the level it is on and fades the rest @req:PANE-018 @req:PANE-021', async ({ page }) => {
  await page.goto('/system');
  await expect(showing(page)).toHaveText('All planes');
  await expect(faded(page)).toHaveCount(0);

  // One plane opens it, whole.
  const plane = page.getByTestId('scope-bar').getByRole('button', { name: 'Dev', exact: true });
  await plane.click();
  await expect(showing(page)).toHaveText('Dev plane');
  await expect(faded(page)).toHaveCount(0);
  await expect(page.getByTestId('scope-note')).toHaveCount(0);
  await plane.click();
  await expect(showing(page)).toHaveText('All planes');

  // One project opens it, with what it calls next door.
  await toggle(page, 'pane');
  await expect(showing(page)).toHaveText('pane');
  await expect(faded(page)).toHaveCount(0);

  // Two in one plane open the plane and fade the others, in the list too.
  await toggle(page, 'forge');
  await expect(showing(page)).toHaveText('Dev plane');
  const rows = page.getByTestId('system-list').locator('a.row-title');
  await expect(rows).toHaveCount(2);
  await expect(rows.filter({ hasText: /^(forge|pane)$/ })).toHaveCount(2);
  await expect(page.locator('.map-box:not(.off)')).toHaveCount(2);
  await expect(page.getByTestId('system-scope')).toHaveText(/^2 of the \d+ boxes here are in the projects shown/);
  await expect(page.getByRole('link', { name: /^operate, .*not in the projects shown$/ })).toBeVisible();

  // Two planes: the top, with the third plane faded.
  await toggle(page, 'bear_down');
  await expect(showing(page)).toHaveText('All planes');
  await expect(faded(page)).toHaveCount(1);
  await expect(faded(page)).toContainText('Shared plane');
});

test('a link to a level opens it whatever is chosen @req:PANE-018 @req:PANE-021', async ({ page }) => {
  await page.goto('/system?at=product/bear_down');
  await toggle(page, 'pane');
  await expect(showing(page)).toHaveText('bear_down');
  const note = page.getByTestId('system-scope');
  await expect(note).toContainText('Nothing here is in the projects shown.');
  await note.getByRole('link', { name: 'Open pane' }).click();
  await expect(showing(page)).toHaveText('pane');
  // Up to the top stays at the top, and so does a reload.
  await page.getByRole('navigation', { name: 'Map level' }).getByRole('link', { name: 'All planes' }).click();
  await expect(showing(page)).toHaveText('All planes');
  await expect(faded(page)).toHaveCount(2);
  await page.reload();
  await expect(showing(page)).toHaveText('All planes');
});

test('a project that deploys nothing opens its plane and says so @req:PANE-021', async ({ page }) => {
  await page.goto('/system');
  await toggle(page, 'standards');
  await expect(showing(page)).toHaveText('Dev plane');
  await expect(page.getByTestId('system-scope')).toHaveText(
    'Nothing here is in the projects shown. Deploys nothing, so not on the map: standards.',
  );
});

test('System says when the map is missing or a level is gone @req:PANE-018', async ({ page }) => {
  await serve(page);
  await page.goto('/system?at=product/gone');
  await expect(page.getByText('Nothing on the map is called product/gone.')).toBeVisible();
  await page.route('**/data/system-map.json', (route) => route.fulfill({ status: 404, body: '' }));
  await page.reload();
  await expect(page.getByRole('alert')).toContainText("Couldn't load the system map.");
});

test('a part can be flagged with a note that becomes a to-do @req:PANE-018', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.setViewportSize(PHONE);
  await serve(page);
  await page.goto('/system?at=product/bear&open=worker:live');
  const flag = page.getByTestId('system-flag');
  await flag.getByText('Flag this').click();
  const copy = flag.getByRole('button', { name: 'Copy the to-do' });
  await expect(copy).toBeDisabled();
  const note = flag.getByLabel('What is wrong, or should change?');
  await note.fill('---\nkind: fix');
  // Escape closes the details, but never a note being written.
  await note.press('Escape');
  await copy.click();
  await expect(flag.getByRole('status')).toHaveText('Copied. Paste it in the project chat.');
  const copied = await page.evaluate(() => navigator.clipboard.readText());
  expect(copied).toContain('adds bear/issues/flag-live-worker-');
  expect(copied).toContain('\nkind: todo\n');
  expect(copied).toContain('\n> ---\n> kind: fix\n');
  expect(copied).toContain('https://pane.jimhillr.com/system?at=product');

  // An arrow has its own note.
  await page.goto('/system?at=product/bear&open=worker:live%3Eoutside:bear/scores');
  await flag.getByText('Flag this').click();
  await expect(note).toHaveValue('');
  await note.fill('Needs a second vendor');
  await copy.click();
  await expect
    .poll(() => page.evaluate(() => navigator.clipboard.readText()))
    .toContain('**Live Worker to Scores**');
});
