import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, type Page } from '@playwright/test';
import { test } from './app';
import { followSiteLink } from './site-menu';

/**
 * Walks the steps of Cahokia's user guide (cahokia/docs/user/README.md) as a
 * person would, so a change that breaks a step, or renames something the
 * guide names, fails here. Each step quotes the guide, and its failure starts
 * with the guide's line number: fix the app, or that line.
 *
 * The desktop and phone apps' own sign-in steps are tested in those crates.
 *
 * Tagged `@smoke`, so after each deploy they also run against production.
 */
const GUIDE = 'cahokia/docs/user/README.md';
const guide = readFileSync(join(__dirname, '../../docs/user/README.md'), 'utf8');

/** The guide's line that starts `quote`, which may run over several lines. */
function guideLine(quote: string): number {
  const words = quote.split(/\s+/).map((word) => word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
  const found = new RegExp(words.join('\\s+')).exec(guide);
  if (!found) {
    throw new Error(`${GUIDE} no longer says "${quote}": update this step to match it`);
  }
  return guide.slice(0, found.index).split('\n').length;
}

/** Does what the guide says at `quote`; a failure names that line. */
async function step(quote: string, body: () => Promise<void>) {
  const title = `${GUIDE}:${guideLine(quote)} "${quote}"`;
  await test.step(title, async () => {
    try {
      await body();
    } catch (error) {
      if (error instanceof Error) {
        error.message = `This step of the guide no longer works: ${title}\n\n${error.message}`;
        // What the reporter prints.
        error.stack = `${error.message}\n${error.stack ?? ''}`;
      }
      throw error;
    }
  });
}

// A missing button fails its own step, rather than the whole test's time limit.
test.use({ actionTimeout: 10_000 });

const person = (page: Page, id: string) => page.locator(`[data-person-id="${id}"]`);
const inFocus = (page: Page) => page.locator('.family-tree-person.focus');
const highlight = (page: Page) => page.getByText("Highlighting Henry Reed's 2 ancestors and 2 descendants.");
const drawing = (page: Page) => page.locator('.family-tree-content');

/** How far the tree is zoomed in, from the number beside the buttons. */
const zoom = async (page: Page) =>
  parseInt((await page.locator('.family-tree-zoom-level').textContent()) ?? '', 10);

/** Runs `move` and checks that it moved the drawing. */
async function movesTheTree(page: Page, move: () => Promise<void>) {
  const before = (await drawing(page).getAttribute('transform')) ?? '';
  await move();
  await expect(drawing(page)).not.toHaveAttribute('transform', before);
}

/** An empty spot inside the tree's frame, below the bottom row of people. */
async function emptySpot(page: Page) {
  const tree = page.locator('svg.family-tree');
  await tree.scrollIntoViewIfNeeded();
  const box = await tree.boundingBox();
  if (!box) throw new Error('the tree is not drawn');
  return { x: box.x + 20, y: box.y + box.height - 10 };
}

test.describe('The user guide', { tag: '@smoke' }, () => {
  test('getting started', async ({ page }) => {
    await page.goto('/');
    await step('Press **See a family tree**', async () => {
      await page.getByRole('link', { name: 'See a family tree' }).click();
      await expect(page).toHaveURL(/\/family-tree$/);
    });

    await page.goto('/about');
    await step('or **Family Tree** at the top of any page', async () => {
      await page
        .getByRole('navigation', { name: 'Site' })
        .getByRole('link', { name: 'Family Tree', exact: true })
        .click();
      await expect(page).toHaveURL(/\/family-tree$/);
    });

    // A phone opens on the tree's middle, where Henry is out of view.
    await page.getByRole('button', { name: 'Fit' }).click();
    await step("Press a person's box.", async () => {
      await person(page, 'henry').click();
      await expect(highlight(page)).toBeVisible();
      await expect(person(page, 'thomas')).toHaveClass(/\bancestor\b/);
      await expect(person(page, 'daniel')).toHaveClass(/\bdescendant\b/);
      await expect(person(page, 'ruth')).toHaveClass(/\bdimmed\b/);
    });

    await step('The About, History and Explore pages', async () => {
      for (const name of ['About', 'History', 'Explore']) {
        await followSiteLink(page, name);
        await expect(page).toHaveURL(new RegExp(`/${name.toLowerCase()}$`));
      }
    });
  });

  test('the menu and how Cahokia looks', async ({ page }) => {
    await page.goto('/');
    const button = page.getByRole('button', { name: 'Menu' });
    const menu = page.locator('#sidebar');

    await step('press **Close** or the Escape key', async () => {
      await button.click();
      await expect(menu).toBeVisible();
      await menu.getByRole('button', { name: 'Close' }).click();
      await expect(menu).toBeHidden();
      await button.click();
      await expect(menu).toBeVisible();
      await page.keyboard.press('Escape');
      await expect(menu).toBeHidden();
    });

    await button.click();
    const appearance = menu.getByRole('group', { name: 'Appearance' });
    const html = page.locator('html');
    await step("The menu's **Appearance** box sets the **Theme**", async () => {
      await appearance.getByLabel('Theme').selectOption('gamey');
      await expect(html).toHaveAttribute('data-theme', 'gamey');
    });
    await step('**Colors** (light, dark or match your device)', async () => {
      const colors = appearance.getByLabel('Colors');
      await expect(colors.locator('option')).toHaveText([/match/i, /light/i, /dark/i]);
      await colors.selectOption('dark');
      await expect(html).toHaveAttribute('data-scheme', 'dark');
    });
    await step('and **Accessible mode**', async () => {
      await appearance.getByLabel('Accessible mode').selectOption('on');
      await expect(html).toHaveAttribute('data-a11y', 'on');
    });
    await step('Cahokia remembers your choice on that device.', async () => {
      await page.goto('/about');
      await expect(html).toHaveAttribute('data-theme', 'gamey');
      await expect(html).toHaveAttribute('data-scheme', 'dark');
      await expect(html).toHaveAttribute('data-a11y', 'on');
    });
  });

  test('finding your way around the family tree', async ({ page }) => {
    await page.goto('/family-tree');
    // Everyone in view, so there is an empty spot to start from.
    await page.getByRole('button', { name: 'Fit' }).click();

    await step('drag the tree with your mouse or finger', async () => {
      const { x, y } = await emptySpot(page);
      await movesTheTree(page, async () => {
        await page.mouse.move(x, y);
        await page.mouse.down();
        await page.mouse.move(x + 60, y - 30, { steps: 5 });
        await page.mouse.up();
      });
    });
    await step('click the tree first, then use the arrow keys', async () => {
      const { x, y } = await emptySpot(page);
      await page.mouse.click(x, y);
      for (const key of ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown']) {
        await movesTheTree(page, () => page.keyboard.press(key));
      }
    });

    await step('press **Fit** (or the 0 key) to fit the whole family in the frame', async () => {
      const fitted = await zoom(page);
      await page.getByRole('button', { name: 'Zoom in' }).click();
      await expect.poll(() => zoom(page)).toBeGreaterThan(fitted);
      await page.getByRole('button', { name: 'Fit' }).click();
      await expect.poll(() => zoom(page)).toBe(fitted);
      await page.locator('svg.family-tree').focus();
      await page.keyboard.press('+');
      await expect.poll(() => zoom(page)).toBeGreaterThan(fitted);
      await page.keyboard.press('0');
      await expect.poll(() => zoom(page)).toBe(fitted);
    });
    await step('**+** and **−** buttons above the tree (or the + and - keys)', async () => {
      const zoomIn = page.getByRole('button', { name: 'Zoom in' });
      const zoomOut = page.getByRole('button', { name: 'Zoom out' });
      // Drawn as icons, so there is no text to compare.
      await expect(zoomIn.locator('.ds-icon-plus')).toBeVisible();
      await expect(zoomOut.locator('.ds-icon-minus')).toBeVisible();
      const start = await zoom(page);
      await zoomIn.click();
      await expect.poll(() => zoom(page)).toBeGreaterThan(start);
      await zoomOut.click();
      await expect.poll(() => zoom(page)).toBe(start);
      await page.locator('svg.family-tree').focus();
      await page.keyboard.press('+');
      await expect.poll(() => zoom(page)).toBeGreaterThan(start);
      await page.keyboard.press('-');
      await expect.poll(() => zoom(page)).toBe(start);
    });
  });

  test('focusing on one person', async ({ page }) => {
    await page.goto('/family-tree');
    const list = page.getByLabel('Focus on');

    await step('pick their name from the **Focus on** list', async () => {
      await movesTheTree(page, async () => {
        await list.selectOption({ label: 'Henry Reed' });
      });
      await expect(person(page, 'henry')).toHaveClass(/\bfocus\b/);
    });
    await step('The line under the tree says how many ancestors and descendants they have.', async () => {
      await expect(highlight(page)).toBeVisible();
    });
    await step('choose **No one** in the **Focus on** list', async () => {
      await list.selectOption({ label: 'No one' });
      await expect(inFocus(page)).toHaveCount(0);
    });
    await step('use Tab to reach a box and press Enter', async () => {
      await list.focus();
      // The drawing comes after the list, and its first box after that.
      await page.keyboard.press('Tab');
      await page.keyboard.press('Tab');
      await expect(page.locator('.family-tree-person:focus')).toHaveCount(1);
      await page.keyboard.press('Enter');
      await expect(inFocus(page)).toHaveCount(1);
    });
    await step('or press Escape.', async () => {
      await page.keyboard.press('Escape');
      await expect(inFocus(page)).toHaveCount(0);
    });
  });

  test('signing in and getting help', async ({ page }) => {
    await page.goto('/');
    await step('with **Sign in** beside it while you are signed out', async () => {
      const signIn = page.locator('#navbar').getByRole('button', { name: 'Sign in with jimhillr' });
      await expect(signIn).toBeVisible();
      await expect(signIn).toContainText('Sign in');
    });

    await page.goto('/no-such-page');
    await step('It says "Page not found".', async () => {
      await expect(page.getByRole('heading', { name: 'Page not found' })).toBeVisible();
    });
    await step('Use the links on that page to go home or to the family tree.', async () => {
      await expect(page.getByRole('link', { name: 'Go to the home page' })).toBeVisible();
      await page.getByRole('link', { name: 'See the family tree' }).click();
      await expect(page).toHaveURL(/\/family-tree$/);
    });
  });
});
