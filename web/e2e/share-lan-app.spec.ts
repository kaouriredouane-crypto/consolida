import { expect, test, type Page } from '@playwright/test';
import { open, settle } from './helpers';
import { serve, type Served } from './lan-fixture';

/**
 * The Wi-Fi share in the application (PRD §12, channel 1): channel choice,
 * link, QR code and PIN, then « Partages actifs » (unblock, access log,
 * revoke). The browser demo cannot run the share server: the desktop side
 * is played by a stand-in (`window.__CONSOLIDA_E2E__`, see backend/mock.ts)
 * that hands out a link served by the real server (`lan_fixture`).
 */
const DIR = 'e2e/__screenshots__/current';

async function addPage(page: Page, path: string) {
  await page.goto(`/#${path}`);
  await expect(page.getByTestId('share-menu')).toBeVisible({ timeout: 15_000 });
  await page.getByTestId('share-menu').click();
  await page.getByTestId('share-add').click();
  await page.keyboard.press('Escape');
}

/** Installs the stand-in of the desktop share server. */
async function desktop(page: Page, served: Served) {
  await page.addInitScript(
    ({ url, pin, qr }) => {
      type Outcome = 'OPENED' | 'WRONG_PIN' | 'BLOCKED';
      interface View {
        share: Record<string, unknown> & {
          id: string;
          accesses: { atMs: number; ip: string; outcome: Outcome }[];
        };
        status: string;
      }
      const now = Date.now();
      const record = (id: string, title: string, created: number) => ({
        id,
        channel: 'LAN',
        title,
        pages: [],
        views: 1,
        maskNames: true,
        author: 'admin',
        authorName: 'Administrateur démo',
        createdAt: new Date(created).toISOString(),
        createdMs: created,
        expiresMs: created + 86_400_000,
        revokedAt: null,
        blockedAt: null,
        accesses: [] as View['share']['accesses'],
      });
      const views: View[] = [
        { share: record('S0001', 'Comité de la veille', now - 86_400_000 / 2), status: 'STOPPED' },
      ];
      const find = (id: string) => views.find((v) => v.share.id === id);
      (window as unknown as Record<string, unknown>).__CONSOLIDA_E2E__ = {
        shareNetwork: () => ({ addresses: ['192.168.1.20', '10.0.0.8'] }),
        shareLanCreate: (req: {
          share: { title: string; views: number; expiresMs: number };
          address: string;
        }) => {
          const share = { ...record('S0002', req.share.title, Date.now()), views: req.share.views };
          share.expiresMs = req.share.expiresMs;
          views.unshift({ share, status: 'ACTIVE' });
          (window as unknown as Record<string, unknown>).__CONSOLIDA_ADDRESS__ = req.address;
          return { share, url, pin, qr };
        },
        listShares: () => structuredClone(views),
        rpc: (request: { cmd: string; args?: { id: string } }) => {
          const view = request.args ? find(request.args.id) : undefined;
          if (!view) return undefined;
          if (request.cmd === 'shareRevoke') view.status = 'REVOKED';
          else if (request.cmd === 'shareUnblock') view.status = 'ACTIVE';
          else return undefined;
          return null;
        },
        /** Five wrong PINs from a phone, as the server reports them. */
        block: () => {
          const view = find('S0002');
          if (!view) return;
          const t = Date.now();
          for (let i = 0; i < 5; i++)
            view.share.accesses.push({ atMs: t + i * 4000, ip: '192.168.1.42', outcome: 'WRONG_PIN' });
          view.share.accesses.push({ atMs: t + 21_000, ip: '192.168.1.42', outcome: 'BLOCKED' });
          view.status = 'BLOCKED';
        },
      };
    },
    { url: served.url, pin: served.pin, qr: served.qr },
  );
}

