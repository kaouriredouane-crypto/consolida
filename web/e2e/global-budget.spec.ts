import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Digits only, so that thin spaces and separators do not matter. */
const digits = (s: string | null) => (s ?? '').replace(/\D/g, '');

test.describe('Budget global (v1.3)', () => {
  test('an entity budget is entered, phased by the core and written to the version', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/global-budget');
    await expect(page.locator('main h1')).toHaveText('Budget global');
    await page.getByTestId('gb-entity').selectOption('UA');
    // Prior-year actuals by default, as reference.
    await expect(page.getByTestId('gb-reference')).toHaveValue('R2026');
    const grid = page.getByTestId('gb-grid');
    await expect(grid.locator('tr[data-testid^="gb-row-"]').first()).toBeVisible();
    const firstRow = grid.locator('tr[data-testid^="gb-row-"]').first();
    const account = ((await firstRow.getAttribute('data-testid')) ?? '').replace('gb-row-', '');

    // Annual amount in equal parts: 12 000 → 1 000 a month.
    await page.getByTestId(`gb-annual-${account}`).fill('12000');
    await page.getByTestId(`gb-annual-${account}`).blur();
    await firstRow.getByRole('button', { name: /Détail mensuel/ }).click();
    await expect(page.getByTestId(`gb-month-${account}-0`)).toHaveValue(/1\s?000/);
    // A month typed by hand: the line becomes « 12 mois saisis ».
    await page.getByTestId(`gb-month-${account}-0`).fill('2000');
    await page.getByTestId(`gb-month-${account}-0`).blur();
    await expect(page.getByTestId(`gb-phasing-${account}`)).toHaveValue('MONTHLY');
    await expect(page.getByTestId(`gb-annual-${account}`)).toHaveValue(/13\s?000/);

    // Reference + 5 % on every account that has one.
    await page.getByTestId('gb-uplift').click();
    await page.getByTestId('gb-uplift-rate').fill('5');
    await page.getByTestId('gb-uplift-rate').blur();
    await page.getByTestId('gb-uplift-dialog').getByRole('button', { name: 'Appliquer' }).click();
    await expect(page.getByTestId(`gb-phasing-${account}`)).toHaveValue(/PROFILE|EVEN/);

    // An account the entity does not use yet.
    await page.getByTestId('gb-add').click();
    await page.getByTestId('gb-add-dialog').getByRole('button', { name: 'Ajouter' }).click();

    await page.getByTestId('gb-save').click();
    await expect(page.getByTestId('gb-saved')).toContainText('Enregistré le');
    await expect(page.getByTestId('gb-save')).toBeDisabled();
    expect(digits(await page.getByTestId('gb-total-result').textContent())).not.toBe('');

    // The entry is a batch of the version, on the « Non réparti » BU.
    await open(page, '/import');
    await page.getByTestId('import-tabs').getByRole('radio', { name: 'Historique' }).click();
    await expect(page.getByTestId('import-history').getByText('Budget global').first()).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('read only for the general management, no reference on demand', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/global-budget');
    await signInAs(page, 'direction');
    await page.goto('/#/global-budget');
    await expect(page.getByTestId('global-budget')).toBeVisible();
    await expect(page.getByTestId('gb-save')).toHaveCount(0);
    await page.getByTestId('gb-reference').selectOption('');
    await expect(page.getByTestId('gb-total-products').locator('td').first()).toHaveText('0');
  });
});
