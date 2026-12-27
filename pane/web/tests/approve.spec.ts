import { test, expect, type Page } from '@playwright/test';

/**
 * The Approve page (decision 0014): GitHub's public API answers are faked,
 * so the test checks pane's queue, not GitHub's data or rate limit.
 */

const repo = 'https://github.com/jimhillr/monorepo';

function pull(number: number, head: string, base: string, labels: string[], draft = false) {
  return {
    number,
    title: `PR ${number}`,
    html_url: `${repo}/pull/${number}`,
    draft,
    body: `<!-- attribution -->\n_Requested by **Jim**_\n\n**Summary.** Change ${number}, see [the plan](docs/plan.md).\n\n## Testing`,
    labels: labels.map((name) => ({ name })),
    user: { login: 'jimhillr-agt' },
    head: { ref: head, sha: `sha-${number}` },
    base: { ref: base },
    created_at: '2026-11-20T00:00:00Z',
  };
}

/** What pane's Worker answers for `/ready`: the merge gate's green, unapproved ones. */
function ready(...numbers: number[]) {
  return numbers.map((number) => ({ number, head: `sha-${number}` }));
}

const pulls = [
  pull(1, 'clear', 'main', []),
  pull(2, 'costly', 'main', ['cost']),
  pull(3, 'decide', 'main', ['needs-human']),
  pull(4, 'draft', 'main', [], true),
  pull(5, 's1', 'main', []),
  pull(6, 's2', 's1', []),
];

test('the approve page lists green PRs with summaries, badges and approve links @req:PANE-011', async ({ page }) => {
  await page.route('**/api/github/**', (route) =>
    route.fulfill({
      json: route.request().url().includes('/ready')
        ? ready(1, 2, 3, 4)
        : pulls,
    }),
  );
  await page.goto('/approve');

  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Approve');
  const approve = page.getByTestId('queue-approve').locator('li');
  await expect(approve).toHaveCount(2);
  await expect(approve.first()).toHaveAttribute('data-attention', 'clear');
  await expect(approve.first()).toContainText('Change 1, see the plan.');
  await expect(approve.first().getByRole('link', { name: 'Approve on GitHub' })).toHaveAttribute(
    'href',
    `${repo}/pull/1/files`,
  );
  await expect(approve.nth(1)).toHaveAttribute('data-attention', 'look');
  await expect(approve.nth(1).locator('.badge', { hasText: 'cost' })).toBeVisible();

  await expect(approve.locator('.badge.human-review')).toHaveCount(0);

  await expect(page.getByTestId('queue-decide').locator('li')).toHaveCount(1);
  await expect(page.getByTestId('queue-stacks')).toContainText('2 pull requests on main');
  await expect(page.getByText('1 drafts not shown')).toBeVisible();
});

test('a pull request pushed to since the gate read it is not ready yet @req:PANE-011', async ({ page }) => {
  await page.route('**/api/github/**', (route) =>
    route.fulfill({
      json: route.request().url().includes('/ready') ? [...ready(1), { number: 2, head: 'older' }] : pulls,
    }),
  );
  await page.goto('/approve');
  await expect(page.getByTestId('queue-approve').locator('li')).toHaveCount(1);
  await expect(page.getByTestId('queue-counts')).toContainText('1 to approve');
  await expect(page.getByTestId('queue-counts')).toContainText('3 waiting on checks or landing');
});

test('a human-review PR waits in the approve group with its own badge @req:PANE-011', async ({ page }) => {
  const held = [pull(7, 'red', 'main', ['human-review']), pull(8, 'plain', 'main', [])];
  await page.route('**/api/github/**', (route) =>
    route.fulfill({
      json: route.request().url().includes('/ready')
        ? ready(7, 8)
        : held,
    }),
  );
  await page.goto('/approve');

  const approve = page.getByTestId('queue-approve').locator('li');
  await expect(approve).toHaveCount(2);
  await expect(approve.first()).toContainText('PR 8');
  await expect(approve.nth(1)).toHaveAttribute('data-attention', 'look');
  await expect(approve.nth(1).locator('.badge.human-review')).toHaveText('human-review');
  await expect(page.getByTestId('queue-decide')).toHaveCount(0);
});

test('the approve page says when GitHub refuses @req:PANE-011', async ({ page }) => {
  page.on('console', () => {});
  await page.route('**/api/github/**', (route) =>
    route.fulfill({ status: 403, json: { message: 'API rate limit exceeded' } }),
  );
  await page.goto('/approve');

  await expect(page.getByRole('alert')).toContainText('used up');
  await expect(page.getByRole('button', { name: 'Try again' })).toBeVisible();
});

