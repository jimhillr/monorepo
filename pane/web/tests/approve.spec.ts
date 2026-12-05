import { test, expect } from '@playwright/test';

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
    head: { ref: head },
    base: { ref: base },
    created_at: '2026-11-20T00:00:00Z',
  };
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
  await page.route('https://api.github.com/**', (route) =>
    route.fulfill({
      json: route.request().url().includes('/search/')
        ? { total_count: 4, items: [1, 2, 3, 4].map((number) => ({ number })) }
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

test('a human-review PR waits in the approve group with its own badge @req:PANE-011', async ({ page }) => {
  const held = [pull(7, 'red', 'main', ['human-review']), pull(8, 'plain', 'main', [])];
  await page.route('https://api.github.com/**', (route) =>
    route.fulfill({
      json: route.request().url().includes('/search/')
        ? { total_count: 2, items: [7, 8].map((number) => ({ number })) }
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
  await page.route('https://api.github.com/**', (route) =>
    route.fulfill({ status: 403, json: { message: 'API rate limit exceeded' } }),
  );
  await page.goto('/approve');

  await expect(page.getByRole('alert')).toContainText('used up');
  await expect(page.getByRole('button', { name: 'Try again' })).toBeVisible();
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
  if (url.includes('/search/')) return merged;
  if (url.includes('/commits')) return commits;
  if (url.includes('/reviews')) return reviews;
  return [];
}

test('merged PRs are acknowledged after the fact or flagged @req:PANE-012', async ({ page }) => {
  await page.route('https://api.github.com/**', (route) => route.fulfill({ json: fakeGithub(route.request().url()) }));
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
  await page.route('https://api.github.com/**', (route) => route.fulfill({ json: fakeGithub(route.request().url()) }));
  await page.goto('/');

  const tile = page.getByTestId('today-auto-approved');
  await expect(tile).toHaveText('1 auto-approved to review');
  await tile.getByRole('link').click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Acknowledge');
});
