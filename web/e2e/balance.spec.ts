import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Digits only, so that thin spaces and separators do not matter. */
const digits = (s: string | null) => (s ?? '').replace(/\D/g, '');

test.describe('Balance consolidée (v1.5)', () => {
  test('entities, eliminations, reciprocity gap and source lines', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/balance');
    await expect(page.locator('main h1')).toHaveText('Balance consolidée');
    await page.getByTestId('bal-version').selectOption('R2027');
    await expect(page.getByTestId('bal-period')).toHaveValue('2027-03');
    await expect(page.getByTestId('bal-summary')).toContainText('Balance équilibrée');
    await expect(page.getByTestId('bal-summary')).toContainText('2 écarts de réciprocité');
    // The clinic's 5 000 MAD stays apart, on its own line.
    const gap = page.getByTestId('bal-row-SHEET_GAP-x');
    await expect(gap).toContainText('Écart de réciprocité — bilan');
    // Shown in k MAD (the default unit of the top bar).
    expect(digits(await gap.locator('td').last().textContent())).toBe('5');
    await expect(page.getByTestId('bal-pair-SHEET-CC-HO')).toContainText('À justifier');
    await expect(page.getByTestId('bal-pair-SHEET-UA-HO')).toContainText('Réciproque');
    // Intragroup receivables are cleared in the consolidated column.
    const receivables = page.getByTestId('bal-row-ACCOUNT-348');
    await expect(receivables).toBeVisible();
    await expect(receivables.locator('td').last()).toHaveText('—');

    // A click on an amount opens its source lines.
    await receivables.locator('td').nth(3).getByRole('button').click();
    const drill = page.getByTestId('bal-drill');
    await expect(drill).toBeVisible();
    await expect(drill.locator('tbody tr')).toHaveCount(3);
    await expect(drill).toContainText('Lot');
    await page.keyboard.press('Escape');

    // Level of detail: classes only.
    await page.getByTestId('bal-depth').getByRole('radio', { name: 'Classe' }).click();
    await expect(page.getByTestId('bal-row-ACCOUNT-3-class')).toBeVisible();
    await expect(page.getByTestId('bal-row-ACCOUNT-348')).toHaveCount(0);

    // A budget has no balance sheet: said plainly.
    await page.getByTestId('bal-version').selectOption('B2027');
    await expect(page.getByTestId('bal-warnings')).toContainText("n'a pas de bilan");
    expect(errors).toEqual([]);
  });

  test('an entity controller sees their entity alone', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/balance');
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/balance');
    await expect(page.getByTestId('balance')).toBeVisible();
    await page.getByTestId('bal-version').selectOption('R2027');
    const heads = page.getByTestId('bal-table').locator('thead th');
    await expect(heads).toHaveCount(5);
    await expect(heads.nth(1)).toHaveText('UA');
    await expect(page.getByTestId('bal-pairs')).toHaveCount(0);
  });
});
