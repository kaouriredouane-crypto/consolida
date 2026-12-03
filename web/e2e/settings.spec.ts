import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** v0.2.2: reference data (chart, mappings, rates, drivers, thresholds, allocation, axes). */
test.describe('référentiels', () => {
  test.skip(({ isMobile }) => isMobile, 'parcours de saisie testé sur PC');

  test('chaque onglet affiche les référentiels de démonstration', async ({ page }) => {
    await open(page, '/settings');
    await expect(page.getByTestId('holding-name')).toHaveValue(/Atlas/);
    const tabs: [string, string][] = [
      ['accounts', 'accounts-table'],
      ['mapping', 'mapping-table'],
      ['rates', 'rates-table'],
      ['drivers', 'drivers-table'],
      ['thresholds', 'thresholds-table'],
      ['allocation', 'allocation-table'],
      ['intercompany', 'intercompany-table'],
      ['versions', 'versions-table'],
      ['axes', 'axes-matrix-table'],
    ];
    for (const [tab, table] of tabs) {
      await page.getByTestId(`settings-tab-${tab}`).click();
      await expect(page.getByTestId(table)).toBeVisible();
    }
    await expect(page.getByTestId('groups-table')).toContainText('POLE-SANTE');
  });

  test('ajouter un poste, puis refuser la suppression d’un poste utilisé', async ({ page }) => {
    await open(page, '/settings/accounts');
    await page.getByTestId('accounts-add').click();
    const form = page.getByTestId('accounts-form');
    await form.getByTestId('field-code').fill('6135');
    await form.getByTestId('field-parent').selectOption('61');
    await form.getByTestId('field-labelFr').fill('Sous-traitance');
    await form.getByTestId('field-labelEn').fill('Subcontracting');
    await form.getByTestId('form-save').click();
    const table = page.getByTestId('accounts-table');
    await expect(table.getByRole('row', { name: /6135/ })).toContainText('Sous-traitance');

    // 6137 is an intragroup flow account: deletion refused by the core.
    await table.getByRole('row', { name: /^6137/ }).getByTestId('accounts-delete').click();
    await page.getByTestId('confirm-ok').click();
    await expect(page.getByTestId('confirm-error')).toContainText('utilisé');
  });

  test('créer une version de scénario, et les champs « Valeurs » des axes sont titrés', async ({ page }) => {
    await open(page, '/settings/versions');
    await expect(page.getByTestId('versions-table')).toContainText('B2027');
    await page.getByTestId('versions-add').click();
    const form = page.getByTestId('versions-form');
    await form.getByTestId('field-code').fill('s2027');
    await form.getByTestId('field-kind').selectOption('SCENARIO');
    await form.getByTestId('field-label').fill('Scénario prudent 2027');
    await form.getByTestId('form-save').click();
    await expect(page.getByTestId('versions-table').getByRole('row', { name: /S2027/ })).toContainText(
      'Scénario',
    );

    await page.getByTestId('settings-tab-axes').click();
    await page.getByTestId('axes-add').click();
    const values = page.getByTestId('axis-values');
    await expect(values).toContainText('Code');
    await expect(values).toContainText('Libellé');
    await expect(values.getByPlaceholder('ex. CAS')).toBeVisible();
  });

  test('aperçu de correspondance et import de taux ligne par ligne', async ({ page }) => {
    await open(page, '/settings/mapping');
    await page.getByTestId('mapping-preview-text').fill('613700;Frais holding\n999999;Inconnu');
    await page.getByTestId('mapping-preview-run').click();
    const preview = page.getByTestId('mapping-preview-table');
    await expect(preview.getByRole('row', { name: /613700/ })).toContainText('6137');
    await expect(preview.getByRole('row', { name: /999999/ })).toContainText('Aucune');

    await page.getByTestId('settings-tab-rates').click();
    await page.getByTestId('rates-import-text').fill('USD;MAD;2027-01;CLOSE;9,92\nUSD;MAD;2027-13;AVG;9,9');
    await page.getByTestId('rates-import-run').click();
    await expect(page.getByTestId('rates-import-errors')).toContainText('Ligne 2');
    await expect(page.getByTestId('rates-table')).toContainText('USD → MAD');
  });

  test('clé à parts fixes : le total de 100 % est exigé par le cœur', async ({ page }) => {
    await open(page, '/settings/allocation');
    await page.getByTestId('allocation-add').click();
    const form = page.getByTestId('allocation-form');
    await form.getByTestId('field-code').fill('TEST');
    await form.getByTestId('field-name').fill('Clé de test');
    await form.getByTestId('field-method').selectOption('FIXED');
    const targets = form.getByTestId('allocation-targets');
    await targets.getByRole('checkbox').first().check();
    await targets.getByRole('textbox').first().fill('60');
    await expect(form.getByTestId('allocation-total')).toContainText('60');
    await form.getByTestId('form-save').click();
    await expect(form.getByTestId('form-error')).toContainText('100');
  });

  test('matrice des axes : modification en masse puis enregistrement', async ({ page }) => {
    await open(page, '/settings/axes');
    const matrix = page.getByTestId('axes-matrix-table');
    await matrix.getByRole('checkbox').first().check();
    await page.getByTestId('axes-bulk-value').selectOption({ index: 1 });
    await page.getByTestId('axes-bulk-apply').click();
    await page.getByTestId('axes-matrix-save').click();
    await expect(page.getByTestId('axes-matrix-save')).toBeDisabled();
  });

  test('la couleur du holding s’applique à toute l’interface', async ({ page }) => {
    await open(page, '/settings');
    await page.getByTestId('holding-accent').fill('#0f766e');
    await page.getByTestId('holding-save').click();
    await page.getByTestId('settings-tab-accounts').click();
    const accent = await page.evaluate(() =>
      getComputedStyle(document.documentElement).getPropertyValue('--accent').trim(),
    );
    expect(accent).not.toBe('');
    expect(accent.toLowerCase()).not.toBe('#1f4fd8');
  });

  test('direction : référentiels en lecture seule, sans bouton de modification', async ({ page }) => {
    await open(page, '/settings/accounts');
    await signInAs(page, 'direction');
    await page.goto('/#/settings/accounts');
    await expect(page.getByTestId('settings-readonly')).toBeVisible();
    await expect(page.getByTestId('accounts-table')).toBeVisible();
    await expect(page.getByTestId('accounts-add')).toHaveCount(0);
    await expect(page.getByTestId('accounts-edit')).toHaveCount(0);
  });
});

test('mobile : aucun onglet des référentiels ne déborde horizontalement', async ({ page, isMobile }) => {
  test.skip(!isMobile, 'contrôle propre au mobile');
  for (const s of [
    '',
    '/accounts',
    '/mapping',
    '/rates',
    '/drivers',
    '/thresholds',
    '/allocation',
    '/intercompany',
    '/axes',
    '/versions',
  ]) {
    await open(page, `/settings${s}`);
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, s || '/holding').toBeLessThanOrEqual(0);
  }
});
