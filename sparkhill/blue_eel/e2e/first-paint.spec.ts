import { expect, test } from './csp';

/**
 * WEB-201, WEB-306: release prerenders the header and each route's page
 * into its HTML (src/prerender.rs), with the route's own title and
 * description, so search engines and agents read every page with no
 * script, and a learner sees it before the wasm runs. It shows while the
 * app hasn't drawn anything and is gone once it has. `dx serve` leaves the
 * placeholder empty, so these run against a built site (BASE_URL, after
 * deploy); src/prerender.rs's tests check the markup in CI.
 */
const PAGES = [
  { path: '/', title: 'Blue Eel · Learn to write by tracing letters', words: ['Blue Eel', 'Writing made simple!', 'Try a letter', 'For grown-ups: what an account adds'] },
  { path: '/letter', title: 'Letter practice · Blue Eel', words: ['Welcome!', 'Click start when you are ready to begin.', 'Start'] },
  { path: '/word', title: 'Word practice · Blue Eel', words: ['Welcome!', 'Start'] },
  { path: '/capital', title: 'Capital practice · Blue Eel', words: ['Welcome!', 'Start'] },
  { path: '/congratulations', title: 'Congratulations · Blue Eel', words: [] },
  { path: '/no-such-page', title: 'Page not found · Blue Eel', words: ['(404)'] },
] as const;

test.beforeEach(() => {
  test.skip(!process.env.BASE_URL, 'dx serve does not prerender; src/prerender.rs tests the markup');
});

for (const { path, words } of PAGES.filter((p) => p.words.length > 0)) {
  test(`${path} paints its page before the wasm loads @smoke`, async ({ page }) => {
    // Hold the wasm back, as a slow phone network does.
    let release!: () => void;
    const held = new Promise<void>((resolve) => (release = resolve));
    await page.route('**/*.wasm', async (route) => {
      await held;
      await route.continue();
    });
    await page.goto(path);
    const copy = page.locator('#first-paint');
    await expect(copy).toBeVisible();
    await expect(copy.locator('header')).toBeVisible();
    for (const text of words) await expect(copy.getByText(text, { exact: true }).last()).toBeVisible();
    // Its buttons wait for the app's own.
    for (const button of await copy.locator('button').all()) await expect(button).toBeDisabled();

    release();
    await expect(page.locator('#main header')).toBeVisible();
    await expect(copy).toHaveCount(0);
  });
}

test('every page carries its title, description and words in its HTML @smoke @req:SPRK-018 @eval:pages-prerendered', async ({ request }) => {
  for (const { path, title, words } of PAGES) {
    const response = await request.get(path);
    const html = await response.text();
    expect(html, path).toContain(`<title>${title}</title>`);
    expect(html, path).toContain('<div id="first-paint"><div class="shell"');
    expect(html.match(/<h1[ >]/g)?.length, `${path} has one h1`).toBe(1);
    for (const text of words) expect(html, path).toContain(`>${text}<`);
  }
});
