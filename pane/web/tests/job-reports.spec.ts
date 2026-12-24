import { test, expect, type Page } from '@playwright/test';

/**
 * The Money page's Free tiers and Vendor billing sections (PANE-017), from
 * the job engine's daily reports at /api/v1/jobs/<job>. Both routes are
 * served here, so the tests don't depend on a real run.
 */

const hoursAgo = (hours: number) => new Date(Date.now() - hours * 3600 * 1000).toISOString();

const usage = (taken_at: string, errors: string[] = []) => ({
  version: 2,
  taken_at,
  red: 0,
  yellow: 1,
  items: [
    { item: 'Cloudflare Workers', used: 21, budget: 25, free: 100, yellow_at: 20, red_at: 25, limit: '100', status: 'yellow', note: '' },
    { item: 'Workers requests, busiest day of 7', used: 41250, budget: null, free: 333000, yellow_at: 166500, red_at: 266400, limit: '333000', status: 'green', note: '' },
    { item: 'R2 buckets', used: null, budget: 5, free: 1000000, yellow_at: null, red_at: null, limit: '1000000', status: 'skipped', note: '' },
  ],
  errors,
});

const billing = (taken_at: string) => ({
  version: 1,
  taken_at,
  red: 0,
  yellow: 0,
  skipped: 1,
  items: [
    { vendor: 'Cloudflare', check: 'subscriptions commit/month', status: 'green', amount_usd: 5, budget_usd: 10, period: 'month', detail: 'subscriptions commit/month: $5.00 of $10.00/month budget' },
    { vendor: 'GitHub', check: 'credentials', status: 'skipped', amount_usd: null, budget_usd: 0, period: 'month', detail: 'GITHUB_BILLING_READ_TOKEN or GITHUB_BILLING_USER unset' },
  ],
});

async function serve(page: Page, job: string, answer: { status?: number; json: unknown }) {
  await page.route(`**/api/v1/jobs/${job}`, (route) => route.fulfill(answer));
}

test('Money shows both daily cost reports and when they were read @req:PANE-017', async ({ page }) => {
  await serve(page, 'free-tier-usage', { json: usage(hoursAgo(3), ['R2 buckets: HTTP 403']) });
  await serve(page, 'billing-check', { json: billing(hoursAgo(3)) });
  await page.goto('/money');

  const tiers = page.getByTestId('free-tiers');
  await expect(tiers.getByTestId('job-taken')).toHaveText('Read 3 hours ago.');
  await expect(tiers.getByRole('row', { name: /^Cloudflare Workers/ })).toContainText('Close to budget');
  await expect(tiers.getByRole('row', { name: /^Workers requests/ })).toContainText('41,250');
  // A row the job couldn't read never looks fine, and the page says why.
  await expect(tiers.getByRole('row', { name: /^R2 buckets/ })).toContainText('Not checked');
  await expect(tiers.getByTestId('free-tiers-errors')).toContainText('R2 buckets: HTTP 403');

  const vendors = page.getByTestId('vendor-billing');
  await expect(vendors.getByRole('row', { name: /^Cloudflare/ })).toContainText('Within budget');
  await expect(vendors.getByRole('row', { name: /^GitHub/ })).toContainText('Not checked');
});

test('Money says so when a report is missing or old @req:PANE-017', async ({ page }) => {
  await serve(page, 'free-tier-usage', { json: usage(hoursAgo(80)) });
  await serve(page, 'billing-check', { status: 404, json: { error: 'no report yet' } });
  await page.goto('/money');

  await expect(page.getByTestId('free-tiers').getByTestId('job-taken')).toContainText('3 days ago, so the job has stopped reporting');
  await expect(page.getByTestId('vendor-billing').getByTestId('job-no-report')).toHaveText("No report yet. The job hasn't run.");
});

test('Run now starts a check and shows its new report @req:PANE-019', async ({ page }) => {
  let taken = hoursAgo(20);
  let finish = () => {};
  const running = new Promise<void>((done) => (finish = done));
  await page.route('**/api/v1/jobs/free-tier-usage', (route) => route.fulfill({ json: usage(taken) }));
  await serve(page, 'billing-check', { json: billing(hoursAgo(20)) });
  await page.route('**/api/jobs/free-tier-usage/run', async (route) => {
    expect(route.request().method()).toBe('POST');
    expect(route.request().headers()['content-type']).toContain('application/json');
    await running;
    taken = new Date().toISOString();
    await route.fulfill({ json: { job: 'free-tier-usage' } });
  });
  await page.goto('/money');

  const tiers = page.getByTestId('free-tiers');
  await expect(tiers.getByTestId('job-taken')).toHaveText('Read 20 hours ago.');
  const button = tiers.getByRole('button', { name: 'Run the free tiers check now' });
  await button.click();
  await expect(tiers.getByRole('status')).toHaveText('Running. This can take up to a minute.');
  await expect(button).toHaveAttribute('aria-disabled', 'true');
  finish();
  await expect(tiers.getByTestId('job-taken')).not.toContainText('20 hours');
  await expect(tiers.getByRole('status')).toHaveText('');
  await expect(tiers.getByRole('alert')).toHaveCount(0);
});

test('Run now says why a check did not start @req:PANE-019', async ({ page }) => {
  await serve(page, 'free-tier-usage', { json: usage(hoursAgo(3)) });
  await serve(page, 'billing-check', { json: billing(hoursAgo(3)) });
  await page.route('**/api/jobs/billing-check/run', (route) =>
    route.fulfill({ status: 429, json: { job: 'billing-check', error: 'it ran less than a minute ago; try again in 40 seconds' } }),
  );
  await page.goto('/money');

  const vendors = page.getByTestId('vendor-billing');
  await vendors.getByRole('button', { name: 'Run the vendor billing check now' }).click();
  await expect(vendors.getByRole('alert')).toHaveText("Couldn't run it: it ran less than a minute ago; try again in 40 seconds");
  // The report it had stays on the page.
  await expect(vendors.getByRole('row', { name: /^Cloudflare/ })).toContainText('Within budget');
});
