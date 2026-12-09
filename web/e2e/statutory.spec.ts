import { expect, test } from '@playwright/test';
import { fixture, open, signInAs } from './helpers';

test.describe('Consolidation statutaire (v1.9.0)', () => {
  test('perimeter, balanced statements, journal and register editing', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/statutory');
    await expect(page.locator('main h1')).toHaveText('Consolidation statutaire');
    await expect(page.getByTestId('sc-version')).toHaveValue('R2027');
    await expect(page.getByTestId('st-summary')).toContainText('Total actif = total passif');
    for (const id of ['assets', 'group', 'minorities', 'goodwill'])
      await expect(page.getByTestId(`sc-kpi-${id}`)).toBeVisible();

    // Perimeter derived from the register of the demo.
    await expect(page.getByTestId('sc-perimeter-HO')).toContainText('Société mère');
    await expect(page.getByTestId('sc-perimeter-UB')).toContainText('Intégration globale');
    await expect(page.getByTestId('sc-perimeter-UB')).toContainText('85');
    await expect(page.getByTestId('sc-shares-HO')).toBeVisible();

    // Statements and journal.
    await page.getByTestId('sc-tabs').getByText('Bilan', { exact: true }).click();
    await expect(page.getByText('Intérêts minoritaires').first()).toBeVisible();
    await page.getByTestId('sc-tabs').getByText('Écritures', { exact: true }).click();
    await expect(page.getByTestId('sc-journal-line').first()).toBeVisible();
    await expect(page.getByTestId('sc-journal-total')).toBeVisible();

    // Register: UB drops to 40 %, so it becomes an associate (equity method).
    await page.getByTestId('sc-tabs').getByText('Registre', { exact: true }).click();
    await expect(page.getByTestId('sc-register-HO-UB')).toBeVisible();
    await page.getByTestId('sc-edit-HO-UB').click();
    const dialog = page.getByTestId('sc-link-dialog');
    await dialog.getByTestId('sc-link-interest').fill('40');
    await dialog.getByTestId('sc-link-control').fill('40');
    await page.getByTestId('sc-link-dialog-ok').click();
    await expect(dialog).toHaveCount(0);
    await page.getByTestId('sc-tabs').getByText('Périmètre', { exact: true }).click();
    await expect(page.getByTestId('sc-perimeter-UB')).toContainText('Mise en équivalence');

    // Deleting the clinic's link takes it out of the perimeter.
    await page.getByTestId('sc-tabs').getByText('Registre', { exact: true }).click();
    await page.getByTestId('sc-delete-HO-CC').click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Supprimer' }).click();
    await expect(page.getByTestId('sc-register-HO-CC')).toHaveCount(0);
    await page.getByTestId('sc-tabs').getByText('Périmètre', { exact: true }).click();
    await expect(page.getByTestId('sc-perimeter-CC')).toContainText('Hors périmètre');
    expect(errors).toEqual([]);
  });

  test('the register is imported from a table file', async ({ page }) => {
    test.setTimeout(90_000);
    await open(page, '/import');
    const radio = page.getByTestId('import-kind-PARTICIPATIONS');
    await page.locator('label', { has: radio }).click();
    await expect(radio).toBeChecked();
    await page.getByTestId('import-file-input').setInputFiles(fixture('registre_participations.csv'));
    await expect(page.getByTestId('table-step-2')).toBeVisible();
    await expect(page.getByTestId('table-rows')).toContainText('CC');
    await expect(page.getByTestId('table-blocking')).toHaveCount(0);
    await page.getByTestId('table-commit').click();
    await expect(page.getByTestId('table-done')).toBeVisible();
    await page.goto('/#/statutory');
    await expect(page.getByTestId('sc-perimeter-CC')).toContainText('Intégration globale');
    await expect(page.getByTestId('sc-perimeter-CC')).toContainText('60');
  });

  test('an entity controller cannot see the statutory consolidation', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/statutory');
    await expect(page.getByTestId('sc-perimeter')).toBeVisible();
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/statutory');
    await expect(page.getByTestId('sc-forbidden')).toBeVisible();
    await expect(page.getByText('Réservé aux rôles groupe')).toBeVisible();
  });
});
