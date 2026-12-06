import { expect, test, type Page } from '@playwright/test';
import { open, settle, signInAs } from './helpers';

/**
 * The Internet share (PRD §12, channel 2, v0.9.2): enabled once by the
 * Administrateur groupe in Paramètres › Partage after accepting the
 * warning; then each share through the Internet lasts 24 hours at most and
 * asks for a confirmation. The browser demo has no `cloudflared`: the
 * desktop side is played by a stand-in (`window.__CONSOLIDA_E2E__`); the
 * setting itself is the real core (WASM).
 */
const DIR = 'e2e/__screenshots__/current';
const URL = 'https://quiet-owl.trycloudflare.com/s/0123456789abcdef0123456789abcdef#k=test-key';

/** Installs the stand-in of the desktop application with `cloudflared`. */
async function desktop(page: Page) {
  await page.addInitScript((url) => {
    const size = 29;
    const modules = Array.from({ length: size * size }, (_, i) => {
      const x = i % size;
      const y = Math.floor(i / size);
      const finder = (a: number, b: number) =>
        x >= a &&
        x < a + 7 &&
        y >= b &&
        y < b + 7 &&
        (x === a ||
          x === a + 6 ||
          y === b ||
          y === b + 6 ||
          (x > a + 1 && x < a + 5 && y > b + 1 && y < b + 5));
      return finder(0, 0) || finder(size - 7, 0) || finder(0, size - 7) || (x * 7 + y * 13) % 5 === 0;
    });
    const views: unknown[] = [];
    (window as unknown as Record<string, unknown>).__CONSOLIDA_E2E__ = {
      shareNetwork: () => ({ addresses: ['192.168.1.20'] }),
      shareLanCreate: () => {
        throw new Error('not used');
      },
      shareTunnelCreate: (req: { title: string; views: number; expiresMs: number }) => {
        const now = Date.now();
        const share = {
          id: 'S0001',
          channel: 'TUNNEL',
          title: req.title,
          pages: [],
          views: req.views,
          maskNames: true,
          author: 'admin',
          authorName: 'Administrateur démo',
          createdAt: new Date(now).toISOString(),
          createdMs: now,
          expiresMs: req.expiresMs,
          revokedAt: null,
          blockedAt: null,
          accesses: [],
        };
        views.unshift({ share, status: 'ACTIVE' });
        (window as unknown as Record<string, unknown>).__CONSOLIDA_EXPIRES__ = req.expiresMs - now;
        return { share, url, pin: '482913', qr: { size, modules } };
      },
      listShares: () => structuredClone(views),
      rpc: () => undefined,
    };
  }, URL);
}

async function openSharePanel(page: Page) {
  await page.goto('/#/');
  await expect(page.getByTestId('share-menu')).toBeVisible({ timeout: 15_000 });
  await page.getByTestId('share-menu').click();
  await page.getByTestId('share-add').click();
  await page.keyboard.press('Escape');
  await page.getByTestId('share-menu').click();
  await page.getByTestId('share-create').click();
}

const internet = (page: Page) => page.getByTestId('share-channel').getByRole('radio', { name: 'Internet' });

