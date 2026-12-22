import { expect, test } from './csp';

/**
 * Standards decision 0044 item 5: the release fetches the experts' pages
 * as their own wasm file (src/experts/split.rs), so a learner's download
 * leaves them out and an adult gets them on their first experts' page.
 * `dx serve` doesn't split, so these run against a built site (BASE_URL,
 * after deploy, or `dist/public` served from `../blue_eel_cloudflare`'s
 * release).
 */
test.beforeEach(() => {
  test.skip(!process.env.BASE_URL, 'dx serve does not split the wasm');
});

/** Every wasm file the page asks for, by file name. */
function wasmFiles(page: import('@playwright/test').Page): string[] {
  const files: string[] = [];
  page.on('request', (request) => {
    const name = new URL(request.url()).pathname.split('/').pop() ?? '';
    if (name.endsWith('.wasm')) files.push(name);
  });
  return files;
}

test('a learner downloads the app without the experts\' pages @smoke', async ({ page }) => {
  const files = wasmFiles(page);
  await page.goto('/letter');
  await expect(page.locator('#main header')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Start' })).toBeEnabled();
  expect(files.filter((name) => name.startsWith('blue_eel_bg'))).toHaveLength(1);
  expect(files.filter((name) => !name.startsWith('blue_eel_bg'))).toEqual([]);
});

test('an experts\' page fetches its part and draws @smoke', async ({ page }) => {
  const files = wasmFiles(page);
  await page.goto('/experts');
  await expect(page.getByRole('heading', { name: 'Experts', level: 1 })).toBeVisible();
  await expect(page.locator('#main').getByRole('button', { name: 'Sign in' })).toBeVisible();
  expect(files.some((name) => name.startsWith('module_'))).toBe(true);
});
