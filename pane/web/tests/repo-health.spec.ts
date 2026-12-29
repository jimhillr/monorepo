import { test, expect, type Page } from '@playwright/test';

/**
 * Today's Repo health summary and the Health page: a traffic light for each
 * check in standards/repo-health.toml, the same file the README's Repo health
 * tables are written from (pane decision 0003). The snapshot is served with a
 * fixed `repo_health` block and /api/v1/checks with fixed lights, so the
 * tests don't depend on the real file's rows or the reports in pane's database; the smoke test checks
 * the real site shows some.
 */

const badge = (name: string, alt = name) => ({
  alt,
  image: `data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="80" height="20"/>`,
  link: `https://github.com/jimhillr/monorepo/actions/workflows/${name}.yml`,
});

const REPO_HEALTH = {
  domain: [
    {
      name: 'Build and deploy',
      summary: 'Whether main builds.',
      row: [
        {
          area: 'Main CI/CD',
          runs: 'Every push to `main`',
          checks: 'Repo audit, then CI ([evals.md](standards/docs/evals.md))',
          red: 'the audit failed',
          pane: '/projects',
          badge: [badge('push-main', 'Main CI/CD')],
        },
        { area: 'Nightly CI', project: 'pane', runs: 'Daily', checks: 'CI everywhere', red: 'CI failed', badge: [badge('nightly-ci')] },
      ],
    },
    {
      name: 'Risk',
      summary: 'Scans and secrets.',
      row: [
        {
          area: 'Secrets and free tiers',
          runs: 'Weekly',
          checks: 'gitleaks',
          red: 'a secret leaked',
          pane: '/money',
          badge: [badge('all-ci-minutes'), badge('extra')],
        },
      ],
    },
  ],
};

/** The read-only API's lights for REPO_HEALTH's checks. */
const light = (id: string, name: string, domain: string, value: string, reason: string, run_url?: string, missing_data = false) => ({
  id,
  name,
  domain,
  light: value,
  missing_data,
  reason,
  runs: 'Daily',
  red_means: 'it broke',
  source: 'reports',
  ...(run_url ? { run_url, finished_at: '2026-12-22T12:00:00Z' } : {}),
});

const LIGHTS = {
  generated_at: '2026-12-22T12:05:00Z',
  overall: 'red',
  checks: [
    light('main-ci-cd', 'Main CI/CD', 'Build and deploy', 'green', 'passed 5 minutes ago', 'https://github.com/jimhillr/monorepo/actions/runs/1'),
    light('nightly-ci', 'Nightly CI', 'Build and deploy', 'red', 'failed 3 hours ago', 'https://github.com/jimhillr/monorepo/actions/runs/2'),
    light('secrets-and-free-tiers', 'Secrets and free tiers', 'Risk', 'red', 'no report for 9 days, longer than its schedule allows (over 8 days); the last one said success', undefined, true),
  ],
};

async function serveRepoHealth(page: Page, lights: 'ok' | 'down' = 'ok') {
  await page.route('**/data/snapshot.json', async (route) => {
    const response = await route.fetch();
    const snapshot = await response.json();
    snapshot.repo_health = REPO_HEALTH;
    await route.fulfill({ response, json: snapshot });
  });
  await page.route('**/api/v1/checks', (route) =>
    lights === 'ok'
      ? route.fulfill({ json: LIGHTS })
      : route.fulfill({ status: 503, json: { error: 'down' } }),
  );
}

test('Today opens with a traffic light per check, by domain @req:PANE-014', async ({ page }) => {
  await serveRepoHealth(page);
  await page.goto('/');

  const summary = page.getByTestId('today-health');
  await expect(summary.getByRole('heading', { name: /Repo health/ })).toContainText('3 checks');
  await expect(summary.getByTestId('health-overall')).toContainText('1 healthy, 0 to look at soon, 1 failing, 1 with no report, 0 unknown');
  const domains = summary.getByTestId('health-domain');
  await expect(domains).toHaveCount(2);
  // A domain is as bad as its worst check, and the word goes with the colour.
  await expect(domains.nth(0).getByRole('link', { name: /Build and deploy/ })).toContainText('Failing');
  await expect(domains.nth(1)).toContainText('Risk');
  await expect(domains.nth(1).getByTestId('health-light')).toHaveCount(1);
  // Red for a missing report says so, so it isn't read as a failing test.
  await expect(domains.nth(1).getByTestId('health-light')).toContainText('No report');
  await expect(domains.nth(0).getByTestId('health-light').nth(0)).toContainText('Healthy');
  await expect(summary.getByRole('img')).toHaveCount(0);

  await domains.nth(0).getByRole('link', { name: /Build and deploy/ }).click();
  await expect(page).toHaveURL(/\/health$/);
  await expect(page.getByRole('heading', { name: 'Health', level: 1 })).toBeVisible();
});

