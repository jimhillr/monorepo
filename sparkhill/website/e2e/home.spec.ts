import { test, expect, type Page } from '@playwright/test';

/**
 * Smoke tests of the exported home page, at desktop and phone widths (the
 * two projects in playwright.config.ts). They catch what the Rust SSR tests
 * can't: a broken hydration, a static file that 404s, a layout that breaks.
 *
 * Tests tagged `@smoke` also run in desktop Chromium against the live site
 * after each deploy (BASE_URL, see playwright.config.ts), so they must only
 * read the site: no routing, no state they leave behind.
 */

const SECTIONS = ['what-we-do', 'who-we-are', 'how-we-do-it'];

/** Where Contact Us goes: Spark Hill's Nextdoor page, which takes messages. */
const CONTACT_URL = 'https://nextdoor.com/pages/private-reading-tutor-oceanside-ca/';

/**
 * The site under test: the local export, or the live site in a smoke run.
 * A failed request to it is a problem; one to anywhere else is not ours.
 */
function siteOrigin(): string {
  return new URL(test.info().project.use.baseURL ?? 'http://localhost').origin;
}

/**
 * Opens the home page and returns the list of problems seen on it (page
 * errors, console errors, requests to the site that failed), which keeps growing
 * as the test goes on, so tests check it last.
 */
async function openHome(page: Page, path = '/'): Promise<string[]> {
  const problems: string[] = [];
  page.on('pageerror', (err) => problems.push(`page error: ${err.message}`));
  page.on('console', (msg) => {
    if (msg.type() === 'error') problems.push(`console error: ${msg.text()} at ${msg.location().url}`);
  });
  const origin = siteOrigin();
  page.on('response', (res) => {
    if (res.url().startsWith(origin) && res.status() >= 400) {
      problems.push(`${res.status()} ${res.url()}`);
    }
  });
  await page.goto(path);
  await page.waitForLoadState('networkidle');
  return problems;
}

/**
 * Waits for the section to reach the top of the window, as a link to it
 * should leave it, not just somewhere on screen. The page scrolls smoothly,
 * so this polls until it gets there.
 */
async function expectAtTop(page: Page, id: string) {
  const section = page.locator(`#${id}`);
  await expect(section).toBeInViewport();
  await expect.poll(async () => Math.abs(Math.round((await section.boundingBox())?.y ?? -1))).toBe(0);
}