test('one failed read keeps the last list and says why @req:PANE-011', async ({ page }) => {
  let down = false;
  await page.route('**/api/github/**', (route) =>
    down
      ? route.fulfill({ status: 503, json: { error: "pane can't ask GitHub: PANE_APP_KEY isn't set" } })
      : route.fulfill({
          json: route.request().url().includes('/ready') ? ready(1) : pulls,
        }),
  );
  await page.goto('/approve');
  const approve = page.getByTestId('queue-approve').locator('li');
  await expect(approve).toHaveCount(1);

  down = true;
  await page.reload();
  await expect(page.getByRole('alert')).toContainText("PANE_APP_KEY isn't set (503)");
  await expect(page.getByRole('alert')).toContainText('This is the last list that loaded');
  await expect(approve).toHaveCount(1);

  down = false;
  const again = page.getByRole('button', { name: 'Try again' });
  expect((await again.boundingBox())?.height).toBeGreaterThanOrEqual(44);
  await again.click();
  await expect(page.getByRole('alert')).toHaveCount(0);
  await expect(approve).toHaveCount(1);
});

const merged = {
  total_count: 2,
  items: [
    {
      number: 21,
      title: 'pane: a merged change',
      html_url: `${repo}/pull/21`,
      body: '**Summary.** Merged without review.',
      labels: [],
      user: { login: 'jimhillr-agt' },
      pull_request: { merged_at: '2026-11-27T12:00:00Z' },
    },
    {
      number: 22,
      title: 'Tidy the docs',
      html_url: `${repo}/pull/22`,
      body: 'Tidy.',
      labels: [{ name: 'security' }],
      user: { login: 'jimhillr-agt' },
      pull_request: { merged_at: '2026-11-27T13:00:00Z' },
    },
  ],
};

/** `main`'s landing commits: the gate's trailers say who approved each PR. */
const commits = [
  {
    commit: {
      message: `pane: a merged change (#21)\n\nMerge-request: ${repo}/pull/21\nApproved-by: jimhillr-reviewer-app[bot] <github:jimhillr-reviewer-app[bot]> at 2026-11-27T11:00:00Z`,
    },
  },
  {
    commit: {
      message: `Tidy the docs (#22)\n\nMerge-request: ${repo}/pull/22\nApproved-by: jimhillr <github:jimhillr> at 2026-11-27T12:30:00Z`,
    },
  },
];

const reviews = [
  {
    state: 'APPROVED',
    body: 'Approved by `jimhillr-reviewer-app` (rule: `product-plane-agent`, v1): all checks green.',
    user: { login: 'jimhillr-reviewer-app[bot]' },
  },
];

function fakeGithub(url: string) {
  if (url.includes('/merged')) return merged;
  if (url.includes('/commits')) return commits;
  if (url.includes('/reviews')) return reviews;
  return [];
}

test('merged PRs are acknowledged after the fact or flagged @req:PANE-012', async ({ page }) => {
  await page.route('**/api/github/**', (route) => route.fulfill({ json: fakeGithub(route.request().url()) }));
  await page.goto('/acknowledge');

  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Acknowledge');
  // It opens on the second pass: only #21, which no person approved, with its rule.
  const rows = page.getByTestId('ack-list').locator('li');
  await expect(rows).toHaveCount(1);
  await expect(rows.first()).toContainText('#21');
  await expect(rows.first().getByTestId('ack-approval')).toHaveText(
    'Auto-approved by jimhillr-reviewer-app[bot], rule product-plane-agent',
  );
  await expect(rows.first().getByRole('link', { name: 'Flag for follow-up' })).toHaveAttribute(
    'href',
    /^https:\/\/github\.com\/jimhillr\/monorepo\/new\/main\?filename=pane%2Fissues%2Ffollow-up-pr-21\.md&value=/,
  );

  // Every merged PR, newest first; the security label is orange.
  await page.getByRole('button', { name: /merged to acknowledge/ }).click();
  await expect(rows).toHaveCount(2);
  await expect(rows.first()).toHaveAttribute('data-attention', 'look');

  await rows.first().getByRole('button', { name: 'Acknowledge' }).click();
  await expect(rows).toHaveCount(1);
  await page.reload();
  await expect(page.getByTestId('ack-list').locator('li')).toHaveCount(1);
  await expect(page.getByTestId('ack-approval')).toBeVisible();

  await page.getByRole('button', { name: 'Acknowledge all 1' }).click();
  await expect(page.getByText('Every auto-approved pull request is reviewed.')).toBeVisible();
});

test('Today counts the auto-approved PRs left to review @req:PANE-012', async ({ page }) => {
  await page.route('**/api/github/**', (route) => route.fulfill({ json: fakeGithub(route.request().url()) }));
  await page.goto('/');

  const tile = page.getByTestId('today-auto-approved');
  await expect(tile).toHaveText('1 auto-approved to review');
  await tile.getByRole('link').click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Acknowledge');
});