test('the Health page drills into each check @req:PANE-014', async ({ page }) => {
  await serveRepoHealth(page);
  await page.goto('/health');

  const sections = page.getByTestId('health-section');
  await expect(sections).toHaveCount(2);
  await expect(page.locator('#risk')).toContainText('Scans and secrets.');

  const main = page.locator('#main-ci-cd');
  await expect(main).toContainText('Healthy');
  await expect(main).toContainText('passed 5 minutes ago');
  await expect(main.getByRole('link', { name: 'Latest run' })).toHaveAttribute(
    'href',
    'https://github.com/jimhillr/monorepo/actions/runs/1',
  );
  await expect(page.locator('#nightly-ci')).toContainText('Failing');
  await expect(main).toContainText('Runs: Every push to main');
  await expect(main).toContainText('Red means: the audit failed');
  await expect(main.getByRole('link', { name: 'evals.md' })).toHaveAttribute(
    'href',
    /\/blob\/[0-9a-f]+\/standards\/docs\/evals\.md$/,
  );
  await main.getByRole('link', { name: 'Projects' }).click();
  await expect(page).toHaveURL(/\/projects$/);

  await page.goto('/health');
  const secrets = page.locator('#secrets-and-free-tiers');
  await expect(secrets.getByRole('link', { name: 'Money' })).toBeVisible();
  await expect(secrets).toContainText('No report');
  await expect(secrets).toContainText('no report for 9 days');
  await expect(secrets).not.toContainText('Failing');
  await expect(secrets.getByRole('link', { name: 'Latest run' })).toHaveCount(0);
  // Nightly CI has no pane page.
  await expect(page.locator('#nightly-ci')).not.toContainText('In pane');
});

test('every light shows Unknown when the API is down @req:PANE-014', async ({ page }) => {
  await serveRepoHealth(page, 'down');
  await page.goto('/health');

  await expect(page.getByTestId('lights-error')).toContainText("Couldn't read the lights");
  // The rest of the page is fine, so it isn't an alert.
  await expect(page.getByRole('alert')).toHaveCount(0);
  await expect(page.getByTestId('health-check')).toHaveCount(3);
  for (const check of await page.getByTestId('health-check').all()) {
    await expect(check).toContainText('Unknown');
  }
});

test('health checks narrow to the projects chosen, and light their project @req:PANE-021', async ({ page }) => {
  await serveRepoHealth(page);
  // Today asks GitHub through pane's Worker; answer with empty lists.
  await page.route('**/api/github/**', (route) => {
    const url = route.request().url();
    return route.fulfill({
      json: url.includes('/ready') || url.includes('/merged') ? { total_count: 0, items: [] } : [],
    });
  });
  const choose = async (project: string) => {
    const picker = page.getByTestId('scope-projects');
    await picker.locator('summary').click();
    await picker.getByLabel(project, { exact: true }).click();
    await picker.locator('summary').click();
  };
  const checks = page.getByTestId('health-check');

  await page.goto('/health');
  await expect(checks).toHaveCount(3);
  await expect(page.getByTestId('health-repo-wide-hidden')).toHaveCount(0);

  // pane has one check of its own; the counts are that check's.
  await choose('pane');
  await expect(checks).toHaveCount(1);
  await expect(checks).toContainText('Nightly CI');
  await expect(checks.getByTestId('check-project')).toHaveText('pane');
  await expect(page.getByTestId('health-section')).toHaveCount(1);
  await expect(page.getByTestId('health-overall')).toContainText('0 healthy, 0 to look at soon, 1 failing, 0 with no report, 0 unknown');
  await expect(page.getByTestId('health-repo-wide-hidden')).toBeVisible();

  // Today shows the same check, and pane's row reads it.
  await page.goto('/');
  await expect(page.getByTestId('today-health').getByTestId('health-light')).toHaveCount(1);
  const row = page.getByTestId('today-rollup').getByTestId('rollup-row');
  await expect(row).toHaveCount(1);
  await expect(row).toContainText('Red');

  // A project with no check of its own says so.
  await page.goto('/health');
  await choose('pane');
  await choose('chores');
  await expect(checks).toHaveCount(0);
  await expect(page.getByTestId('health-none-shown')).toBeVisible();

  // The checks that cover several projects are Repo-wide's.
  await choose('chores');
  await choose('Repo-wide');
  await expect(checks).toHaveCount(2);
  await expect(page.getByTestId('health-repo-wide-hidden')).toHaveCount(0);
});

test('Today and Health show the real repo health lights @smoke @req:PANE-014', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('health-domain').first()).toBeVisible();
  await expect(page.getByTestId('health-light').first()).toBeVisible();
  await page.goto('/health');
  await expect(page.getByTestId('health-check').first()).toBeVisible();
});

