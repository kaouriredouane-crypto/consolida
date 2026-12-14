import { expect, test, type Page } from '@playwright/test';
import { fixture, open, signInAs } from './helpers';

async function load(page: Page, name: string) {
  await page.getByTestId('import-file-input').setInputFiles(fixture(name));
  await expect(page.getByTestId('import-file-card')).toBeVisible();
  await expect(page.getByTestId('import-next')).toBeEnabled();
}

const next = (page: Page) => page.getByTestId('import-next').click();

test.describe('Import réel (phase 2)', () => {
  test('imports a budget with months in columns, maps an account, then cancels the batch', async ({
    page,
    isMobile,
  }) => {
    test.setTimeout(90_000);
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/import');
    await load(page, 'budget_ua_med_mois_en_colonnes.xlsx');
    await next(page);
    // Step 2: header row found below the title.
    await expect(page.getByTestId('import-headerRow')).toHaveValue('4');
    await next(page);
    await expect(page.getByTestId('import-orientation')).toContainText('Détectée automatiquement');
    await next(page);
    await expect(page.getByTestId('import-columns')).toBeVisible();
    await next(page);
    // Step 5: entity UA, BU MED, version B2027, fiscal year from September 2026.
    await page.getByTestId('import-entity').selectOption('UA');
    await page.getByTestId('import-bu').selectOption('MED');
    await page.getByTestId('import-version').selectOption('B2027');
    await expect(page.getByTestId('import-start-month')).toHaveValue('9');
    await expect(page.getByTestId('import-start-year')).toHaveValue('2026');
    await next(page);
    // Step 6: one account is not mapped; map it.
    await expect(page.getByTestId('import-step-6')).toBeVisible();
    const line = page.getByTestId('import-unmapped-618500');
    await expect(line).toBeVisible();
    await line.getByRole('combobox').selectOption('6131');
    await line.getByRole('button', { name: 'Relier', exact: true }).click();
    await expect(page.getByTestId('import-all-mapped')).toBeVisible();
    await next(page);
    // Step 7: Moroccan formats read, total of the file reconciled.
    await expect(page.getByTestId('import-total')).toContainText('égal à la ligne de total');
    await next(page);
    await expect(page.getByTestId('import-preview')).toBeVisible();
    await next(page);
    await page.getByTestId('import-commit').click();
    await expect(page.getByTestId('import-done')).toBeVisible();
    // History: the batch is listed, traced, then cancelled.
    await page.getByTestId('import-tabs').getByRole('radio', { name: 'Historique' }).click();
    const row = page.locator('[data-testid^="import-batch-"]').first();
    await expect(row).toContainText('budget_ua_med_mois_en_colonnes.xlsx');
    if (isMobile) {
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(overflow).toBeLessThanOrEqual(0);
    }
    await row.getByRole('button', { name: /Détail du lot/ }).click();
    await expect(page.getByTestId('import-trace').locator('tbody tr').first()).toContainText('711100');
    await page.keyboard.press('Escape');
    await row.getByRole('button', { name: /Annuler le lot/ }).click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Annuler le lot' }).click();
    await expect(row).toContainText('Annulé');
    expect(errors).toEqual([]);
  });

  test('creates the missing CGNC account from an unmapped line, then links it', async ({ page }) => {
    test.setTimeout(90_000);
    await open(page, '/import');
    await load(page, 'budget_ua_med_mois_en_colonnes.xlsx');
    for (let i = 0; i < 4; i += 1) await next(page);
    await page.getByTestId('import-entity').selectOption('UA');
    await page.getByTestId('import-bu').selectOption('MED');
    await page.getByTestId('import-version').selectOption('B2027');
    await next(page);
    await expect(page.getByTestId('import-step-6')).toBeVisible();
    const line = page.getByTestId('import-unmapped-618500');
    // Suggestions keep to the class of the line: no product for a charge.
    for (const s of await line.locator('[data-testid^="import-suggestion-"]').all()) {
      await expect(s).toHaveAttribute('data-testid', /import-suggestion-6/);
    }
    // The demo chart has no 618 heading: the CGNC heading is proposed first.
    const create = line.getByTestId('import-create-618500');
    await expect(create).toContainText("618 · Autres charges d'exploitation");
    await create.click();
    await expect(page.getByTestId('import-all-mapped')).toBeVisible();
    await page.goto('/#/settings/accounts');
    await expect(page.getByTestId('accounts-table')).toContainText("Autres charges d'exploitation");
  });

  test('reads a Windows-1252 CSV with a period column and flags the injected formula', async ({ page }) => {
    test.setTimeout(60_000);
    await open(page, '/import');
    await load(page, 'realise_cc_colonne_periode_cp1252.csv');
    for (let i = 0; i < 4; i += 1) await next(page);
    await page.getByTestId('import-version').selectOption('R2027');
    await next(page);
    await next(page);
    await expect(page.getByTestId('import-issues')).toContainText('Montant illisible');
    await expect(page.getByTestId('import-issues')).toContainText('=1+1');
  });

  test('spreads quarters of a legacy .xls file evenly over their months', async ({ page, isMobile }) => {
    test.skip(isMobile, 'wide table');
    test.setTimeout(60_000);
    await open(page, '/import');
    await load(page, 'budget_cc_hos_trimestres.xls');
    for (let i = 0; i < 4; i += 1) await next(page);
    await page.getByTestId('import-entity').selectOption('CC');
    await page.getByTestId('import-bu').selectOption('HOS');
    await page.getByTestId('import-version').selectOption('B2027');
    await next(page);
    await next(page);
    await next(page);
    await expect(page.getByTestId('import-preview').locator('thead th')).toHaveCount(14);
    await expect(page.getByTestId('import-preview-total')).toHaveText('32 220 000,01');
  });

  test('imports a trial balance: debit and credit netted by nature, balance-sheet accounts kept as a sibling batch', async ({
    page,
    isMobile,
  }) => {
    test.skip(isMobile, 'wide table');
    test.setTimeout(60_000);
    await open(page, '/import');
    await load(page, 'balance_ua_debit_credit.xlsx');
    await next(page);
    await expect(page.getByTestId('import-headerRow')).toHaveValue('4');
    await next(page);
    await next(page);
    // Step 4: debit and credit recognised, over the whole fiscal year.
    await expect(page.getByTestId('import-field-2')).toHaveValue('DEBIT');
    await expect(page.getByTestId('import-field-3')).toHaveValue('CREDIT');
    await expect(page.getByTestId('import-period-2')).toHaveValue('y');
    await next(page);
    await page.getByTestId('import-entity').selectOption('UA');
    // A trial balance has no BU yet: « Non réparti » is proposed.
    await expect(page.getByTestId('import-bu')).toHaveValue('*');
    await expect(page.getByText('Les montants vont dans la BU « Non réparti »')).toBeVisible();
    await page.getByTestId('import-version').selectOption('R2027');
    await expect(page.getByTestId('import-config-error')).toHaveCount(0);
    await next(page);
    await expect(page.getByTestId('import-all-mapped')).toBeVisible();
    await next(page);
    await expect(page.getByTestId('import-issues')).toContainText(
      'Comptes de bilan (classes 1 à 5) conservés pour le bilan',
    );
    await next(page);
    // 1 668 000 (rent, debit − credit) + 7 440 000 (salaries)
    // + 14 975 000 (tuition, credit − debit).
    await expect(page.getByTestId('import-preview-total')).toHaveText('24 083 000,00');
    await next(page);
    await page.getByTestId('import-commit').click();
    await expect(page.getByTestId('import-done')).toBeVisible();
    // Two sibling batches: the result and the balance sheet.
    await page.getByTestId('import-tabs').getByRole('radio', { name: 'Historique' }).click();
    const rows = page.locator('[data-testid^="import-batch-"]');
    await expect(rows.nth(0)).toContainText('balance_ua_debit_credit.xlsx');
    await expect(rows.nth(1)).toContainText('balance_ua_debit_credit.xlsx');
    await expect(page.getByTestId('import-history')).toContainText('Bilan');
  });

  test('a read-only role sees the history but cannot import', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/');
    await signInAs(page, 'auditeur');
    await page.goto('/#/import');
    await expect(page.getByTestId('import-readonly')).toBeVisible();
    await page.getByTestId('import-tabs').getByRole('radio', { name: 'Historique' }).click();
    await expect(
      page.getByText("Aucun import pour l'instant").or(page.getByTestId('import-history')),
    ).toBeVisible();
  });
});
