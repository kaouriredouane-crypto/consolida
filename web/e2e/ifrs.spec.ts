import { expect, test } from '@playwright/test';
import { fixture, open, signInAs } from './helpers';

test.describe('Retraitements IFRS (v1.9.1)', () => {
  test('proposals cited by standard, validated and rejected with a reason', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/ifrs');
    await expect(page.locator('main h1')).toHaveText('Retraitements IFRS');
    await expect(page.getByTestId('ifrs-version')).toHaveValue('R2027');
    await expect(page.getByTestId('ifrs-opening')).toContainText('R2026');
    for (const id of ['pending', 'validated', 'equity', 'result'])
      await expect(page.getByTestId(`ifrs-kpi-${id}`)).toBeVisible();
    // The school has no contract: estimate from 6131, flagged.
    await expect(page.getByTestId('ifrs-warnings')).toContainText('UB');
    const ua = page.getByTestId('ifrs-card-UA-IFRS16');
    await expect(ua).toContainText('IFRS 16 §22, §26, §31, §36');
    await expect(ua).toContainText('Registre des contrats');
    await expect(page.getByTestId('ifrs-card-UB-IFRS16')).toContainText('Estimation (compte 6131)');
    await expect(page.getByTestId('ifrs-card-UB-IAS38')).toContainText('Frais de constitution');

    await page.getByTestId('ifrs-validate-UA-IFRS16').click();
    await expect(page.getByTestId('ifrs-status-UA-IFRS16')).toHaveText('Validée');
    await expect(page.getByTestId('ifrs-kpi-validated')).toContainText('1');

    await page.getByTestId('ifrs-reject-UB-IAS38').click();
    const dialog = page.getByTestId('ifrs-reject-dialog');
    await expect(page.getByTestId('ifrs-reject-dialog-ok')).toBeDisabled();
    await dialog.getByTestId('ifrs-reject-reason').fill('Non significatif');
    await page.getByTestId('ifrs-reject-dialog-ok').click();
    await expect(dialog).toHaveCount(0);
    await expect(page.getByTestId('ifrs-status-UB-IAS38')).toHaveText('Rejetée');
    await expect(page.getByTestId('ifrs-card-UB-IAS38')).toContainText('Non significatif');

    await page.getByTestId('ifrs-filter').getByText('IAS 19', { exact: false }).click();
    await expect(page.getByTestId('ifrs-card-UA-IAS19')).toContainText('IAS 19 §57');
    await expect(page.getByTestId('ifrs-card-UA-IFRS16')).toHaveCount(0);
    expect(errors).toEqual([]);
  });

  test('registers and assumptions are edited by the group', async ({ page }) => {
    await open(page, '/ifrs');
    await page.getByTestId('ifrs-tabs').getByText('Contrats de location', { exact: true }).click();
    await expect(page.getByTestId('ifrs-lease-BAIL-CAMPUS')).toBeVisible();
    await page.getByTestId('ifrs-lease-add').click();
    const dialog = page.getByTestId('ifrs-lease-dialog');
    await dialog.getByTestId('ifrs-lease-entity').selectOption('UB');
    await dialog.getByTestId('ifrs-lease-code').fill('BAIL-TEST');
    await dialog.getByTestId('ifrs-lease-start').fill('2025-09-01');
    await dialog.getByTestId('ifrs-lease-months').fill('36');
    await dialog.getByTestId('ifrs-lease-payment').fill('50 000');
    await dialog.getByTestId('ifrs-lease-rate').fill('6');
    await page.getByTestId('ifrs-lease-dialog-ok').click();
    await expect(dialog).toHaveCount(0);
    await expect(page.getByTestId('ifrs-lease-BAIL-TEST')).toBeVisible();

    await page.getByTestId('ifrs-tabs').getByText('Personnel', { exact: true }).click();
    await expect(page.getByTestId('ifrs-employee-S-U01')).toBeVisible();

    await page.getByTestId('ifrs-tabs').getByText('Hypothèses', { exact: true }).click();
    await expect(page.getByTestId('ifrs-set-tax')).toHaveValue('20');
    await expect(page.getByTestId('ifrs-band-hours-0')).toHaveValue('96');
    await page.getByTestId('ifrs-set-tax').fill('31');
    await page.getByTestId('ifrs-set-save').click();
    await expect(page.getByText('Hypothèses enregistrées')).toBeVisible();
    await expect(page.getByTestId('ifrs-set-tax')).toHaveValue('31');
    await page.getByTestId('ifrs-set-scope').selectOption('CC');
    await expect(page.getByTestId('ifrs-set-inherits')).toBeVisible();
    await page.getByTestId('ifrs-set-own').check();
    await expect(page.getByTestId('ifrs-hyp-retirementAge')).toHaveValue('60');
  });

  test('the leases are imported from a table file', async ({ page }) => {
    test.setTimeout(90_000);
    await open(page, '/import');
    const radio = page.getByTestId('import-kind-LEASES');
    await page.locator('label', { has: radio }).click();
    await expect(radio).toBeChecked();
    await page.getByTestId('import-file-input').setInputFiles(fixture('contrats_location.csv'));
    await expect(page.getByTestId('table-step-2')).toBeVisible();
    await expect(page.getByTestId('table-rows')).toContainText('BAIL-RABAT');
    await expect(page.getByTestId('table-blocking')).toHaveCount(0);
    await page.getByTestId('table-commit').click();
    await expect(page.getByTestId('table-done')).toBeVisible();
    await page.goto('/#/ifrs');
    await expect(page.getByTestId('ifrs-card-UB-IFRS16')).toContainText('Registre des contrats');
  });

  test('an entity controller sees its entity, without salaries or decisions', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/ifrs');
    await expect(page.getByTestId('ifrs-band')).toBeVisible();
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/ifrs');
    await expect(page.getByTestId('ifrs-card-UA-IFRS16')).toBeVisible();
    await expect(page.getByTestId('ifrs-card-CC-IFRS16')).toHaveCount(0);
    await expect(page.getByTestId('ifrs-validate-UA-IFRS16')).toHaveCount(0);
    await page.getByTestId('ifrs-tabs').getByText('Personnel', { exact: true }).click();
    await expect(page.getByTestId('ifrs-staff-counts')).toContainText('4 salariés');
    await expect(page.getByTestId('ifrs-staff')).toHaveCount(0);
  });

  test('the goodwill is tested for impairment by subsidiary (IAS 36)', async ({ page, isMobile }) => {
    await open(page, '/ifrs');
    // The clinic's business plan falls short: a forecast proposal.
    await expect(page.getByTestId('ifrs-card-CC-IAS36')).toContainText("Plan d'affaires saisi");
    await expect(page.getByTestId('ifrs-card-CC-IAS36')).toContainText('IAS 36 §');
    await page.getByTestId('ifrs-tabs').getByText('Dépréciation', { exact: true }).click();
    await expect(page.getByTestId('ifrs-imp-CC-result')).toContainText('Dépréciation proposée');
    await expect(page.getByTestId('ifrs-imp-UB-result')).toHaveText('Pas de dépréciation');
    await expect(page.getByTestId('ifrs-imp-UB')).toContainText('Prérempli à partir du résultat');
    // A weak plan for the university impairs its goodwill too.
    for (let i = 1; i <= 5; i++) await page.getByTestId(`ifrs-imp-UB-flow-${i}`).fill('1 000');
    await page.getByTestId('ifrs-imp-UB-growth').fill('10');
    await page.getByTestId('ifrs-imp-UB-discount').fill('8');
    await expect(page.getByTestId('ifrs-imp-UB-save')).toBeDisabled();
    await page.getByTestId('ifrs-imp-UB-growth').fill('2');
    await page.getByTestId('ifrs-imp-UB-save').click();
    await expect(page.getByText('Hypothèses IAS 36 de UB enregistrées')).toBeVisible();
    await expect(page.getByTestId('ifrs-imp-UB-result')).toContainText('Dépréciation proposée');
    await expect(page.getByTestId('ifrs-imp-UB')).toContainText('Perte non affectée');
    await page.getByTestId('ifrs-imp-UB-reset').click();
    await expect(page.getByTestId('ifrs-imp-UB-result')).toHaveText('Pas de dépréciation');

    if (isMobile) return; // the lock button is in the desktop top bar
    await signInAs(page, 'auditeur');
    await page.goto('/#/ifrs');
    await page.getByTestId('ifrs-tabs').getByText('Dépréciation', { exact: true }).click();
    await expect(page.getByTestId('ifrs-imp-CC')).toBeVisible();
    await expect(page.getByTestId('ifrs-imp-CC-flow-1')).toBeDisabled();
    await expect(page.getByTestId('ifrs-imp-CC-save')).toHaveCount(0);
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/ifrs');
    await page.getByTestId('ifrs-tabs').getByText('Dépréciation', { exact: true }).click();
    await expect(page.getByTestId('ifrs-imp-empty')).toBeVisible();
  });
});