/** Pane keeps the filter bar's choice here (`src/scope.rs`). */
async function showOnly(page: Page, projects: string[]) {
  await page.addInitScript(
    (json) => localStorage.setItem('pane.scope.v1', json),
    JSON.stringify({ planes: [], projects }),
  );
}

const folders: Record<string, { folders: string[]; more?: boolean }> = {
  1: { folders: ['bear_down', 'pane'] },
  2: { folders: ['bear_down'] },
  3: { folders: ['', '.github'] },
  4: { folders: ['pane'] },
  5: { folders: ['chores'] },
  6: { folders: ['pane'] },
};

test('the filter bar narrows Approve to the pull requests that change the projects shown @req:PANE-011 @req:PANE-021', async ({
  page,
}) => {
  const asked: string[] = [];
  await page.route('**/api/github/**', (route) => {
    const url = route.request().url();
    if (url.includes('/folders/')) {
      asked.push(url.split('/folders/')[1]);
      return route.fulfill({ json: folders });
    }
    return route.fulfill({
      json: url.includes('/ready') ? ready(1, 2, 3) : pulls,
    });
  });
  await page.goto('/approve');
  const approve = page.getByTestId('queue-approve').locator('li');
  await expect(approve).toHaveCount(2);
  // Nothing is narrowed, so GitHub isn't asked what they change.
  expect(asked).toEqual([]);

  const picker = page.getByTestId('scope-projects');
  await picker.locator('summary').click();
  await picker.getByLabel('pane', { exact: true }).check();
  await expect(approve).toHaveCount(1);
  await expect(approve).toContainText('PR 1');
  await expect(page.getByTestId('queue-counts')).toContainText('0 need a decision');
  await expect(page.getByTestId('queue-decide')).toHaveCount(0);
  // One of the stack's two changes pane, so the stack shows, whole.
  await expect(page.getByTestId('queue-stacks')).toContainText('2 pull requests on main');
  await expect(page.getByText('1 drafts not shown')).toBeVisible();
  await expect(page.getByTestId('scope-note')).toHaveCount(0);

  // A root file and .github are Repo-wide. Another choice asks nothing again.
  await picker.getByLabel('pane', { exact: true }).uncheck();
  await picker.getByLabel('Repo-wide', { exact: true }).check();
  await expect(page.getByTestId('queue-decide').locator('li')).toContainText('PR 3');
  await expect(page.getByText('Nothing is waiting for your approval.')).toBeVisible();
  expect(new Set(asked)).toEqual(new Set(['1,2,3,4,5,6']));
});

test('Approve shows every pull request, and says so, when it cannot read what they change @req:PANE-021', async ({
  page,
}) => {
  await showOnly(page, ['pane']);
  await page.route('**/api/github/**', (route) => {
    const url = route.request().url();
    if (url.includes('/folders/')) return route.fulfill({ status: 502, json: { error: 'no' } });
    return route.fulfill({
      json: url.includes('/ready') ? ready(1, 2) : pulls,
    });
  });
  await page.goto('/approve');
  await expect(page.getByTestId('scope-note')).toContainText("couldn't read what they change");
  await expect(page.getByTestId('queue-approve').locator('li')).toHaveCount(2);
});

test('the filter bar narrows Acknowledge and its count on Today @req:PANE-012 @req:PANE-021', async ({ page }) => {
  await showOnly(page, ['pane']);
  // The snapshot knows what #21 changed; #22 merged after it was built.
  await page.route('**/data/snapshot.json', async (route) => {
    const response = await route.fetch();
    const snapshot = await response.json();
    await route.fulfill({ response, json: { ...snapshot, landed: { 21: { folders: ['bear_down'] } } } });
  });
  const asked: string[] = [];
  await page.route('**/api/github/**', (route) => {
    const url = route.request().url();
    if (url.includes('/folders/')) {
      asked.push(url.split('/folders/')[1]);
      return route.fulfill({ json: { 22: { folders: ['pane'] } } });
    }
    return route.fulfill({ json: fakeGithub(url) });
  });
  await page.goto('/');
  await expect(page.getByTestId('today-auto-approved')).toHaveText('0 auto-approved to review');

  await page.goto('/acknowledge');
  await expect(page.getByText('Every auto-approved pull request is reviewed.')).toBeVisible();
  await page.getByRole('button', { name: /merged to acknowledge/ }).click();
  const rows = page.getByTestId('ack-list').locator('li');
  await expect(rows).toHaveCount(1);
  await expect(rows).toContainText('#22');
  // Acknowledging all takes only what is shown.
  await page.getByRole('button', { name: 'Acknowledge all 1' }).click();
  await page.getByTestId('scope-clear').click();
  await expect(rows).toHaveCount(1);
  await expect(rows).toContainText('#21');
  expect(new Set(asked)).toEqual(new Set(['22']));
});
