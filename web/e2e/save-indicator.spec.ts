import { expect, test, type Page } from '@playwright/test';
import { open, settle } from './helpers';

/**
 * Save indicator of the top bar (v2.0.1): « Sauvegardé il y a 2 min ».
 * The browser demo keeps the project in memory and shows nothing; the
 * desktop side is played by a stand-in (`window.__CONSOLIDA_E2E__`).
 */
const DIR = 'e2e/__screenshots__/current';

interface Status {
  lastAt: number | null;
  pending: boolean;
  folderAvailable: boolean;
}

/** Installs the stand-in; `window.__setBackup` changes the next answer. */
async function desktop(page: Page, ageS: number | null, pending = false) {
  await page.addInitScript(
    ({ ageS, pending }) => {
      const w = window as unknown as Record<string, unknown>;
      let status: Status = {
        lastAt: ageS === null ? null : Math.floor(Date.now() / 1000) - ageS,
        pending,
        folderAvailable: true,
      };
      w.__setBackup = (next: Status) => (status = next);
      w.__CONSOLIDA_E2E__ = { backupStatus: () => status, rpc: () => undefined };
    },
    { ageS, pending },
  );
}

test('the browser demo has no backup indicator', async ({ page }) => {
  await open(page, '/');
  await expect(page.getByTestId('topbar-lock').or(page.getByTestId('theme-switch')).first()).toBeVisible();
  await expect(page.getByTestId('save-indicator')).toHaveCount(0);
});

test('shows the age of the last backup copy, with the details', async ({ page }, info) => {
  await desktop(page, 150);
  await open(page, '/');
  const indicator = page.getByTestId('save-indicator');
  await expect(indicator).toHaveAttribute('aria-label', 'Sauvegardé il y a 2 min');
  await expect(indicator).toHaveAttribute('data-tone', 'positive');
  if (info.project.name === 'mobile-390') {
    // No room in the phone bar: the copies stay listed on « Sauvegardes ».
    await expect(indicator).toBeHidden();
    return;
  }
  const full = indicator.getByText('Sauvegardé il y a 2 min');
  await expect(indicator.getByText('2 min', { exact: true })).toBeVisible();
  await expect(full).toBeHidden();
  if (info.project.name === 'desktop-1280') {
    await settle(page);
    await page.screenshot({
      path: `${DIR}/40-sauvegarde-indicateur-desktop-1280-light.png`,
      clip: { x: 0, y: 0, width: 1280, height: 60 },
    });
  }
  if (info.project.name === 'desktop-1440') {
    await indicator.focus();
    await expect(page.getByText('Chaque modification est enregistrée aussitôt').first()).toBeVisible();
    await settle(page);
    await page.screenshot({ path: `${DIR}/40-sauvegarde-indicateur-desktop-1440-light.png` });
    // Wide screens (1760 px and more) show the whole sentence.
    await page.setViewportSize({ width: 1600, height: 900 });
    await expect(full).toBeHidden();
    await page.screenshot({
      path: `${DIR}/40-sauvegarde-indicateur-desktop-1600-light.png`,
      clip: { x: 0, y: 0, width: 1600, height: 60 },
    });
    await page.setViewportSize({ width: 1800, height: 900 });
    await expect(full).toBeVisible();
    await page.screenshot({
      path: `${DIR}/40-sauvegarde-indicateur-desktop-1800-light.png`,
      clip: { x: 0, y: 0, width: 1800, height: 220 },
    });
  }
});

test('pending changes, no copy yet and an unavailable folder', async ({ page }, info) => {
  await desktop(page, null, true);
  await page.clock.install();
  await open(page, '/', 'dark');
  const indicator = page.getByTestId('save-indicator');
  await expect(indicator).toHaveAttribute('aria-label', "Aucune sauvegarde pour l'instant");
  await expect(indicator).toHaveAttribute('data-tone', 'accent');
  await settle(page);
  await page.screenshot({
    path: `${DIR}/40-sauvegarde-indicateur-${info.project.name}-dark.png`,
    clip: { x: 0, y: 0, width: page.viewportSize()?.width ?? 1280, height: 60 },
  });
  await page.evaluate(() =>
    (window as unknown as { __setBackup: (s: Status) => void }).__setBackup({
      lastAt: Math.floor(Date.now() / 1000) - 3 * 86_400,
      pending: false,
      folderAvailable: false,
    }),
  );
  // The indicator refreshes every 30 seconds.
  await page.clock.fastForward(31_000);
  await expect(indicator).toHaveAttribute('aria-label', 'Sauvegarde impossible');
  await expect(indicator).toHaveAttribute('data-tone', 'warning');
});
