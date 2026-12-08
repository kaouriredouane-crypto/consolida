import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Digits only, so that thin spaces and separators do not matter. */
const digits = (s: string | null) => (s ?? '').replace(/\D/g, '');

test.describe('Répartition analytique (v1.4)', () => {
  test('a rule allocates the « Non réparti » BU and the rest stays visible', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    // A global budget on UA feeds the « Non réparti » BU.
    await open(page, '/global-budget');
    await page.getByTestId('gb-entity').selectOption('UA');
    const firstRow = page.getByTestId('gb-grid').locator('tr[data-testid^="gb-row-"]').first();
    await expect(firstRow).toBeVisible();
    const account = ((await firstRow.getAttribute('data-testid')) ?? '').replace('gb-row-', '');
    await page.getByTestId(`gb-annual-${account}`).fill('12000');
    await page.getByTestId(`gb-annual-${account}`).blur();
    await page.getByTestId('gb-save').click();
    await expect(page.getByTestId('gb-saved')).toContainText('Enregistré le');

    await open(page, '/analytic');
    await expect(page.locator('main h1')).toHaveText('Répartition analytique');
    await page.getByTestId('an-version').selectOption('B2027');
    await page.getByTestId('an-entity').selectOption('UA');
    const row = page.getByTestId(`an-row-${account}`);
    await expect(row).toContainText('Aucune règle');
    await expect(page.getByTestId('an-status')).toContainText('Pas encore appliquée');

    // 60 % to MED on everything; 40 % stays unallocated.
    await page.getByTestId('an-add').click();
    const dialog = page.getByTestId('an-rule-dialog');
    await dialog.getByTestId('an-rule-scope').selectOption('NATURE');
    await dialog.getByTestId('an-share-MED').fill('60');
    await dialog.getByTestId('an-share-MED').blur();
    await dialog.getByRole('button', { name: 'Enregistrer la règle' }).click();
    await expect(dialog).toHaveCount(0);
    await expect(page.getByTestId('an-rule-R1')).toContainText('MED 60');
    await expect(row).toContainText('R1');
    const cells = row.locator('td');
    expect(digits(await cells.last().textContent())).toBe('4800');

    // Too much: the core refuses it and says why.
    await page.getByTestId('an-edit-R1').click();
    await dialog.getByTestId('an-share-PHA').fill('50');
    await dialog.getByTestId('an-share-PHA').blur();
    await dialog.getByRole('button', { name: 'Enregistrer la règle' }).click();
    await expect(dialog).toContainText('dépasse 100 %');
    await dialog.getByRole('button', { name: 'Annuler' }).click();

    await page.getByTestId('an-apply').click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Appliquer' }).click();
    await expect(page.getByTestId('an-status')).toContainText('Répartition à jour');

    await open(page, '/import');
    await page.getByTestId('import-tabs').getByRole('radio', { name: 'Historique' }).click();
    await expect(
      page.getByTestId('import-history').getByText('Répartition analytique').first(),
    ).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('read only for the general management', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/analytic');
    await signInAs(page, 'direction');
    await page.goto('/#/analytic');
    await expect(page.getByTestId('analytic')).toBeVisible();
    await expect(page.getByTestId('an-apply')).toHaveCount(0);
    await expect(page.getByTestId('an-add')).toHaveCount(0);
  });
});
