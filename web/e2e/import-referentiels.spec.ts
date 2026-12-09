import { expect, test, type Page } from '@playwright/test';
import { fixture, open, signInAs } from './helpers';

async function load(page: Page, name: string) {
  await page.getByTestId('import-file-input').setInputFiles(fixture(name));
  await expect(page.getByTestId('import-file-card')).toBeVisible();
}

/** Chooses the kind of import (the switch resets the wizard first). */
async function pick(page: Page, kind: string) {
  const radio = page.getByTestId(`import-kind-${kind}`);
  // Click the visible card (the radio is sr-only): Playwright scrolls it clear of the mobile bottom bar.
  await page.locator('label', { has: radio }).click();
  await expect(radio).toBeChecked();
}

/** Reference tables go straight from the file to the columns step. */
async function loadTable(page: Page, name: string) {
  await page.getByTestId('import-file-input').setInputFiles(fixture(name));
  await expect(page.getByTestId('table-step-2')).toBeVisible();
}

const next = (page: Page) => page.getByTestId('import-next').click();

async function noOverflow(page: Page) {
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
}

test.describe('Imports v0.3.1 : inducteurs, profils, référentiels, modèles', () => {
  test('imports activity drivers by quarter and saves a profile recognised next time', async ({
    page,
    isMobile,
  }) => {
    test.setTimeout(120_000);
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/import');
    await pick(page, 'DRIVERS');
    await load(page, 'inducteurs_ua_trimestres.xlsx');
    await expect(page.getByTestId('import-next')).toBeEnabled();
    await next(page);
    await expect(page.getByTestId('import-headerRow')).toHaveValue('3');
    await next(page);
    await next(page);
    await expect(page.getByTestId('import-columns')).toBeVisible();
    await next(page);
    await page.getByTestId('import-version').selectOption('B2027');
    await next(page);
    // The driver given by its label alone is recognised.
    await expect(page.getByTestId('import-all-mapped')).toBeVisible();
    await next(page);
    await next(page);
    await expect(page.getByTestId('import-preview')).toBeVisible();
    await next(page);
    await page.getByTestId('import-profile-save').check();
    await page.getByTestId('import-profile-name').fill('Inducteurs trimestriels UA');
    await page.getByTestId('import-commit').click();
    await expect(page.getByTestId('import-done')).toBeVisible();
    if (isMobile) await noOverflow(page);

    // Same header again: the profile is proposed.
    await page.getByTestId('import-again').click();
    await pick(page, 'DRIVERS');
    await load(page, 'inducteurs_ua_trimestres.xlsx');
    await next(page);
    await expect(page.getByTestId('import-profile-banner')).toContainText('Inducteurs trimestriels UA');

    // History shows the kind; the profiles tab lists then deletes it.
    await page.getByTestId('import-tabs').getByRole('radio', { name: 'Historique' }).click();
    await expect(page.locator('[data-testid^="import-batch-"]').first()).toContainText('Inducteurs');
    await page.getByTestId('import-tabs').getByRole('radio', { name: 'Profils' }).click();
    await expect(page.getByTestId('import-profiles')).toContainText('Inducteurs trimestriels UA');
    await page.getByTestId('import-profile-delete-Inducteurs trimestriels UA').click();
    await page.getByTestId('confirm-dialog').getByRole('button').last().click();
    await expect(page.getByTestId('import-profiles')).toHaveCount(0);
    expect(errors).toEqual([]);
  });

  test('imports exchange rates from a French CSV', async ({ page, isMobile }) => {
    test.setTimeout(60_000);
    await open(page, '/import');
    await pick(page, 'RATES');
    await loadTable(page, 'taux_de_change_2026_2027.csv');
    await expect(page.getByTestId('table-counters')).toContainText('3');
    await expect(page.getByTestId('table-blocking')).toHaveCount(0);
    if (isMobile) await noOverflow(page);
    await page.getByTestId('table-commit').click();
    await expect(page.getByTestId('table-done')).toBeVisible();
  });

  test('imports a register of fixed assets, shown on the fixed-asset page', async ({ page, isMobile }) => {
    test.setTimeout(60_000);
    await open(page, '/import');
    await pick(page, 'ASSETS');
    await loadTable(page, 'registre_immobilisations.csv');
    await expect(page.getByTestId('table-rows')).toContainText('INF-001');
    await expect(page.getByTestId('table-blocking')).toHaveCount(0);
    if (isMobile) await noOverflow(page);
    await page.getByTestId('table-commit').click();
    await expect(page.getByTestId('table-done')).toBeVisible();
    await page.goto('/#/assets');
    await expect(page.getByTestId('as-asset-UA-VEH-001')).toContainText('Dégressif');
    await expect(page.getByTestId('as-asset-CC-MOB-001')).toContainText('Cédé le 28/02/2027');
  });

  test('imports a new entity, then its business units from the second sheet', async ({ page }) => {
    test.setTimeout(90_000);
    await open(page, '/import');
    await pick(page, 'ENTITIES');
    await loadTable(page, 'structure_groupe.xlsx');
    await expect(page.getByTestId('table-rows')).toContainText('EN');
    await page.getByTestId('table-commit').click();
    await expect(page.getByTestId('table-done')).toBeVisible();

    await page.getByTestId('table-again').click();
    await pick(page, 'BUS');
    await loadTable(page, 'structure_groupe.xlsx');
    await page.getByTestId('table-sheet').selectOption('BU');
    await expect(page.getByTestId('table-rows')).toContainText('EN-ING');
    await expect(page.getByTestId('table-blocking')).toHaveCount(0);
    await page.getByTestId('table-commit').click();
    await expect(page.getByTestId('table-done')).toBeVisible();

    await page.goto('/#/structure');
    await expect(page.getByText('École du Nord (fictive)').first()).toBeVisible();
  });

  test('downloads the Excel template of each kind', async ({ page }) => {
    await open(page, '/import');
    for (const kind of ['AMOUNTS', 'RATES']) {
      await pick(page, kind);
      const download = page.waitForEvent('download');
      await page.getByTestId('import-template').click();
      expect((await download).suggestedFilename()).toMatch(/\.xlsx$/);
    }
  });

  test('a read-only role cannot import a reference table', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/');
    await signInAs(page, 'auditeur');
    await page.goto('/#/import');
    await pick(page, 'RATES');
    await expect(page.getByTestId('table-readonly')).toBeVisible();
    await page.getByTestId('import-file-input').setInputFiles(fixture('taux_de_change_2026_2027.csv'));
    await expect(page.getByTestId('import-file-card')).toBeVisible();
    // The file is read locally but never staged: no columns step, no commit.
    await expect(page.getByTestId('table-step-2')).toHaveCount(0);
    await expect(page.getByTestId('table-commit')).toHaveCount(0);
  });
});
