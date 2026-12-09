import { expect, test } from '@playwright/test';
import { fixture, open, signInAs } from './helpers';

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