test.describe('home page', () => {
  test('a visitor arriving at / sees the home page with no errors @smoke @req:SPRK-019', async ({ page }) => {
    const problems = await openHome(page);
    await expect(page).toHaveURL(/\/en-US\/?$/);
    await expect(page).toHaveTitle('Spark Hill - Reading Instruction');
    await expect(page.locator('meta[name="description"]')).toHaveAttribute('content', /readers/i);
    await expect(page.locator('meta[property="og:image"]')).toHaveAttribute('content', /^https:\/\//);
    await expect(page.getByRole('heading', { level: 1 }).first()).toBeVisible();
    await expect(page.locator('main')).toHaveCount(1);
    for (const id of [...SECTIONS, 'testimonials']) {
      await expect(page.locator(`#${id}`)).toBeAttached();
    }
    expect(problems).toEqual([]);
  });

  test('/ answers 301 to the home page @smoke @req:SPRK-019', async ({ request }) => {
    const response = await request.get('/', { maxRedirects: 0 });
    expect(response.status()).toBe(301);
    expect(response.headers()['location']).toBe('/en-US/');
  });

  test('the page hydrates into the Perseus app without changing it @smoke @req:SPRK-019', async ({ page }) => {
    const wasm = page.waitForResponse((res) => res.url().endsWith('/.perseus/bundle.wasm'));
    const problems = await openHome(page);
    expect((await wasm).status()).toBe(200);
    // A failed hydration either throws (a page error) or renders the page a
    // second time next to the exported HTML.
    await expect(page.locator('main')).toHaveCount(1);
    await expect(page.getByRole('heading', { level: 1 })).toHaveCount(1);
    await expect(page.getByRole('heading', { level: 2 })).toHaveCount(4);
    await expect(page.getByText('Everyone deserves to read')).toHaveCount(1);
    expect(problems).toEqual([]);
  });

  test('every stylesheet loads and styles the page @smoke @req:SPRK-019', async ({ page }) => {
    const problems = await openHome(page);
    const sheets = await page.evaluate(() =>
      Array.from(document.styleSheets).map((s) => s.href).filter((href) => href),
    );
    expect(sheets).toHaveLength(3);
    // bg-sky-900 on the nav comes from the stylesheets: unstyled it is clear.
    const navBackground = await page.locator('nav').evaluate((el) => getComputedStyle(el).backgroundColor);
    expect(navBackground).not.toBe('rgba(0, 0, 0, 0)');
    // index.css styles the section h2s as large as the prose h1 (2.25em).
    const sectionHeading = await page.locator('#what-we-do').evaluate((el) => getComputedStyle(el).fontSize);
    expect(sectionHeading).toBe('36px');
    // theme.css's @font-face: the page's own font, not a fallback.
    expect(await page.evaluate(async () => (await document.fonts.load('16px Niramit')).length)).toBe(1);
    expect(problems).toEqual([]);
  });

  test('every image loads @smoke @req:SPRK-019', async ({ page }) => {
    const problems = await openHome(page);
    const images = page.locator('img');
    await expect(images).toHaveCount(2);
    for (const img of await images.all()) {
      await img.scrollIntoViewIfNeeded();
      await expect
        .poll(() => img.evaluate((el: HTMLImageElement) => el.complete && el.naturalWidth > 0))
        .toBe(true);
    }
    expect(problems).toEqual([]);
  });

  test('the page fits the screen width @smoke @req:SPRK-019', async ({ page }) => {
    const problems = await openHome(page);
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow).toBeLessThanOrEqual(0);
    expect(problems).toEqual([]);
  });

  test('the footer has the copyright line, with this year from the device @req:SPRK-019', async ({ page }) => {
    await page.clock.setFixedTime(new Date('2031-06-01T12:00:00Z'));
    const problems = await openHome(page);
    await expect(page.getByText('©')).toHaveText('© 2031 Jim Hill');
    expect(problems).toEqual([]);
  });

  test('a section link opened directly lands on its section', async ({ page }) => {
    const problems = await openHome(page, '/en-US/#how-we-do-it');
    await expectAtTop(page, 'how-we-do-it');
    expect(problems).toEqual([]);
  });

  test('a section link still lands on its section when the app replaces the page', async ({ page }) => {
    // Perseus renders new nodes over the exported page, and a browser that
    // hadn't scrolled to the exported section by then never did (about one
    // load in three in headless Chromium). Taking the id off the exported
    // section makes that case certain: only the app's own page has it.
    await page.route('**/en-US/', async (route) => {
      const response = await route.fetch();
      const body = (await response.text()).replace(/id="?how-we-do-it"?/, '');
      await route.fulfill({ response, body });
    });
    const problems = await openHome(page, '/en-US/#how-we-do-it');
    await expect(page.locator('#how-we-do-it')).toBeInViewport();
    expect(problems).toEqual([]);
  });
});

test.describe('nav on desktop', () => {
  test.skip(({ isMobile }) => isMobile, 'the section links are hidden below md');

  for (const id of SECTIONS) {
    test(`the nav link to #${id} scrolls to its section`, async ({ page }) => {
      const problems = await openHome(page);
      await page.locator(`nav a[href$="#${id}"]`).click();
      await expect(page).toHaveURL(new RegExp(`/en-US/#${id}$`));
      await expectAtTop(page, id);
      expect(problems).toEqual([]);
    });
  }

  test('a section link keeps the stylesheets it has', async ({ page }) => {
    // Perseus draws the page again when the address changes. Stylesheets in
    // the page's own head were removed and loaded again, so the page went
    // unstyled for a moment; they belong in the shell (`shell` in index.rs).
    // From /en-US/ itself, so the click stays on the same document.
    const problems = await openHome(page, '/en-US/');
    await page.evaluate(() => {
      for (const link of Array.from(document.querySelectorAll('link[rel=stylesheet]'))) {
        link.setAttribute('data-kept', '');
      }
    });
    await page.locator('nav a[href$="#who-we-are"]').click();
    await expectAtTop(page, 'who-we-are');
    await expect(page.locator('link[rel=stylesheet]')).toHaveCount(3);
    await expect(page.locator('link[rel=stylesheet][data-kept]')).toHaveCount(3);
    expect(problems).toEqual([]);
  });
});