test.describe('Partage Wi-Fi dans l’application (PRD §12)', () => {
  test.skip(({ isMobile }) => isMobile, 'the share is created on the desktop');
  test.describe.configure({ timeout: 600_000 });

  test('the Wi-Fi channel needs the desktop application', async ({ page }) => {
    await open(page, '/');
    await addPage(page, '/');
    await page.getByTestId('share-menu').click();
    await page.getByTestId('share-create').click();
    const lan = page.getByTestId('share-channel').getByRole('radio').nth(1);
    await expect(lan).toBeDisabled();
    await expect(page.getByTestId('share-channel-hint')).toContainText('application de bureau');
    await expect(page.getByTestId('share-submit')).toHaveText('Créer et enregistrer le fichier');
  });

  test('link, QR code and PIN; unblock, access log and revoke', async ({ page, browser }) => {
    const served = await serve();
    try {
      await desktop(page, served);
      await open(page, '/');
      await addPage(page, '/');
      await page.getByTestId('share-menu').click();
      await page.getByTestId('share-create').click();
      await page.getByTestId('share-channel').getByRole('radio', { name: 'Wi-Fi local' }).click();
      await expect(page.getByTestId('share-address')).toHaveValue('192.168.1.20');
      await page.getByTestId('share-address').selectOption('10.0.0.8');
      await page.getByTestId('share-title').fill('Comité de direction');
      await expect(page.getByTestId('share-submit')).toHaveText('Créer le lien Wi-Fi');
      await page.getByTestId('share-submit').click();

      const done = page.getByTestId('share-lan-done');
      await expect(done).toBeVisible();
      expect(
        await page.evaluate(() => (window as unknown as Record<string, unknown>).__CONSOLIDA_ADDRESS__),
      ).toBe('10.0.0.8');
      await expect(page.getByTestId('share-url')).toHaveText(served.url);
      await expect(page.getByTestId('share-pin')).toHaveText(served.pin);
      await expect(page.getByTestId('share-qr').locator('path')).toHaveCount(1);
      await page.screenshot({ path: `${DIR}/13-partage-wifi-lien-desktop-1440-light.png` });

      // The link handed over opens in the viewer with the PIN.
      const reader = await browser.newContext({ locale: 'fr-FR' });
      const phone = await reader.newPage();
      await phone.goto((await page.getByTestId('share-url').textContent()) ?? '');
      await phone.getByTestId('viewer-pin').fill(served.pin);
      await phone.getByTestId('viewer-open').click();
      await expect(phone.getByTestId('viewer-tab')).toHaveCount(2);
      await reader.close();

      await page.keyboard.press('Escape');
      await page.evaluate(() =>
        (window as unknown as { __CONSOLIDA_E2E__: { block: () => void } }).__CONSOLIDA_E2E__.block(),
      );
      await page.goto('/#/shares');
      const rows = page.getByTestId('shares-row');
      await expect(rows).toHaveCount(2);
      await expect(rows.first()).toContainText('Bloqué');
      await expect(rows.nth(1)).toContainText('Arrêté');
      await expect(page.getByTestId('shares-stopped')).toBeVisible();
      await page.screenshot({ path: `${DIR}/13-partages-actifs-wifi-desktop-1440-light.png` });

      await rows.first().getByTestId('share-unblock').click();
      await expect(rows.first()).toContainText('Actif');
      await expect(rows.first().getByTestId('share-unblock')).toHaveCount(0);

      await rows.first().getByTestId('share-accesses').click();
      await expect(page.getByTestId('share-accesses-table').locator('tbody tr')).toHaveCount(6);
      await expect(page.getByTestId('share-accesses-table')).toContainText('Code PIN faux');
      await settle(page);
      await page.screenshot({ path: `${DIR}/13-partage-wifi-journal-desktop-1440-light.png` });
      await page.keyboard.press('Escape');

      await rows.first().getByTestId('share-revoke').click();
      await expect(page.getByTestId('confirm-dialog')).toContainText('Comité de direction');
      await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Révoquer' }).click();
      await expect(rows.first()).toContainText('Révoqué');
      await expect(rows.first().getByTestId('share-revoke')).toHaveCount(0);
      await expect(rows.nth(1).getByTestId('share-revoke')).toHaveCount(0);

      // At 390 × 844 in the dark theme.
      await page.getByTestId('theme-switch').getByRole('radio', { name: 'Sombre' }).click();
      await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
      await page.setViewportSize({ width: 390, height: 844 });
      await expect(page.getByTestId('shares-cards')).toBeVisible();
      const width = await page.evaluate(() => document.documentElement.scrollWidth);
      expect(width).toBeLessThanOrEqual(390);
      await expect(page.getByRole('status')).toHaveCount(0, { timeout: 10_000 });
      await page.screenshot({ path: `${DIR}/13-partages-actifs-wifi-mobile-390-dark.png` });
    } finally {
      served.process.kill();
    }
  });
});
