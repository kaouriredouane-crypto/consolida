import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

test.describe('Immobilisations (v1.7.0)', () => {
  test('table, reconciliation, plan of an asset, add, dispose of and delete', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/assets');
    await expect(page.locator('main h1')).toHaveText('Immobilisations');
    await expect(page.getByTestId('as-version')).toHaveValue('R2027');
    await expect(page.getByTestId('as-period')).toHaveValue('2027-03');
    await expect(page.getByTestId('as-rubric-232')).toBeVisible();
    await expect(page.getByTestId('as-rubric-233')).toBeVisible();
    await expect(page.getByTestId('as-rubric-total')).toBeVisible();
    await expect(page.getByTestId('as-reco-total')).toBeVisible();
    await expect(page.getByTestId('as-asset-UA-UA-MAT-00')).toContainText('Cédé le 31/01/2027');

    // The plan of a declining asset.
    await page.getByTestId('as-plan-UA-UA-MAT-02').click();
    await expect(page.getByTestId('as-plan-method')).toHaveText('Dégressif');
    await expect(page.getByTestId('as-plan-coefficient')).toHaveText('2');
    await expect(page.getByTestId('as-plan-rate')).toHaveText('40,0 %');
    await expect(page.getByTestId('as-plan-years').locator('tbody tr')).toHaveCount(5);
    await page.keyboard.press('Escape');

    // A vehicle added to UA, then sold, then deleted.
    await page.getByTestId('as-scope').selectOption('UA');
    await page.getByTestId('as-add').click();
    await page.getByTestId('as-f-code').fill('VEH-09');
    await page.getByTestId('as-f-label').fill('Véhicule de service');
    await page.getByTestId('as-f-account').fill('2340');
    await page.getByTestId('as-f-in-service').fill('2026-10-01');
    await page.getByTestId('as-f-cost').fill('300 000');
    await page.getByTestId('as-f-life').fill('5,1');
    await expect(page.getByTestId('as-editor-ok')).toBeDisabled();
    await page.getByTestId('as-f-life').fill('5');
    await page.getByTestId('as-editor-ok').click();
    await expect(page.getByTestId('as-asset-UA-VEH-09')).toContainText('Véhicule de service');

    await page.getByTestId('as-edit-UA-VEH-09').click();
    await page.getByTestId('as-f-disposal-date').fill('2027-02-15');
    await page.getByTestId('as-f-disposal-price').fill('250 000');
    await page.getByTestId('as-editor-ok').click();
    await expect(page.getByTestId('as-asset-UA-VEH-09')).toContainText('Cédé le 15/02/2027');
    await expect(page.getByTestId('as-asset-UA-VEH-09')).toContainText('Résultat de cession');

    await page.getByTestId('as-delete-UA-VEH-09').click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Supprimer' }).click();
    await expect(page.getByTestId('as-asset-UA-VEH-09')).toHaveCount(0);

    await page.getByTestId('as-search').fill('zzz');
    await expect(page.getByTestId('as-register-empty')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('an entity controller edits its register; the direction only reads', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/assets');
    await expect(page.getByTestId('as-table')).toBeVisible();
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/assets');
    await expect(page.getByTestId('as-add')).toBeVisible();
    await expect(page.getByTestId('as-scope').locator('option')).toHaveCount(2);
    await expect(page.getByTestId('as-edit-UA-UA-MAT-01')).toBeVisible();

    await signInAs(page, 'direction');
    await page.goto('/#/assets');
    await expect(page.getByTestId('as-table')).toBeVisible();
    await expect(page.getByTestId('as-add')).toHaveCount(0);
    await expect(page.locator('[data-testid^="as-edit-"]')).toHaveCount(0);
    await expect(page.locator('[data-testid^="as-plan-"]').first()).toBeVisible();
  });
});