/** Two checks on our own runner and one on GitHub, for Run now. */
async function serveStartable(page: Page) {
  const says = { audit: 'a workflow has a finding', drift: "no report yet: infra-drift hasn't run", tiers: 'needs a look: D1 databases' };
  await page.route('**/data/snapshot.json', async (route) => {
    const response = await route.fetch();
    const snapshot = await response.json();
    const row = (area: string, more: object) => ({ area, runs: 'Weekly', checks: 'c', red: 'r', ...more });
    snapshot.repo_health = {
      domain: [
        {
          name: 'Checks',
          summary: 's',
          row: [
            row('Advisories', { job: ['dependency-audit'] }),
            row('Drift', { job: ['infra-drift'] }),
            row('Free tiers', { job: ['free-tier-usage', 'billing-check'] }),
            row('Downloads', { by_hand: 'It builds the games.', badge: [badge('nightly-downloads')].map((b) => ({ ...b, image: `${b.link}/badge.svg`, link: `${b.link}?query=branch%3Amain` })) }),
            row('Main CI/CD', { badge: [badge('push-main')] }),
          ],
        },
      ],
    };
    await route.fulfill({ response, json: snapshot });
  });
  await page.route('**/api/v1/checks', (route) =>
    route.fulfill({
      json: {
        generated_at: '2026-12-27T05:00:00Z',
        overall: 'red',
        checks: [
          light('advisories', 'Advisories', 'Checks', 'amber', says.audit),
          light('drift', 'Drift', 'Checks', 'red', says.drift, undefined, true),
          light('free-tiers', 'Free tiers', 'Checks', 'red', says.tiers),
        ],
      },
    }),
  );
  return says;
}

test('Run now on a light starts its check, follows it and reads the lights again @req:PANE-019', async ({ page }) => {
  await page.clock.install();
  const says = await serveStartable(page);
  const asked: string[] = [];
  let running = true;
  await page.route('**/api/jobs/infra-drift/run', async (route) => {
    asked.push(route.request().method());
    await route.fulfill({ status: asked.length === 1 ? 202 : 200, json: { job: 'infra-drift', running } });
  });
  await page.goto('/health');

  const drift = page.locator('#drift');
  await expect(drift).toContainText('No report');
  const button = drift.getByRole('button', { name: 'Run Drift now' });
  await button.click();
  await expect(drift.getByRole('status')).toHaveText('Running. This can take several minutes. You can leave this page.');
  await expect(button).toHaveAttribute('aria-disabled', 'true');
  await page.clock.runFor(6_000);
  await expect.poll(() => asked).toEqual(['POST', 'GET']);
  await expect(button).toHaveAttribute('aria-disabled', 'true');

  running = false;
  says.drift = 'no drift in 3 stacks';
  await page.clock.runFor(6_000);
  await expect(drift).toContainText('no drift in 3 stacks');
  await expect(drift.getByRole('status')).toHaveText('');
  await expect(drift.getByRole('alert')).toHaveCount(0);
});

test('Run now on a light says why its check did not run @req:PANE-019', async ({ page }) => {
  await serveStartable(page);
  await page.route('**/api/jobs/dependency-audit/run', (route) =>
    route.fulfill({ status: 429, json: { job: 'dependency-audit', error: 'it ran less than a minute ago' } }),
  );
  await page.goto('/health');

  const advisories = page.locator('#advisories');
  await advisories.getByRole('button', { name: 'Run Advisories now' }).click();
  await expect(advisories.getByRole('alert')).toHaveText("Couldn't run it: it ran less than a minute ago");
});

test('Run now on a light with two jobs starts both, and one that fails does not hide the other @req:PANE-019', async ({ page }) => {
  const says = await serveStartable(page);
  const asked: string[] = [];
  await page.route('**/api/jobs/*/run', async (route) => {
    const job = new URL(route.request().url()).pathname.split('/')[3] ?? '';
    asked.push(job);
    const error = 'it ran less than a minute ago';
    says.tiers = 'every free allowance is within our budget';
    await (job === 'billing-check' ? route.fulfill({ status: 429, json: { job, error } }) : route.fulfill({ json: { job } }));
  });
  await page.goto('/health');

  const tiers = page.locator('#free-tiers');
  await expect(tiers).toContainText('needs a look: D1 databases');
  await tiers.getByRole('button', { name: 'Run Free tiers now' }).click();
  await expect(tiers).toContainText('every free allowance is within our budget');
  await expect(tiers.getByRole('alert')).toHaveText("Couldn't run it: it ran less than a minute ago");
  expect(asked).toEqual(['free-tier-usage', 'billing-check']);
});

test('a check still on GitHub links to where a person starts it @req:PANE-019', async ({ page }) => {
  await serveStartable(page);
  await page.goto('/health');

  const downloads = page.locator('#downloads');
  await expect(downloads.getByRole('link', { name: 'Run Downloads on GitHub' })).toHaveAttribute(
    'href',
    'https://github.com/jimhillr/monorepo/actions/workflows/nightly-downloads.yml',
  );
  await expect(downloads).toContainText('It builds the games.');
  await expect(downloads.getByRole('button')).toHaveCount(0);
  // One nobody should start early has neither.
  const main = page.locator('#main-ci-cd');
  await expect(main).toBeVisible();
  await expect(main.getByTestId('run-on-github')).toHaveCount(0);
  await expect(main.getByRole('button')).toHaveCount(0);
});