test.describe('Partage par Internet (PRD §12, v0.9.2)', () => {
  test.describe.configure({ timeout: 300_000 });

  test('the Internet channel needs the desktop application', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the share is created on the desktop');
    await open(page, '/');
    await openSharePanel(page);
    await expect(internet(page)).toBeDisabled();
  });

  test('the administrator enables it after the warning; others read the setting', async ({
    page,
    isMobile,
  }) => {
    await open(page, '/settings/sharing', isMobile ? 'dark' : 'light');
    const section = page.getByTestId('section-sharing');
    await expect(section).toBeVisible();
    await expect(page.getByTestId('sharing-status')).toHaveText('Désactivé');
    await expect(page.getByTestId('sharing-warning').locator('li')).toHaveCount(4);
    await expect(page.getByTestId('sharing-enable')).toBeDisabled();
    await settle(page);
    const shot = isMobile
      ? '14-parametres-partage-mobile-390-dark'
      : '14-parametres-partage-desktop-1440-light';
    await page.screenshot({ path: `${DIR}/${shot}.png` });
    if (isMobile) {
      const width = await page.evaluate(() => document.documentElement.scrollWidth);
      expect(width).toBeLessThanOrEqual(390);
      return;
    }

    await page.getByTestId('sharing-accept').check();
    await page.getByTestId('sharing-enable').click();
    await expect(page.getByTestId('sharing-status')).toHaveText('Activé');
    await expect(page.getByTestId('sharing-changed')).toContainText('Administrateur');
    await expect(page.getByTestId('sharing-disable')).toBeVisible();

    // The change is in the audit log.
    await page.goto('/#/admin/audit');
    await expect(page.locator('main')).toContainText('Partage par Internet activé');

    // A group controller reads the setting but cannot change it.
    await signInAs(page, 'cg.groupe');
    await page.goto('/#/settings/sharing');
    await expect(page.getByTestId('sharing-status')).toHaveText('Activé');
    await expect(page.getByTestId('sharing-readonly')).toBeVisible();
    await expect(page.getByTestId('sharing-enable')).toHaveCount(0);
    await expect(page.getByTestId('sharing-disable')).toHaveCount(0);
  });

  test('24 hours at most, a confirmation, then an https link with QR code and PIN', async ({
    page,
    isMobile,
  }) => {
    test.skip(isMobile, 'the share is created on the desktop');
    await desktop(page);
    await open(page, '/');
    await openSharePanel(page);
    // Disabled until the administrator enables it.
    await expect(internet(page)).toBeDisabled();
    await expect(page.getByTestId('share-tunnel-off')).toContainText('Paramètres › Partage');
    await page.keyboard.press('Escape');

    await page.goto('/#/settings/sharing');
    await page.getByTestId('sharing-accept').check();
    await page.getByTestId('sharing-enable').click();
    await expect(page.getByTestId('sharing-status')).toHaveText('Activé');

    await page.goto('/#/');
    await expect(page.getByTestId('share-menu')).toBeVisible({ timeout: 15_000 });
    await page.getByTestId('share-menu').click();
    await page.getByTestId('share-create').click();
    await page.getByTestId('share-channel').getByRole('radio', { name: 'Fichier' }).click();
    await page.getByTestId('share-expiry').getByRole('radio', { name: '7 jours' }).click();
    await internet(page).click();
    // Only 1 hour and 24 hours; a longer choice falls back to 24 hours.
    const expiry = page.getByTestId('share-expiry').getByRole('radio');
    await expect(expiry).toHaveCount(2);
    await expect(page.getByTestId('share-expiry').getByRole('radio', { name: '24 heures' })).toBeChecked();
    await page.getByTestId('share-title').fill('Comité de direction');
    await expect(page.getByTestId('share-submit')).toHaveText('Créer le lien Internet');
    await page.getByTestId('share-submit').click();

    const confirm = page.getByTestId('confirm-dialog');
    await expect(confirm).toContainText('Ouvrir un lien sur Internet');
    await confirm.getByRole('button', { name: 'Annuler' }).click();
    await expect(confirm).toHaveCount(0);
    await expect(page.getByTestId('share-panel')).toBeVisible();
    await page.getByTestId('share-submit').click();
    await page.getByTestId('confirm-ok').click();

    await expect(page.getByTestId('share-tunnel-done')).toBeVisible();
    await expect(page.getByTestId('share-url')).toHaveText(URL);
    await expect(page.getByTestId('share-pin')).toHaveText('482913');
    await expect(page.getByTestId('share-tunnel-limits')).toContainText('sans garantie de service');
    const lasts = await page.evaluate(
      () => (window as unknown as Record<string, number>).__CONSOLIDA_EXPIRES__,
    );
    expect(lasts).toBeGreaterThan(23 * 3_600_000);
    expect(lasts).toBeLessThanOrEqual(24 * 3_600_000);
    await expect(page.locator('[role="status"]')).toHaveCount(0, { timeout: 15_000 });
    await settle(page);
    await page.screenshot({ path: `${DIR}/14-partage-internet-lien-desktop-1440-light.png` });

    await page.keyboard.press('Escape');
    await page.goto('/#/shares');
    await expect(page.getByTestId('shares-row').first()).toContainText('Internet');
  });
});
