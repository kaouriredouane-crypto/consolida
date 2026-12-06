import { copyFileSync, readFileSync } from 'node:fs';
import { expect, test, type Browser, type Page } from '@playwright/test';
import { open, signInAs } from './helpers';

const DIR = 'e2e/__screenshots__/current';

/** Adds the page on screen to the share basket. */
async function addPage(page: Page, path: string) {
  await page.goto(`/#${path}`);
  await expect(page.getByTestId('share-menu')).toBeVisible({ timeout: 15_000 });
  await page.getByTestId('share-menu').click();
  await page.getByTestId('share-add').click();
  await page.keyboard.press('Escape');
}

/** Creates a share file of the basket; returns its code and the saved file path. */
async function createShare(page: Page, file: string, title = 'Revue mensuelle'): Promise<string> {
  await page.getByTestId('share-menu').click();
  await page.getByTestId('share-create').click();
  await page.getByTestId('share-title').fill(title);
  const download = page.waitForEvent('download');
  await page.getByTestId('share-submit').click();
  const saved = await download;
  expect(saved.suggestedFilename()).toMatch(/\.html$/);
  copyFileSync(await saved.path(), file);
  await expect(page.getByTestId('share-done')).toBeVisible();
  const code = (await page.getByTestId('share-code').textContent()) ?? '';
  expect(code).toMatch(/^[2-9A-HJKMNP-Z]{4}-[2-9A-HJKMNP-Z]{4}-[2-9A-HJKMNP-Z]{4}$/);
  await page.keyboard.press('Escape');
  await expect(page.getByTestId('share-done')).toHaveCount(0);
  return code;
}

/** Opens the share file offline in a fresh browser context; every request is refused. */
async function openFile(
  browser: Browser,
  file: string,
  opts: { mobile?: boolean; dark?: boolean; now?: number } = {},
) {
  const context = await browser.newContext({
    offline: true,
    locale: 'fr-FR',
    colorScheme: opts.dark ? 'dark' : 'light',
    viewport: opts.mobile ? { width: 390, height: 844 } : { width: 1440, height: 900 },
    deviceScaleFactor: opts.mobile ? 2 : 1,
    isMobile: !!opts.mobile,
    hasTouch: !!opts.mobile,
  });
  const requests: string[] = [];
  context.on('request', (r) => {
    if (!r.url().startsWith('file:') && !r.url().startsWith('data:')) requests.push(r.url());
  });
  const page = await context.newPage();
  if (opts.now) await page.clock.install({ time: opts.now });
  await page.goto(`file://${file}`);
  return { context, page, requests };
}

async function unlock(page: Page, code: string) {
  await page.getByTestId('viewer-code').fill(code);
  await page.getByTestId('viewer-open').click();
}

test.describe('Partage par fichier HTML chiffré (PRD §12)', () => {
  test.skip(({ isMobile }) => isMobile, 'the file is created on the desktop, then read at 390 × 844');

  test('the frozen file opens offline, and only with the right code', async ({ page, browser }, info) => {
    test.setTimeout(150_000);
    await open(page, '/');
    await addPage(page, '/');
    await addPage(page, '/pnl');
    await expect(page.getByTestId('share-count')).toHaveText('2');
    const file = info.outputPath('partage.html');
    const code = await createShare(page, file);

    // The code is never written into the file.
    const html = readFileSync(file, 'utf8');
    expect(html).not.toContain(code);
    expect(html).not.toContain('Groupe Atlas');
    expect(html).toMatch(/CSHARE1\./);

    // Listed in « Partages actifs ».
    await page.goto('/#/shares');
    await expect(page.getByTestId('shares-row')).toHaveCount(1);
    await expect(page.getByTestId('shares-row')).toContainText('Revue mensuelle');

    const { context, page: viewer, requests } = await openFile(browser, file);
    await expect(viewer.getByTestId('viewer-lock')).toBeVisible();
    await unlock(viewer, 'ABCD-EFGH-JKMN');
    await expect(viewer.getByTestId('viewer-error')).not.toBeEmpty({ timeout: 30_000 });
    await expect(viewer.getByTestId('viewer-tab')).toHaveCount(0);

    await unlock(viewer, code.toLowerCase().replaceAll('-', ' '));
    await expect(viewer.getByTestId('viewer-tab')).toHaveCount(2, { timeout: 30_000 });
    await expect(viewer.getByTestId('viewer-banner')).toBeVisible();
    await expect(viewer.locator('body')).toContainText('Groupe Atlas');
    await viewer.getByTestId('viewer-tab').nth(1).click();
    await expect(viewer.getByTestId('viewer-sheet').first()).toBeVisible();
    await viewer.screenshot({ path: `${DIR}/13-partage-visualiseur-desktop-1440-light.png` });
    expect(requests).toEqual([]);
    await context.close();

    // At 390 × 844, light and dark.
    for (const dark of [false, true]) {
      const mobile = await openFile(browser, file, { mobile: true, dark });
      await unlock(mobile.page, code);
      await expect(mobile.page.getByTestId('viewer-tab')).toHaveCount(2, { timeout: 30_000 });
      const width = await mobile.page.evaluate(() => document.documentElement.scrollWidth);
      expect(width).toBeLessThanOrEqual(390);
      const theme = dark ? 'dark' : 'light';
      await mobile.page.screenshot({ path: `${DIR}/13-partage-visualiseur-mobile-390-${theme}.png` });
      expect(mobile.requests).toEqual([]);
      await mobile.context.close();
    }

    // After its expiry (reader's clock), the file refuses to open.
    const late = await openFile(browser, file, { now: Date.now() + 2 * 86_400_000 });
    await expect(late.page.getByTestId('viewer-expired')).toBeVisible();
    await expect(late.page.getByTestId('viewer-code')).toHaveCount(0);
    await late.context.close();
  });

  test('direction may not share; an entity controller sees only its own shares', async ({ page }, info) => {
    test.setTimeout(120_000);
    await open(page, '/');
    await addPage(page, '/');
    await createShare(page, info.outputPath('admin.html'), 'Partage administrateur');

    await signInAs(page, 'direction');
    await page.goto('/#/pnl');
    await expect(page.locator('main h1')).toBeVisible();
    await expect(page.getByTestId('share-menu')).toHaveCount(0);

    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/shares');
    await expect(page.getByTestId('shares-empty')).toBeVisible();
    await addPage(page, '/pnl');
    await createShare(page, info.outputPath('ctrl.html'), 'Partage université');
    await page.goto('/#/shares');
    await expect(page.getByTestId('shares-row')).toHaveCount(1);
    await expect(page.getByTestId('shares-row')).toContainText('Partage université');
  });
});
