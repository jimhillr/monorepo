import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { expect, sitePolicy, test, type Page } from './csp';

/**
 * A page around a deploy (deploy decision 0005, items 1 and 2): the real
 * public/load-again.js on a small made-up site, since `dx serve` has no
 * parts named by their contents. Each build's page loads its own script,
 * and a button loads a late part with fetch, as the wasm splitter does.
 * `chores carry-files` writes the real site's list; its tests hold the
 * format, and that the script reads the same one.
 */
const SITE = 'http://build.test';
const SCRIPT = readFileSync(resolve(__dirname, '../public/load-again.js'), 'utf8');

type Files = Record<string, string>;

const main = (build: string) => `assets/app-dxh${build.repeat(16)}.js`;
const late = (build: string) => `assets/part-dxh${build.repeat(16)}.wasm`;

function own(build: string): Files {
  return {
    [main(build)]: `const open = document.querySelector('button');
      open.onclick = async () => {
        const part = await fetch('/./${late(build)}');
        document.querySelector('output').textContent = part.ok ? await part.text() : 'failed ' + part.status;
      };
      open.disabled = false;`,
    [late(build)]: `part of ${build}`,
  };
}

/** What the site serves once `build` is deployed over `before`. */
function deployed(build: string, before?: string): Files {
  const carried = before ? own(before) : {};
  const line = (kind: string) => (path: string) => `${kind} ${'0'.repeat(64)} ${path}\n`;
  return {
    ...carried,
    ...own(build),
    '': `<!doctype html><title>${build}</title><button disabled>Open</button><output></output>
      <script src="/load-again.js"></script><script type="module" async src="/./${main(build)}"></script>`,
    'load-again.js': SCRIPT,
    'build-files.txt': `# Files named by their contents, for tabs opened before a deploy\n${Object.keys(own(build)).map(line('own')).join('')}${Object.keys(carried).map(line('carried')).join('')}`,
  };
}

/** Serves what `answer` picks for each request, and returns every path asked for. */
async function serve(page: Page, answer: (path: string, nth: number) => Files): Promise<string[]> {
  const asked: string[] = [];
  // The waits between tries, 15 seconds in all, at a tenth of their length.
  await page.addInitScript(() => {
    const real = window.setTimeout;
    window.setTimeout = ((run: () => void, wait = 0) => real(run, wait / 10)) as typeof window.setTimeout;
  });
  const types: Files = { js: 'text/javascript', wasm: 'application/wasm', txt: 'text/plain' };
  await page.route(`${SITE}/**`, async (route) => {
    const path = new URL(route.request().url()).pathname.slice(1);
    asked.push(path);
    const body = answer(path, asked.filter((p) => p === path).length)[path];
    await route.fulfill({
      status: body === undefined ? 404 : 200,
      contentType: types[path.split('.').pop()!] ?? 'text/html',
      headers: { 'content-security-policy': sitePolicy() },
      body: body ?? '<!doctype html><title>Not found</title>',
    });
  });
  return asked;
}

const open = (page: Page) => page.getByRole('button', { name: 'Open' });
const shown = (page: Page) => page.locator('output');

test('a tab opened before a deploy still gets its late part', async ({ page }) => {
  let live = deployed('a');
  const asked = await serve(page, () => live);
  await page.goto(SITE);
  await expect(open(page)).toBeEnabled();
  live = deployed('b', 'a');
  await open(page).click();
  await expect(shown(page)).toHaveText('part of a');
  expect(asked.filter((path) => path === late('a'))).toHaveLength(1);
  expect(asked).not.toContain('build-files.txt');
});

test('a tab two deploys old reloads itself once and works', async ({ page }) => {
  let live = deployed('a');
  const asked = await serve(page, () => live);
  await page.goto(SITE);
  await expect(open(page)).toBeEnabled();
  live = deployed('c', 'b');
  await open(page).click();
  await expect(page).toHaveTitle('c');
  await expect(open(page)).toBeEnabled();
  await open(page).click();
  await expect(shown(page)).toHaveText('part of c');
  expect(asked.filter((path) => path === '')).toHaveLength(2);
});

test('a new page starts when a server still on the old version answers for its files', async ({ page }) => {
  const [before, after] = [deployed('a'), deployed('b', 'a')];
  // The page comes from the new version; each part's first two answers don't.
  await serve(page, (path, nth) => (path.startsWith('assets/') && nth <= 2 ? before : after));
  await page.goto(SITE);
  await expect(open(page)).toBeEnabled();
  await open(page).click();
  await expect(shown(page)).toHaveText('part of b');
  await expect(page).toHaveTitle('b');
});

test('a part that never comes reloads the page once, then says so', async ({ page }) => {
  const broken = deployed('b');
  delete broken[late('b')];
  broken['build-files.txt'] = '# Files named by their contents\n';
  const asked = await serve(page, () => broken);
  await page.goto(SITE);
  await open(page).click();
  await expect.poll(() => asked.filter((path) => path === '').length).toBe(2);
  await open(page).click();
  await expect(shown(page)).toHaveText('failed 404');
  expect(asked.filter((path) => path === '')).toHaveLength(2);
});
