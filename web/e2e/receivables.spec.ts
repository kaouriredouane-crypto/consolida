import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { fixture, open, signInAs } from './helpers';
import * as XLSX from 'xlsx';

test.describe('Comptes clients (v1.8.0)', () => {
  test('aged balance, debtors, trend, reconciliation and deletion of a source', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/receivables');
    await expect(page.locator('main h1')).toHaveText('Comptes clients');
    await expect(page.getByTestId('rc-version')).toHaveValue('R2027');
    await expect(page.getByTestId('rc-period')).toHaveValue('2027-03');
    await expect(page.getByTestId('rc-kpi-total')).toBeVisible();
    await expect(page.getByTestId('rc-kpi-dso')).not.toContainText('n.d.');
    await expect(page.getByTestId('rc-aging-UA')).toBeVisible();
    await expect(page.getByTestId('rc-aging-CC')).toBeVisible();
    await expect(page.getByTestId('rc-aging-total')).toBeVisible();
    // The administrator sees the names of the customers.
    await expect(page.getByTestId('rc-masked')).toHaveCount(0);
    await expect(page.getByTestId('rc-debtor-UA-C001')).toContainText('Étudiant fictif 01');
    // The universities reconcile, the clinic shows a gap.
    await expect(page.getByTestId('rc-reco-UA').locator('td').nth(3)).toHaveText('—');
    await expect(page.getByTestId('rc-reco-CC').locator('td').nth(3)).not.toHaveText('—');
    await expect(page.getByTestId('rc-warnings')).toContainText('ne concordent pas');
    await expect(page.getByTestId('rc-trend')).toBeVisible();

    // Scope: the clinic only, followed through aged balances (no DSO).
    await page.getByTestId('rc-scope').selectOption('CC');
    await expect(page.getByTestId('rc-aging-UA')).toHaveCount(0);
    await expect(page.getByTestId('rc-kpi-dso')).toContainText('n.d.');

    // Deleting the clinic's aged balance of March leaves no data for it at that date.
    await page.getByTestId('rc-delete-CC-AGED-2027-03-31').click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Supprimer' }).click();
    await expect(page.getByTestId('rc-source-CC-AGED-2027-03-31')).toHaveCount(0);
    await expect(page.getByText('Aucun compte client importé', { exact: true })).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('an entity controller sees codes only; the direction reads without deleting', async ({
    page,
    isMobile,
  }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/receivables');
    await expect(page.getByTestId('rc-aging')).toBeVisible();
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/receivables');
    await expect(page.getByTestId('rc-masked')).toBeVisible();
    await expect(page.getByTestId('rc-debtor-UA-C001')).toContainText('Nom masqué');
    await expect(page.getByTestId('rc-debtor-UA-C001')).not.toContainText('fictif');
    await expect(page.getByTestId('rc-delete-UA-LEDGER-ledger')).toBeVisible();

    await signInAs(page, 'direction');
    await page.goto('/#/receivables');
    await expect(page.getByTestId('rc-aging')).toBeVisible();
    await expect(page.getByTestId('rc-masked')).toBeVisible();
    await expect(page.locator('[data-testid^="rc-delete-"]')).toHaveCount(0);
  });

  test('imports a customer ledger and an aged balance for the holding', async ({ page }) => {
    test.setTimeout(90_000);
    await open(page, '/import');
    for (const [kind, file, row] of [
      ['RECEIVABLES', 'grand_livre_clients.csv', 'FA-0003'],
      ['AGED_RECEIVABLES', 'balance_agee_clients.csv', 'K002'],
    ] as const) {
      const radio = page.getByTestId(`import-kind-${kind}`);
      await page.locator('label', { has: radio }).click();
      await expect(radio).toBeChecked();
      await page.getByTestId('import-file-input').setInputFiles(fixture(file));
      await expect(page.getByTestId('table-step-2')).toBeVisible();
      await expect(page.getByTestId('table-rows')).toContainText(row);
      await expect(page.getByTestId('table-blocking')).toHaveCount(0);
      await page.getByTestId('table-commit').click();
      await expect(page.getByTestId('table-done')).toBeVisible();
      await page.getByTestId('table-again').click();
    }
    await page.goto('/#/receivables');
    await page.getByTestId('rc-scope').selectOption('HO');
    // The ledger is preferred to the aged balance of the same date.
    await expect(page.getByTestId('rc-reco-HO')).toContainText('Grand livre');
    await expect(page.getByTestId('rc-debtor-HO-K002')).toContainText('Client fictif B');
    await expect(page.getByTestId('rc-source-HO-LEDGER-ledger')).toBeVisible();
    await expect(page.getByTestId('rc-source-HO-AGED-2027-03-31')).toBeVisible();
  });
});

test.describe('Provisions et relances (v1.8.1)', () => {
  test('grid, exceptions, reminders and Excel export without names', async ({ page, isMobile }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/receivables');
    await page.getByTestId('rc-tabs').getByRole('radio', { name: 'Provisions' }).click();
    await expect(page.getByTestId('rc-grid')).toBeVisible();
    await expect(page.getByTestId('rc-grid-4')).toHaveValue('25');
    await expect(page.getByTestId('rc-prov-CC-C001')).toContainText('Taux forcé 50');
    await expect(page.getByTestId('rc-prov-UA-C003')).toContainText('Exclu');
    await expect(page.getByTestId('rc-prov-entity-UA')).toContainText('Dotation 6196');
    const before = await page.getByTestId('rc-prov-entity-total').locator('td').nth(2).textContent();

    // A stricter grid raises the proposal.
    await page.getByTestId('rc-grid-4').fill('50');
    await page.getByTestId('rc-grid-save').click();
    await expect(page.getByText('Grille de provisionnement enregistrée')).toBeVisible();
    await expect(page.getByTestId('rc-prov-entity-total').locator('td').nth(2)).not.toHaveText(before ?? '');
    // A decreasing grid is refused by the core.
    await page.getByTestId('rc-grid-5').fill('10');
    await page.getByTestId('rc-grid-save').click();
    await expect(
      page.getByText('croissants avec l’ancienneté').or(page.getByText("croissants avec l'ancienneté")),
    ).toBeVisible();
    await page.getByTestId('rc-grid-reset').click();
    await expect(page.getByTestId('rc-grid-4')).toHaveValue('25');

    // A new exception needs a reason.
    await page.getByTestId('rc-rule-add').click();
    const dialog = page.getByTestId('rc-rule-dialog');
    await dialog.getByTestId('rc-rule-entity').selectOption('UA');
    await dialog.getByTestId('rc-rule-customer').fill('C001');
    await dialog.getByTestId('rc-rule-kind').selectOption('RATE');
    await dialog.getByTestId('rc-rule-rate').fill('100');
    await expect(dialog.getByRole('button', { name: 'Enregistrer' })).toBeDisabled();
    await dialog.getByTestId('rc-rule-reason').fill('Procédure collective');
    await dialog.getByRole('button', { name: 'Enregistrer' }).click();
    await expect(page.getByTestId('rc-prov-UA-C001')).toContainText('Procédure collective');
    // Back to the grid removes it.
    await page.getByTestId('rc-rule-edit-UA-C001').click();
    await dialog.getByTestId('rc-rule-kind').selectOption('GRID');
    await dialog.getByRole('button', { name: 'Enregistrer' }).click();
    await expect(page.getByTestId('rc-prov-customers')).not.toContainText('Procédure collective');

    // Reminders: record a formal notice, then clear it.
    await page.getByTestId('rc-tabs').getByRole('radio', { name: 'Relances' }).click();
    const row = page.getByTestId('rc-dunning-UA-C001');
    await expect(row).toContainText('2e relance');
    await page.getByTestId('rc-dunning-edit-UA-C001').click();
    const reminder = page.getByTestId('rc-dunning-dialog');
    await reminder.getByTestId('rc-dunning-level').selectOption('NOTICE');
    await reminder.getByTestId('rc-dunning-date').fill('2027-04-02');
    await reminder.getByTestId('rc-dunning-comment').fill('Lettre recommandée');
    await reminder.getByRole('button', { name: 'Enregistrer' }).click();
    await expect(row).toContainText('Lettre recommandée');
    await expect(page.getByTestId('rc-dunning-behind-UA-C001')).toHaveCount(0);
    await page.getByTestId('rc-dunning-clear-UA-C001').click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Effacer' }).click();
    await expect(row).toContainText('Jamais relancé');

    if (!isMobile) {
      await page.getByTestId('export-menu').click();
      const download = page.waitForEvent('download');
      await page.getByTestId('export-xlsx').click();
      const file = await download;
      const wb = XLSX.read(readFileSync(await file.path()), { type: 'buffer' });
      expect(wb.SheetNames).toContain('Relances à mener');
      const cells = wb.SheetNames.flatMap((n) =>
        Object.entries(wb.Sheets[n] ?? {})
          .filter(([ref]) => !ref.startsWith('!'))
          .map(([, c]) => String((c as XLSX.CellObject).v)),
      );
      expect(cells).toContain('C001');
      expect(cells.some((c) => c.includes('fictif'))).toBe(false);
    }
    expect(errors).toEqual([]);
  });

  test('an entity controller edits its own customers; the grid stays with the group', async ({
    page,
    isMobile,
  }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/receivables');
    await expect(page.getByTestId('rc-aging')).toBeVisible();
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/receivables');
    await page.getByTestId('rc-tabs').getByRole('radio', { name: 'Provisions' }).click();
    await expect(page.getByTestId('rc-grid-save')).toHaveCount(0);
    await expect(
      page.getByText('Seuls l’Administrateur groupe').or(page.getByText("Seuls l'Administrateur groupe")),
    ).toBeVisible();
    await expect(page.getByTestId('rc-rule-edit-UA-C003')).toBeVisible();
    await expect(page.getByTestId('rc-rule-edit-CC-C001')).toHaveCount(0);
    await expect(page.getByTestId('rc-prov-UA-C003')).toContainText('Nom masqué');

    await signInAs(page, 'direction');
    await page.goto('/#/receivables');
    await page.getByTestId('rc-tabs').getByRole('radio', { name: 'Relances' }).click();
    await expect(page.getByTestId('rc-dunning')).toBeVisible();
    await expect(page.locator('[data-testid^="rc-dunning-edit-"]')).toHaveCount(0);
  });
});
