import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Digits only, so that thin spaces and separators do not matter. */
const digits = (s: string | null) => (s ?? '').replace(/\D/g, '');

test.describe('États CGNC consolidés (v1.5.1)', () => {
  test('balance sheet and CPC N / N-1, dedicated gap lines, source lines', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/statements');
    await expect(page.locator('main h1')).toHaveText('États CGNC consolidés');
    // The latest actual, compared with the actual of the year before.
    await expect(page.getByTestId('st-version')).toHaveValue('R2027');
    await expect(page.getByTestId('st-period')).toHaveValue('2027-03');
    await expect(page.getByTestId('st-compare')).toHaveValue('R2026');
    const summary = page.getByTestId('st-summary');
    await expect(summary).toContainText('Total actif = total passif');
    await expect(summary).toContainText('bilan à fin 2026-08, CPC au 2026-03');

    // Assets: gross, depreciation, net N, net N-1; totals tie.
    const assets = page.getByTestId('st-table-ASSETS');
    await expect(assets.locator('thead th')).toHaveCount(5);
    const totalAssets = page.getByTestId('st-row-ASSETS-totalAssets').locator('td');
    const totalLiabilities = page.getByTestId('st-row-LIABILITIES-totalLiabilities').locator('td');
    expect(digits(await totalAssets.nth(2).textContent())).not.toBe('');
    expect(digits(await totalAssets.nth(2).textContent())).toBe(
      digits(await totalLiabilities.nth(0).textContent()),
    );
    expect(digits(await totalAssets.nth(3).textContent())).toBe(
      digits(await totalLiabilities.nth(1).textContent()),
    );
    // The clinic's 5 000 MAD gap stays on its own line (k MAD).
    const gap = page.getByTestId('st-row-ASSETS-sheetGapAssets');
    await expect(gap).toContainText('Écarts de réciprocité intragroupe à justifier');
    expect(digits(await gap.locator('td').nth(2).textContent())).toBe('5');

    // A click on an amount opens its source lines, before eliminations.
    await page.getByTestId('st-row-ASSETS-receivables').locator('td').nth(2).getByRole('button').click();
    const drill = page.getByTestId('st-drill');
    await expect(drill).toBeVisible();
    await expect(drill).toContainText('Lot');
    await expect(page.getByRole('dialog')).toContainText('avant éliminations');
    await page.keyboard.press('Escape');

    // The CPC, I to XIII, with the result gap on its own line.
    await page.getByTestId('st-tab').getByRole('radio', { name: 'CPC' }).click();
    await expect(page.getByTestId('st-table-INCOME')).toBeVisible();
    await expect(page.getByTestId('st-row-INCOME-operatingResult')).toContainText(
      "III. Résultat d'exploitation",
    );
    await expect(page.getByTestId('st-row-INCOME-resultGap')).toBeVisible();
    await expect(page.getByTestId('st-row-INCOME-netResult')).toContainText('XIII. Résultat net');

    // Without a comparison, the N-1 column is empty.
    await page.getByTestId('st-compare').selectOption({ label: 'Aucune comparaison' });
    await expect(summary).toContainText('Sans comparaison N-1');
    await expect(page.getByTestId('st-row-INCOME-netResult').locator('td').last()).toHaveText('—');
    expect(errors).toEqual([]);
  });

  test('an entity controller gets the statements of their entity', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/statements');
    const all = digits(
      await page.getByTestId('st-row-ASSETS-totalAssets').locator('td').nth(2).textContent(),
    );
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/statements');
    await expect(page.getByTestId('statements')).toBeVisible();
    await expect(page.getByTestId('st-summary')).toContainText('Total actif = total passif');
    const own = digits(
      await page.getByTestId('st-row-ASSETS-totalAssets').locator('td').nth(2).textContent(),
    );
    expect(Number(own)).toBeGreaterThan(0);
    expect(Number(own)).toBeLessThan(Number(all));
  });
});
