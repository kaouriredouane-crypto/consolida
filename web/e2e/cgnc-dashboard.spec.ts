import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Digits only, so that thin spaces and separators do not matter. */
const digits = (s: string | null) => (s ?? '').replace(/\D/g, '');

test.describe('Tableau de bord consolidé (v1.5.2)', () => {
  test('indicators N / N-1, SIG cascade, structure, contribution and ESG', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/cgnc-dashboard');
    await expect(page.locator('main h1')).toHaveText('Tableau de bord consolidé');
    await expect(page.getByTestId('cd-version')).toHaveValue('R2027');
    await expect(page.getByTestId('cd-compare')).toHaveValue('R2026');
    await expect(page.getByTestId('cd-compare-note')).toContainText('bilan à fin 2026-08');

    // Every indicator shows N and N-1.
    for (const key of ['revenue', 'ebitda', 'caf', 'workingCapital', 'autonomy', 'liquidity', 'roe']) {
      const cell = page.getByTestId(`cd-kpi-${key}`);
      await expect(cell).toContainText('N-1 :');
      await expect(cell).not.toContainText('n.d.');
    }
    await expect(page.getByTestId('cd-kpi-liquidity')).toContainText('×');
    await expect(page.getByTestId('cd-kpi-roe')).toContainText('%');

    // The charts are drawn.
    await expect(page.getByTestId('cd-cascade').locator('canvas').first()).toBeVisible();
    await expect(page.getByTestId('cd-structure').locator('canvas').first()).toBeVisible();

    // The TFR ends on the net result shown in the band.
    const tfrResult = page.getByTestId('cd-tfr-netResult').locator('td').first();
    const kpiResult = page.getByTestId('cd-kpi-netResult').locator('p').first();
    expect(digits(await tfrResult.textContent())).not.toBe('');
    expect(digits(await tfrResult.textContent())).toBe(digits(await kpiResult.textContent()));
    // The contribution total is the group's net result.
    const total = page.getByTestId('cd-contribution-total').locator('td').last();
    expect(digits(await total.textContent())).toBe(digits(await tfrResult.textContent()));
    await expect(page.getByTestId('cd-caf-caf')).toBeVisible();
    // Total assets = total liabilities.
    expect(digits(await page.getByTestId('cd-assets-totalAssets').locator('td').first().textContent())).toBe(
      digits(await page.getByTestId('cd-liabilities-totalLiabilities').locator('td').first().textContent()),
    );

    // A line of the TFR leads to its source lines.
    await page.getByTestId('cd-tfr-salesServices').locator('td').first().getByRole('button').click();
    await expect(page.getByTestId('st-drill')).toBeVisible();
    await expect(page.getByRole('dialog')).toContainText('avant éliminations');
    await page.keyboard.press('Escape');

    // Without a comparison, N-1 is empty.
    await page.getByTestId('cd-compare').selectOption({ label: 'Aucune comparaison' });
    await expect(page.getByTestId('cd-compare-note')).toContainText('Sans comparaison N-1');
    await expect(page.getByTestId('cd-kpi-revenue')).toContainText('N-1 : n.d.');
    expect(errors).toEqual([]);
  });

  test('an entity controller gets the dashboard of their entity', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/cgnc-dashboard');
    await expect(page.getByTestId('cd-contribution-total')).toBeVisible();
    const groupCount = await page.getByTestId('cd-contribution-table').locator('tbody tr').count();
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/cgnc-dashboard');
    await expect(page.getByTestId('cgnc-dashboard')).toBeVisible();
    // One entity and the total.
    await expect(page.getByTestId('cd-contribution-table').locator('tbody tr')).toHaveCount(2);
    expect(groupCount).toBeGreaterThan(2);
  });
});
