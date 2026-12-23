import { test, expect, consent, type Page } from './app';
import AxeBuilder from '@axe-core/playwright';

/**
 * The design system's consent banner on Bear Down (design_system decision
 * 0001, point 5): a first visit asks about experiments and measurement,
 * stores and sends nothing that needs consent until the visitor agrees,
 * and the footer's Privacy choices change or withdraw the answer.
 */
// These tests are about the first visit, so the visitor hasn't answered yet.
test.use({ freshVisit: true });

async function stubTelemetry(page: Page): Promise<Record<string, unknown>[]> {
  const events: Record<string, unknown>[] = [];
  await page.route('**/jimhillr-telemetry.*/event', async (route) => {
    events.push(JSON.parse(route.request().postData() ?? 'null'));
    await route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } });
  });
  return events;
}

const banner = (page: Page) => page.getByRole('region', { name: 'Your consent' });
const answer = (page: Page) =>
  page.evaluate(() => JSON.parse(localStorage.getItem('jimhillr.consent.v1') ?? 'null'));
const consentKeys = (page: Page) =>
  page.evaluate(() => [
    ...Object.keys(localStorage).filter((k) => k === 'bear_down.ab_id' || k === 'jimhillr.consent.v1'),
    ...Object.keys(sessionStorage).filter((k) => k.startsWith('bear_down.seen')),
  ]);

test('a first visit asks, and stores and sends nothing that needs consent', { tag: '@smoke' }, async ({ page }) => {
  const events = await stubTelemetry(page);
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  const ask = banner(page);
  await expect(ask).toBeVisible();
  for (const name of ['Accept', 'Reject', 'Choose']) {
    await expect(ask.getByRole('button', { name, exact: true })).toBeVisible();
  }
  await expect(ask.getByText('Experiments')).toBeVisible();
  await expect(ask.getByText('Measurement')).toBeVisible();
  // The page works before any answer: switching tabs keeps nothing and reports nothing.
  await page.getByRole('button', { name: 'Make the playoffs' }).click();
  await expect(page.locator('.explain')).toContainText('playoff chance');
  expect(await consentKeys(page)).toEqual([]);
  expect(events.filter((e) => e.kind === 'exposure')).toHaveLength(0);
});

test('Reject is kept, and the banner does not ask again', async ({ page }) => {
  await stubTelemetry(page);
  await page.goto('/');
  await banner(page).getByRole('button', { name: 'Reject', exact: true }).click();
  await expect(banner(page)).toBeHidden();
  expect(await answer(page)).toMatchObject({ granted: [] });
  await page.reload();
  await expect(page.locator('li.game').first()).toBeVisible();
  await expect(banner(page)).toBeHidden();
  expect(await page.evaluate(() => localStorage.getItem('bear_down.ab_id'))).toBeNull();
});

test('Accept turns on the experiment and its measurement', async ({ page }) => {
  const events = await stubTelemetry(page);
  await page.goto('/');
  await banner(page).getByRole('button', { name: 'Accept', exact: true }).click();
  await expect(banner(page)).toBeHidden();
  expect(await answer(page)).toMatchObject({ granted: ['measurement', 'experiment'] });
  await page.reload();
  await expect(page.locator('li.game').first()).toBeVisible();
  await expect.poll(() => page.evaluate(() => localStorage.getItem('bear_down.ab_id'))).toMatch(/^[0-9a-f]{13}$/);
  await expect.poll(() => events.filter((e) => e.kind === 'exposure').length).toBe(1);
});

test('Choose starts with nothing ticked and saves only what is ticked', async ({ page }) => {
  await stubTelemetry(page);
  await page.goto('/');
  const ask = banner(page);
  await ask.getByRole('button', { name: 'Choose', exact: true }).click();
  await expect(ask.getByRole('button', { name: 'Choose', exact: true })).toHaveAttribute('aria-expanded', 'true');
  const boxes = ask.getByRole('checkbox');
  await expect(boxes).toHaveCount(2);
  for (const box of await boxes.all()) await expect(box).not.toBeChecked();
  await ask.getByRole('checkbox', { name: /Experiments/ }).check();
  await ask.getByRole('button', { name: 'Save choices' }).click();
  await expect(banner(page)).toBeHidden();
  expect(await answer(page)).toMatchObject({ granted: ['experiment'] });
});

test('Privacy choices withdraw consent and remove what it kept', async ({ page }) => {
  await consent(page, ['experiment', 'measurement']);
  await stubTelemetry(page);
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  await expect(banner(page)).toBeHidden();
  await expect.poll(() => page.evaluate(() => localStorage.getItem('bear_down.ab_id'))).not.toBeNull();
  await page.getByText('Privacy choices', { exact: true }).click();
  const panel = page.getByRole('region', { name: 'Privacy choices' });
  const experiments = panel.getByRole('checkbox', { name: /Experiments/ });
  await expect(experiments).toBeChecked();
  await experiments.uncheck();
  await panel.getByRole('button', { name: 'Save choices' }).click();
  await expect(panel.getByRole('status')).toHaveText('Saved.');
  expect(await answer(page)).toMatchObject({ granted: ['measurement'] });
  expect(await page.evaluate(() => localStorage.getItem('bear_down.ab_id'))).toBeNull();
});

test('Global Privacy Control shows no banner and locks the choices', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'globalPrivacyControl', { get: () => true });
  });
  await stubTelemetry(page);
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  await expect(banner(page)).toBeHidden();
  await page.getByText('Privacy choices', { exact: true }).click();
  const panel = page.getByRole('region', { name: 'Privacy choices' });
  await expect(panel).toContainText('Global Privacy Control');
  await expect(panel.getByRole('checkbox', { name: /Experiments/ })).toBeDisabled();
});

test('the banner meets WCAG 2.2 AA', async ({ page }) => {
  await stubTelemetry(page);
  await page.goto('/');
  const tags = ['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa'];
  await banner(page).getByRole('button', { name: 'Choose', exact: true }).click();
  const ask = await new AxeBuilder({ page }).include('.ds-consent').withTags(tags).analyze();
  expect(ask.violations).toEqual([]);
  // With the banner open, the end of the page still scrolls clear of it.
  const footer = page.getByText('Privacy choices', { exact: true });
  await footer.evaluate((el) => el.scrollIntoView({ block: 'end' }));
  await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
  const covered = await footer.evaluate((el) => {
    const box = el.getBoundingClientRect();
    const top = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);
    return !el.contains(top);
  });
  expect(covered).toBe(false);
  await footer.click();
  const panel = await new AxeBuilder({ page }).include('.ds-consent-panel').withTags(tags).analyze();
  expect(panel.violations).toEqual([]);
});