test.describe('nav on a phone', () => {
  test.skip(({ isMobile }) => !isMobile, 'phone layout only');

  test('shows the name and Contact Us but not the section links @req:SPRK-020', async ({ page }) => {
    const problems = await openHome(page);
    const nav = page.locator('nav');
    await expect(nav.getByRole('link', { name: 'Spark Hill' })).toBeVisible();
    await expect(nav.getByRole('link', { name: 'Contact Us' })).toBeVisible();
    for (const id of SECTIONS) {
      await expect(nav.locator(`a[href$="#${id}"]`)).toBeHidden();
    }
    expect(problems).toEqual([]);
  });
});

test.describe('contact', () => {
  test('Contact Us in the header and at the foot opens the Nextdoor page in a new tab @smoke @req:SPRK-020', async ({ page }) => {
    const problems = await openHome(page);
    const contact = page.getByRole('link', { name: 'Contact Us' });
    await expect(contact).toHaveCount(2);
    for (const link of await contact.all()) {
      await link.scrollIntoViewIfNeeded();
      await expect(link).toBeVisible();
      await expect(link).toHaveAttribute('href', CONTACT_URL);
      await expect(link).toHaveAttribute('target', '_blank');
      await expect(link).toHaveAttribute('rel', /\bnoopener\b/);
    }
    expect(problems).toEqual([]);
  });
});

test.describe('a page that does not exist', () => {
  for (const path of ['/no-such-page', '/en-US/no-such-page']) {
    test(`${path} answers 404 with a way back home @smoke @req:SPRK-022`, async ({ page }) => {
      const problems: string[] = [];
      const origin = siteOrigin();
      page.on('pageerror', (err) => problems.push(`page error: ${err.message}`));
      page.on('response', (res) => {
        // The page itself is meant to be a 404; anything it loads isn't.
        if (res.url().startsWith(origin) && res.status() >= 400 && !res.url().endsWith(path)) {
          problems.push(`${res.status()} ${res.url()}`);
        }
      });
      const response = await page.goto(path);
      expect(response?.status()).toBe(404);
      await page.waitForLoadState('networkidle');
      await expect(page).toHaveTitle('Page not found');
      await expect(page.getByRole('heading', { name: 'Page not found' })).toBeVisible();
      await page.getByRole('link', { name: 'Go to the home page' }).click();
      await expect(page).toHaveURL(/\/en-US\/?$/);
      await expect(page.getByText('Everyone deserves to read')).toBeVisible();
      expect(problems).toEqual([]);
    });
  }
});

test.describe('files for search engines and agents', () => {
  test('robots.txt, sitemap.xml and llms.txt are served from the root', async ({ request }) => {
    const robots = await request.get('/robots.txt');
    expect(robots.status()).toBe(200);
    expect(await robots.text()).toContain('User-agent: GPTBot\nDisallow: /');
    expect(await robots.text()).toContain('Sitemap: https://sparkhill.jimhillr.com/sitemap.xml');
    const sitemap = await request.get('/sitemap.xml');
    expect(sitemap.status()).toBe(200);
    expect(await sitemap.text()).toContain('<loc>https://sparkhill.jimhillr.com/en-US/</loc>');
    const llms = await request.get('/llms.txt');
    expect(llms.status()).toBe(200);
    expect(await llms.text()).toMatch(/^# Spark Hill\n\n> /);
  });

  test('the home page keeps one canonical link and its JSON-LD after the app loads', async ({ page }) => {
    const problems = await openHome(page);
    await expect(page.locator('link[rel="canonical"]')).toHaveCount(1);
    await expect(page.locator('link[rel="canonical"]')).toHaveAttribute('href', 'https://sparkhill.jimhillr.com/en-US/');
    const json = await page.locator('script[type="application/ld+json"]').textContent();
    const graph = JSON.parse(json ?? '{}')['@graph'] as { '@type': string }[];
    expect(graph.map((node) => node['@type'])).toEqual(['WebSite', 'Organization']);
    expect(problems).toEqual([]);
  });
});
