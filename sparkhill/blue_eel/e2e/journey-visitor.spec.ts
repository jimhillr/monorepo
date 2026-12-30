import { expect, test, type Request } from './csp';
import { trace } from './trace';

/**
 * The visitor's journey (sparkhill decision 0008 item 12): someone who
 * has never been here lands on the home page, sees who Blue Eel is for,
 * what it does and what an account adds for grown-ups, and gets from
 * **Try a letter** to a first "Great job!" with no account, on a phone and
 * on a tablet, with no request leaving the site (SPRK-001, SPRK-006).
 */

/** Hosts only `dx serve` itself asks for (its dev-build toast's font); see privacy.spec.ts. */
const DEV_SERVER_ONLY = new Set(['fonts.googleapis.com', 'fonts.gstatic.com']);

const DEVICES = [
  { name: 'phone', viewport: { width: 390, height: 844 } },
  { name: 'tablet', viewport: { width: 820, height: 1180 } },
] as const;

for (const device of DEVICES) {
  test.describe(`on a ${device.name}`, () => {
    test.use({ viewport: device.viewport, hasTouch: true });

    test(`a visitor goes from the landing page to a first "Great job!" @smoke @req:SPRK-001 @req:SPRK-006 @eval:visitor-journey`, async ({ page, baseURL }, testInfo) => {
      // One run per device is enough; the phone project would repeat it.
      test.skip(testInfo.project.name !== 'chromium', 'the device is set here');
      const site = new URL(baseURL!).host;
      const requests: Request[] = [];
      page.on('request', (request) => requests.push(request));

      await page.goto('/');
      await expect(page.getByRole('heading', { name: 'Blue Eel', exact: true })).toBeVisible();
      await expect(page.getByText('Writing made simple!')).toBeVisible();
      await expect(page.getByText('For children learning to write, including those with dyslexia. Watch a letter being written')).toBeVisible();
      await expect(page.getByRole('img', { name: 'The letter b on the guide lines' })).toBeVisible();
      // What an account adds is there for a grown-up, below the button.
      const grownUps = page.getByRole('region', { name: 'For grown-ups: what an account adds' });
      for (const who of ['Parents and guardians', 'Educators', 'Reading and handwriting experts']) {
        await expect(grownUps.getByText(who)).toBeVisible();
      }
      await expect(grownUps.getByRole('link', { name: 'Create a free account' })).toHaveAttribute('href', '/create-account');
      const button = page.getByRole('link', { name: 'Try a letter' });
      const buttonBox = await button.boundingBox();
      const grownUpsBox = await grownUps.boundingBox();
      expect(buttonBox && grownUpsBox && buttonBox.y < grownUpsBox.y, 'Try a letter comes first').toBeTruthy();

      await button.click();
      await expect(page).toHaveURL(/\/letter$/);
      await page.getByRole('button', { name: 'Start' }).click();
      await trace(page);
      await expect(page.getByText('Great job!')).toBeVisible();
      // No invitation on the practice screen while a letter is on.
      await expect(page.getByText('what a free account adds')).toHaveCount(0);

      expect(requests.length).toBeGreaterThan(0);
      for (const request of requests) {
        const url = new URL(request.url());
        if (url.protocol === 'data:' || url.protocol === 'blob:') continue;
        if (!process.env.BASE_URL && DEV_SERVER_ONLY.has(url.host)) continue;
        expect(url.host, request.url()).toBe(site);
      }
    });
  });
}
